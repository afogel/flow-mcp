// Copyright 2026 ByteLand Technology Limited
// SPDX-License-Identifier: MIT

//! Front-end pin: answers Google Flow page and script requests from a saved verified build.
//!
//! Google ships a new Flow front-end build often, and each build renames the names that this program reads. While the live build is a verified build, this module saves the page document and all scripts of that build. When Google serves a build that is not verified, this module answers the page request with the saved document and the saved scripts, so the page continues to run the verified build.

use anyhow::{Context, Result};
use base64::Engine as _;
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::cdp::CdpTransport;
use crate::frontend_snapshot::{
    Header, LivePage, SCRIPT_URL_PREFIX, Snapshot, capture, has_snapshot, inspect_page,
    is_verified_build, latest_verified, pinned_html, snapshot_builds,
};

/// Time limit for one CDP command that answers a paused request.
const ANSWER_TIMEOUT: Duration = Duration::from_secs(30);

/// Time limit for upgrading a version 1 snapshot on disk to version 2 before serving a pinned page.
const UPGRADE_TIMEOUT: Duration = Duration::from_secs(20);

/// Response headers that do not apply to a saved or changed body.
const BODY_HEADERS: &[&str] = &["content-encoding", "content-length", "transfer-encoding"];

/// Maximum number of unique missed script URLs kept in pin status.
const MAX_MISSED_SCRIPTS: usize = 10;

/// State of the front-end pin for one Chrome process.
#[derive(Default)]
struct PinState {
    /// Build label of the newest page document that Google served.
    live_build: Option<String>,
    /// Build label of the snapshot that answered the newest page document, if a snapshot answered it.
    pinned_build: Option<String>,
    /// Storage format version of the active pinned snapshot, if a snapshot answered the page.
    snapshot_version: Option<u32>,
    /// Build label of the capture that runs now.
    capturing: Option<String>,
    /// Message of the newest capture or pin failure.
    last_error: Option<String>,
    /// Reason why the newest page document did not get a saved build, when the pin did not confirm a verified live build.
    skip_reason: Option<String>,
    /// Number of script requests on the active pinned page that the snapshot did not hold.
    script_misses: u64,
    /// Unique URLs of recent script misses on the active pinned page, without query strings.
    missed_scripts: Vec<String>,
    /// Legacy snapshot build labels that this process already tried to upgrade to version 2.
    attempted_upgrades: BTreeSet<String>,
}

/// Saves verified Flow front-end builds and pins pages to them.
#[derive(Default)]
pub(crate) struct FrontendPin {
    /// Shared state for all pages of one Chrome process.
    state: Mutex<PinState>,
}

impl FrontendPin {
    /// Creates a pin with no live build and no active snapshot.
    pub(crate) fn new() -> Arc<Self> {
        Arc::new(Self::default())
    }

    /// Returns the `Fetch.enable` parameters that pause Flow page documents and Flow scripts.
    pub(crate) fn fetch_params() -> Value {
        json!({
            "patterns": [
                {
                    "urlPattern": "https://flow.google.com/*",
                    "resourceType": "Document",
                    "requestStage": "Response",
                },
                {
                    "urlPattern": "https://labs.google/fx/*",
                    "resourceType": "Document",
                    "requestStage": "Response",
                },
                {
                    "urlPattern": format!("{SCRIPT_URL_PREFIX}*"),
                    "requestStage": "Request",
                },
            ],
        })
    }

    /// Returns the pin state for `flow_status`.
    pub(crate) fn status(&self) -> Value {
        let Ok(state) = self.state.lock() else {
            return json!({ "enabled": true, "last_error": "The pin state is not available" });
        };
        json!({
            "enabled": true,
            "live_build": state.live_build,
            "pinned_build": state.pinned_build,
            "snapshot_version": state.snapshot_version,
            "snapshots": snapshot_builds(),
            "capturing": state.capturing,
            "last_error": state.last_error,
            "skip_reason": state.skip_reason,
            "script_misses": state.script_misses,
            "missed_scripts": state.missed_scripts,
        })
    }

    /// Changes the shared state with `change`.
    fn update(&self, change: impl FnOnce(&mut PinState)) {
        if let Ok(mut state) = self.state.lock() {
            change(&mut state);
        }
    }

    /// Saves a snapshot of the live verified build in a background task, one build at a time.
    fn start_capture(self: &Arc<Self>, page: LivePage) {
        let Ok(mut state) = self.state.lock() else {
            return;
        };
        if state.capturing.is_some() {
            return;
        }
        state.capturing = Some(page.build.clone());
        drop(state);

        let pin = Arc::clone(self);
        tokio::spawn(async move {
            let result = capture(page).await;
            pin.update(|state| {
                state.capturing = None;
                state.last_error = result.err().map(|error| format!("{error:#}"));
            });
        });
    }

    /// Upgrades a legacy version 1 snapshot on disk to version 2 before serving a pinned page.
    ///
    /// Attempts each build once per process and falls back to `snapshot` when upgrade fails.
    async fn upgrade_legacy_snapshot(
        self: &Arc<Self>,
        snapshot: Arc<Snapshot>,
        saved_html: String,
    ) -> Arc<Snapshot> {
        if snapshot.is_complete_v2() {
            return snapshot;
        }
        let build = snapshot.manifest.build.clone();
        {
            let Ok(mut state) = self.state.lock() else {
                return snapshot;
            };
            if state.capturing.is_some() || !state.attempted_upgrades.insert(build.clone()) {
                return snapshot;
            }
            state.capturing = Some(build);
        }
        let page = LivePage {
            build: snapshot.manifest.build.clone(),
            url: snapshot.manifest.page_url.clone(),
            html: saved_html,
            headers: snapshot.manifest.page_headers.clone(),
            base_url: snapshot.manifest.base_url.clone(),
        };
        let outcome = tokio::time::timeout(UPGRADE_TIMEOUT, capture(page)).await;
        match outcome {
            Ok(Ok(())) => {
                self.update(|state| {
                    state.capturing = None;
                    state.last_error = None;
                });
                if let Ok(Some(upgraded)) = off_runtime(latest_verified).await
                    && upgraded.is_complete_v2()
                {
                    return Arc::new(upgraded);
                }
                snapshot
            }
            Ok(Err(error)) => {
                self.update(|state| {
                    state.capturing = None;
                    state.last_error = Some(format!("Legacy snapshot upgrade failed: {error:#}"));
                });
                snapshot
            }
            Err(_) => {
                self.update(|state| {
                    state.capturing = None;
                    state.last_error = Some("Legacy snapshot upgrade timed out".to_string());
                });
                snapshot
            }
        }
    }
}

/// Front-end pin of one page connection.
///
/// Each page keeps its own snapshot, because two pages can get different live builds while Google ships a build.
pub(crate) struct PagePin {
    /// Pin state that all pages of one Chrome process share.
    shared: Arc<FrontendPin>,
    /// Snapshot that answers the script requests of this page, set by the newest page document.
    pinned: Mutex<Option<Arc<Snapshot>>>,
}

impl PagePin {
    /// Creates the pin of one page connection.
    pub(crate) fn new(shared: Arc<FrontendPin>) -> Arc<Self> {
        Arc::new(Self {
            shared,
            pinned: Mutex::new(None),
        })
    }

    /// Returns the snapshot that answers the script requests of this page now.
    fn pinned(&self) -> Option<Arc<Snapshot>> {
        self.pinned.lock().ok().and_then(|pinned| pinned.clone())
    }

    /// Sets the snapshot of this page and resets per-page pin diagnostics in the shared state.
    fn set_pinned(&self, snapshot: Option<Arc<Snapshot>>) {
        let build = snapshot
            .as_ref()
            .map(|snapshot| snapshot.manifest.build.clone());
        let version = snapshot
            .as_ref()
            .map(|snapshot| snapshot.manifest.format_version);
        if let Ok(mut pinned) = self.pinned.lock() {
            *pinned = snapshot;
        }
        self.shared.update(|state| {
            state.pinned_build = build;
            state.snapshot_version = version;
            state.script_misses = 0;
            state.missed_scripts.clear();
        });
    }

    /// Answers one `Fetch.requestPaused` event, or lets the request continue.
    pub(crate) async fn on_request_paused(self: Arc<Self>, cdp: Arc<CdpTransport>, params: Value) {
        let Some(request_id) = params.get("requestId").and_then(Value::as_str) else {
            return;
        };
        let answered = match self.answer(&cdp, request_id, &params).await {
            Ok(answered) => answered,
            Err(error) => {
                self.shared
                    .update(|state| state.last_error = Some(format!("{error:#}")));
                false
            }
        };
        if !answered {
            let _ = cdp
                .call(
                    "Fetch.continueRequest",
                    json!({ "requestId": request_id }),
                    ANSWER_TIMEOUT,
                )
                .await;
        }
    }

    /// Returns true when this call answered the paused request.
    async fn answer(&self, cdp: &CdpTransport, request_id: &str, params: &Value) -> Result<bool> {
        let url = params
            .pointer("/request/url")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let status = params.get("responseStatusCode").and_then(Value::as_u64);
        let is_document = params.get("resourceType").and_then(Value::as_str) == Some("Document");
        let is_response = status.is_some() || params.get("responseErrorReason").is_some();
        if is_response {
            if is_document && status == Some(200) {
                return self.answer_document(cdp, request_id, url, params).await;
            }
            return Ok(false);
        }
        self.answer_script(cdp, request_id, url).await
    }

    /// Reads the live page document, starts a capture for a verified build, or pins the page.
    async fn answer_document(
        &self,
        cdp: &CdpTransport,
        request_id: &str,
        url: &str,
        params: &Value,
    ) -> Result<bool> {
        let live_html = response_body(cdp, request_id).await?;
        let Some(info) = inspect_page(&live_html) else {
            let page = url.split(['?', '#']).next().unwrap_or(url);
            self.skip(format!(
                "no_build_label: The page document at {page} shows no Flow build label, so the pin cannot compare the build."
            ));
            return Ok(false);
        };
        let headers = response_headers(params);
        self.shared
            .update(|state| state.live_build = Some(info.build.clone()));

        if is_verified_build(&info.build) {
            self.set_pinned(None);
            self.shared.update(|state| state.skip_reason = None);
            let build = info.build.clone();
            if info.signed_in && !off_runtime(move || has_snapshot(&build)).await? {
                self.shared.start_capture(LivePage {
                    build: info.build,
                    url: url.to_string(),
                    html: live_html,
                    headers: without_cookies(headers),
                    base_url: info.base_url,
                });
            }
            return Ok(false);
        }

        if !info.signed_in {
            self.skip(format!(
                "signed_out: The live build {} is not verified. The pin does not answer a page that is signed out.",
                info.build
            ));
            return Ok(false);
        }
        let Some(snapshot) = off_runtime(latest_verified).await?.map(Arc::new) else {
            self.skip(format!(
                "no_snapshot: The live build {} is not verified, and no snapshot of a verified build is saved.",
                info.build
            ));
            return Ok(false);
        };
        let reader = Arc::clone(&snapshot);
        let saved_html = off_runtime(move || reader.page_html()).await??;
        let snapshot = self
            .shared
            .upgrade_legacy_snapshot(snapshot, saved_html.clone())
            .await;
        let html = pinned_html(&saved_html, &live_html, &snapshot.manifest.page_url, url)
            .context("Failed to merge the saved Flow page with the live session")?;
        let mut response_headers = snapshot.manifest.page_headers.clone();
        response_headers.extend(headers.into_iter().filter(is_cookie));

        self.set_pinned(Some(snapshot));
        self.shared.update(|state| state.skip_reason = None);
        // Chrome answers a cached script without a request, so the cache stays off on a pinned page.
        // Chrome replies to this command only after the paused request continues, so the two calls run together.
        let cache_off = cdp.call(
            "Network.setCacheDisabled",
            json!({ "cacheDisabled": true }),
            ANSWER_TIMEOUT,
        );
        let page = fulfill(cdp, request_id, &response_headers, html.as_bytes());
        let (cache_off, page) = tokio::join!(cache_off, page);
        page?;
        cache_off?;
        Ok(true)
    }

    /// Answers the base script, `md=1` metadata, and lazy module requests of the pinned build.
    async fn answer_script(&self, cdp: &CdpTransport, request_id: &str, url: &str) -> Result<bool> {
        let Some(snapshot) = self.pinned() else {
            return Ok(false);
        };
        let reader = Arc::clone(&snapshot);
        let requested = url.to_string();
        if let Some(script) = off_runtime(move || reader.answer_script(&requested)).await?? {
            let headers = [
                Header {
                    name: "content-type".to_string(),
                    value: "text/javascript; charset=UTF-8".to_string(),
                },
                Header {
                    name: "cache-control".to_string(),
                    value: "no-store".to_string(),
                },
                Header {
                    name: "access-control-allow-origin".to_string(),
                    value: "*".to_string(),
                },
                Header {
                    name: "cross-origin-resource-policy".to_string(),
                    value: "cross-origin".to_string(),
                },
            ];
            fulfill(cdp, request_id, &headers, &script).await?;
            return Ok(true);
        }
        // The request continues to the network, so the page can get a script of a different build.
        let clean_url = url.split(['?', '#']).next().unwrap_or(url).to_string();
        self.shared.update(|state| {
            state.script_misses += 1;
            if state.missed_scripts.len() < MAX_MISSED_SCRIPTS
                && !state.missed_scripts.contains(&clean_url)
            {
                state.missed_scripts.push(clean_url);
            }
        });
        Ok(false)
    }

    /// Records why the newest page document did not get a saved build. The snapshot of this page does not change.
    fn skip(&self, reason: String) {
        self.shared.update(|state| state.skip_reason = Some(reason));
    }
}

/// Runs a file system read of the snapshot directory off the async worker threads.
async fn off_runtime<T: Send + 'static>(read: impl FnOnce() -> T + Send + 'static) -> Result<T> {
    tokio::task::spawn_blocking(read)
        .await
        .context("A snapshot file task did not complete")
}

/// Returns true when `header` sets a cookie.
fn is_cookie(header: &Header) -> bool {
    header.name.eq_ignore_ascii_case("set-cookie")
}

/// Removes the headers that set cookies.
fn without_cookies(headers: Vec<Header>) -> Vec<Header> {
    headers
        .into_iter()
        .filter(|header| !is_cookie(header))
        .collect()
}

/// Reads the response headers of a paused request, without the headers that describe the body encoding.
fn response_headers(params: &Value) -> Vec<Header> {
    params
        .get("responseHeaders")
        .and_then(Value::as_array)
        .map(|headers| {
            headers
                .iter()
                .filter_map(|header| {
                    Some(Header {
                        name: header.get("name")?.as_str()?.to_string(),
                        value: header.get("value")?.as_str()?.to_string(),
                    })
                })
                .filter(|header| {
                    !BODY_HEADERS
                        .iter()
                        .any(|name| header.name.eq_ignore_ascii_case(name))
                })
                .collect()
        })
        .unwrap_or_default()
}

/// Reads the response body of a request that is paused at the response stage.
async fn response_body(cdp: &CdpTransport, request_id: &str) -> Result<String> {
    let result = cdp
        .call(
            "Fetch.getResponseBody",
            json!({ "requestId": request_id }),
            ANSWER_TIMEOUT,
        )
        .await?;
    let body = result
        .get("body")
        .and_then(Value::as_str)
        .context("Chrome did not return the Flow page body")?;
    if result.get("base64Encoded").and_then(Value::as_bool) == Some(true) {
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(body)
            .context("Chrome returned an invalid Flow page body")?;
        return Ok(String::from_utf8_lossy(&bytes).into_owned());
    }
    Ok(body.to_string())
}

/// Answers a paused request with status 200, `headers`, and `body`.
async fn fulfill(
    cdp: &CdpTransport,
    request_id: &str,
    headers: &[Header],
    body: &[u8],
) -> Result<()> {
    cdp.call(
        "Fetch.fulfillRequest",
        json!({
            "requestId": request_id,
            "responseCode": 200,
            "responseHeaders": headers,
            "body": base64::engine::general_purpose::STANDARD.encode(body),
        }),
        ANSWER_TIMEOUT,
    )
    .await?;
    Ok(())
}
