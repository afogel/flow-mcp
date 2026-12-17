// Copyright 2026 ByteLand Technology Limited
// SPDX-License-Identifier: MIT

//! Local snapshots of verified Google Flow front-end builds under `<home>/frontend-snapshots`.

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use std::collections::{BTreeMap, HashMap};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::ops::Range;
use std::path::PathBuf;
use std::sync::{Arc, OnceLock};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::sync::Semaphore;
use tokio::task::JoinSet;

use crate::config::frontend_snapshots_dir;
use crate::frontend_module_graph::{ModuleGraph, ModuleSpan, ScriptRequest, parse_script_request};
use crate::platform::write_private_file_atomic;

/// Prefix of every Google Flow front-end build label.
const BUILD_PREFIX: &str = "boq_labs-ai-sandbox-frontend_";

/// URL prefix of every Google Flow front-end script.
pub(crate) const SCRIPT_URL_PREFIX: &str =
    "https://www.gstatic.com/_/mss/boq-labs-ai-sandbox/_/js/";

/// Build labels in `VERIFIED_BUILDS`, one on each line. `build.rs` writes this list.
const VERIFIED_BUILD_LABELS: &str = include_str!(concat!(env!("OUT_DIR"), "/verified_builds.txt"));

/// Number of snapshots that stay on disk after a capture.
const KEPT_SNAPSHOTS: usize = 3;

/// Current snapshot format version that stores the full `md=1` module graph and module archive.
pub(crate) const SNAPSHOT_FORMAT_VERSION: u32 = 2;

/// Largest number of lazy modules that one capture accepts.
const MAX_MODULES: usize = 2000;

/// Maximum number of concurrent module downloads during one capture.
const MODULE_DOWNLOAD_CONCURRENCY: usize = 16;

/// File name of the saved page document in a snapshot directory.
const PAGE_FILE: &str = "page.html";

/// File name of the saved base script in a snapshot directory.
const BASE_FILE: &str = "base.js";

/// File name of the legacy concatenated module bundle in a version 1 snapshot directory.
const LEGACY_MODULES_FILE: &str = "modules.js";

/// File name of the saved `md=1` module graph JSON in a version 2 snapshot directory.
const MODULE_GRAPH_FILE: &str = "module_graph.json";

/// File name of the packed per-module script archive in a version 2 snapshot directory.
const MODULES_ARCHIVE_FILE: &str = "modules.bin";

/// File name of the snapshot manifest. A capture writes this file last.
const MANIFEST_FILE: &str = "manifest.json";

/// Script returned when a lazy module request needs no additional code.
const EMPTY_SCRIPT: &[u8] = b"\"use strict\";\n";

/// Returns the default snapshot format version for manifests saved before version 2.
fn default_format_version() -> u32 {
    1
}

/// Returns true when `label` is a build label in `VERIFIED_BUILDS`.
pub(crate) fn is_verified_build(label: &str) -> bool {
    VERIFIED_BUILD_LABELS.lines().any(|line| line == label)
}

/// One HTTP response header.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct Header {
    /// Header name.
    pub(crate) name: String,
    /// Header value.
    pub(crate) value: String,
}

/// Description of one snapshot on disk.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct Manifest {
    /// Snapshot storage format version (`1` for legacy concatenated bundles, `2` for indexed module archives).
    #[serde(default = "default_format_version")]
    pub(crate) format_version: u32,
    /// Build label of the saved front end.
    pub(crate) build: String,
    /// URL of the saved page document.
    pub(crate) page_url: String,
    /// Response headers of the saved page document, without cookies.
    pub(crate) page_headers: Vec<Header>,
    /// URL of the base script.
    pub(crate) base_url: String,
    /// URL prefix of every script of this build.
    pub(crate) script_prefix: String,
    /// Key segment (`k=...`) that identifies all scripts and metadata requests of this build.
    #[serde(default)]
    pub(crate) key_segment: String,
    /// Names of the lazy modules in this snapshot.
    pub(crate) modules: Vec<String>,
    /// Byte spans of each module inside the packed module archive for version 2 snapshots.
    #[serde(default)]
    pub(crate) module_spans: BTreeMap<String, ModuleSpan>,
    /// Capture time in seconds since the Unix epoch.
    pub(crate) captured_at: u64,
}

/// One complete snapshot on disk.
#[derive(Debug)]
pub(crate) struct Snapshot {
    /// Description of the snapshot.
    pub(crate) manifest: Manifest,
    /// Directory that holds the snapshot files.
    dir: PathBuf,
    /// Parsed Closure module graph loaded on first lazy script request.
    graph: OnceLock<ModuleGraph>,
}

impl Snapshot {
    /// Returns true when this snapshot holds a complete version 2 module graph and archive.
    pub(crate) fn is_complete_v2(&self) -> bool {
        self.manifest.format_version >= SNAPSHOT_FORMAT_VERSION
            && !self.manifest.key_segment.is_empty()
            && !self.manifest.module_spans.is_empty()
            && self.dir.join(MODULE_GRAPH_FILE).is_file()
            && self.dir.join(MODULES_ARCHIVE_FILE).is_file()
    }

    /// Reads the saved page document.
    pub(crate) fn page_html(&self) -> Result<String> {
        std::fs::read_to_string(self.dir.join(PAGE_FILE))
            .context("Failed to read the saved Flow page")
    }

    /// Answers a Flow script or `md=1` metadata request from this snapshot, or returns `None` on a miss.
    pub(crate) fn answer_script(&self, url: &str) -> Result<Option<Vec<u8>>> {
        if self.is_complete_v2() {
            return self.answer_script_v2(url);
        }
        if url == self.manifest.base_url {
            return Ok(Some(self.legacy_base_with_modules()?));
        }
        if self.holds_legacy_lazy_request(url) {
            return Ok(Some(EMPTY_SCRIPT.to_vec()));
        }
        Ok(None)
    }

    /// Answers a request using the version 2 `md=1` module graph and indexed module archive.
    fn answer_script_v2(&self, url: &str) -> Result<Option<Vec<u8>>> {
        let Some(request) = parse_script_request(
            url,
            &self.manifest.base_url,
            &self.manifest.key_segment,
            SCRIPT_URL_PREFIX,
        ) else {
            return Ok(None);
        };
        match request {
            ScriptRequest::Base => {
                let bytes = std::fs::read(self.dir.join(BASE_FILE))
                    .context("Failed to read the saved Flow base script")?;
                Ok(Some(bytes))
            }
            ScriptRequest::Metadata => {
                let bytes = std::fs::read(self.dir.join(MODULE_GRAPH_FILE))
                    .context("Failed to read the saved Flow module graph")?;
                Ok(Some(bytes))
            }
            ScriptRequest::Lazy(lazy) => {
                let graph = self.module_graph()?;
                let Some(ordered) = graph.expand(&lazy) else {
                    return Ok(None);
                };
                if ordered.is_empty() {
                    return Ok(Some(EMPTY_SCRIPT.to_vec()));
                }
                self.assemble_modules(&ordered)
            }
        }
    }

    /// Loads and caches the parsed `ModuleGraph` from disk.
    fn module_graph(&self) -> Result<&ModuleGraph> {
        if let Some(graph) = self.graph.get() {
            return Ok(graph);
        }
        let text = std::fs::read_to_string(self.dir.join(MODULE_GRAPH_FILE))
            .context("Failed to read the saved Flow module graph")?;
        let parsed = ModuleGraph::parse_json(&text)?;
        let _ = self.graph.set(parsed);
        self.graph
            .get()
            .context("Failed to initialize the cached Flow module graph")
    }

    /// Reads the requested modules in order from the packed archive.
    fn assemble_modules(&self, names: &[String]) -> Result<Option<Vec<u8>>> {
        let mut spans = Vec::with_capacity(names.len());
        let mut total_bytes: usize = 0;
        for name in names {
            let Some(&span) = self.manifest.module_spans.get(name) else {
                return Ok(None);
            };
            let len = usize::try_from(span.len)
                .context("Saved Flow module length exceeds memory range")?;
            total_bytes = total_bytes.saturating_add(len).saturating_add(1);
            spans.push((span.offset, len));
        }
        let mut file = File::open(self.dir.join(MODULES_ARCHIVE_FILE))
            .context("Failed to open the saved Flow module archive")?;
        let mut out = Vec::with_capacity(total_bytes);
        for (index, (offset, len)) in spans.into_iter().enumerate() {
            if index > 0 {
                out.push(b'\n');
            }
            file.seek(SeekFrom::Start(offset))
                .context("Failed to seek inside the saved Flow module archive")?;
            let start = out.len();
            out.resize(start + len, 0);
            file.read_exact(&mut out[start..start + len])
                .context("Failed to read a module from the saved Flow module archive")?;
        }
        Ok(Some(out))
    }

    /// Reads the base script followed by the legacy concatenated lazy modules.
    fn legacy_base_with_modules(&self) -> Result<Vec<u8>> {
        let mut script = std::fs::read(self.dir.join(BASE_FILE))
            .context("Failed to read the saved Flow base script")?;
        let modules = std::fs::read(self.dir.join(LEGACY_MODULES_FILE))
            .context("Failed to read the saved Flow modules")?;
        script.push(b'\n');
        script.extend_from_slice(&modules);
        Ok(script)
    }

    /// Returns true when `url` requests only lazy modules held by a version 1 snapshot.
    fn holds_legacy_lazy_request(&self, url: &str) -> bool {
        if url == self.manifest.base_url || !url.starts_with(&self.manifest.script_prefix) {
            return false;
        }
        let path = url.split('?').next().unwrap_or(url);
        let Some((_, names)) = path.rsplit_once("/m=") else {
            return false;
        };
        !names.is_empty()
            && names
                .split(',')
                .all(|name| self.manifest.modules.iter().any(|known| known == name))
    }
}

/// Facts that a Flow page document states about itself.
#[derive(Debug)]
pub(crate) struct PageInfo {
    /// Build label in `WIZ_global_data.cfb2h`.
    pub(crate) build: String,
    /// True when the document belongs to a signed-in session.
    pub(crate) signed_in: bool,
    /// URL of the base script.
    pub(crate) base_url: String,
}

/// Returns the byte range of the object literal that follows `marker` in `text`.
fn object_span(text: &str, marker: &str) -> Option<Range<usize>> {
    let start = text.find(marker)? + marker.len();
    let start = start + text[start..].find('{')?;
    let bytes = text.as_bytes();
    let mut depth = 0usize;
    let mut quote: Option<u8> = None;
    let mut index = start;
    while index < bytes.len() {
        let byte = bytes[index];
        match quote {
            Some(_) if byte == b'\\' => index += 1,
            Some(open) if byte == open => quote = None,
            Some(_) => {}
            None if byte == b'"' || byte == b'\'' => quote = Some(byte),
            None if byte == b'{' => depth += 1,
            None if byte == b'}' => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return Some(start..index + 1);
                }
            }
            None => {}
        }
        index += 1;
    }
    None
}

/// Returns the range and the value of `WIZ_global_data` in a Flow page document.
fn wiz_data(html: &str) -> Option<(Range<usize>, Map<String, Value>)> {
    let span = object_span(html, "window.WIZ_global_data =")?;
    let value = serde_json::from_str::<Map<String, Value>>(&html[span.clone()]).ok()?;
    Some((span, value))
}

/// Returns the URL of the script with the identifier `base-js` in a Flow page document.
fn base_script_url(html: &str) -> Option<String> {
    let id = html.find("id=\"base-js\"")?;
    let tag_start = html[..id].rfind("<script")?;
    let tag_end = id + html[id..].find('>')?;
    let tag = &html[tag_start..tag_end];
    let src = tag.find("src=\"")? + "src=\"".len();
    let end = src + tag[src..].find('"')?;
    Some(tag[src..end].replace("&amp;", "&"))
}

/// Reads the build label, the sign-in state, and the base script URL from a Flow page document.
pub(crate) fn inspect_page(html: &str) -> Option<PageInfo> {
    let (_, wiz) = wiz_data(html)?;
    let build = wiz.get("cfb2h")?.as_str()?.trim();
    if !valid_build_label(build) {
        return None;
    }
    let signed_in = wiz
        .get("SNlM0e")
        .and_then(Value::as_str)
        .is_some_and(|token| !token.is_empty());
    Some(PageInfo {
        build: build.to_string(),
        signed_in,
        base_url: base_script_url(html)?,
    })
}

/// Returns true when `label` is a Flow build label that is safe as a directory name.
fn valid_build_label(label: &str) -> bool {
    label.starts_with(BUILD_PREFIX)
        && label.len() <= 96
        && label
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
}

/// Encodes all bytes of `text` except unreserved URL characters.
fn percent_encode(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            out.push(char::from(byte));
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

/// Returns `html` with only the build label in `WIZ_global_data`.
///
/// The other values belong to one session, and a pinned page takes them from the live document. The account bar of the page keeps the account name and the email address.
fn without_session_data(html: &str, build: &str) -> Option<String> {
    let (span, _) = wiz_data(html)?;
    let text = serde_json::to_string(&json!({ "cfb2h": build })).ok()?;
    Some(format!(
        "{}{}{}",
        &html[..span.start],
        text,
        &html[span.end..]
    ))
}

/// Replaces each occurrence of a first text of `pairs` in `text` with its second text.
///
/// The function reads `text` one time, so it does not change a text that it wrote. When two first texts start at the same position, the longer one applies.
fn replace_each(text: &str, pairs: &[(String, String)]) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    loop {
        let next = pairs
            .iter()
            .filter_map(|(from, to)| rest.find(from.as_str()).map(|at| (at, from, to)))
            .min_by(|a, b| a.0.cmp(&b.0).then(b.1.len().cmp(&a.1.len())));
        let Some((at, from, to)) = next else {
            out.push_str(rest);
            return out;
        };
        out.push_str(&rest[..at]);
        out.push_str(to);
        rest = &rest[at + from.len()..];
    }
}

/// Returns the text pairs that change the address of the saved page into the address of the live page.
fn address_pairs(saved_url: &str, live_url: &str) -> Option<Vec<(String, String)>> {
    let mut pairs = vec![
        (percent_encode(saved_url), percent_encode(live_url)),
        (
            saved_url.replace('&', "&amp;"),
            live_url.replace('&', "&amp;"),
        ),
        (saved_url.to_string(), live_url.to_string()),
    ];
    let saved_path = url::Url::parse(saved_url).ok()?.path().to_string();
    let live_path = url::Url::parse(live_url).ok()?.path().to_string();
    if saved_path.len() > 1 {
        pairs.push((percent_encode(&saved_path), percent_encode(&live_path)));
        pairs.push((saved_path, live_path));
    }
    pairs.retain(|(from, to)| !from.is_empty() && from != to);
    Some(pairs)
}

/// Builds the page that pins a session to the saved build.
///
/// The result is the saved document with the session values of the live document. It keeps the saved build label, and it replaces the address of the saved page with the address of the live page. The address change does not apply to the live session values.
pub(crate) fn pinned_html(
    saved_html: &str,
    live_html: &str,
    saved_url: &str,
    live_url: &str,
) -> Option<String> {
    let (span, saved) = wiz_data(saved_html)?;
    let (_, mut merged) = wiz_data(live_html)?;
    merged.insert("cfb2h".to_string(), saved.get("cfb2h")?.clone());
    let text = serde_json::to_string(&merged).ok()?.replace('<', "\\u003c");
    let pairs = address_pairs(saved_url, live_url)?;
    Some(format!(
        "{}{}{}",
        replace_each(&saved_html[..span.start], &pairs),
        text,
        replace_each(&saved_html[span.end..], &pairs)
    ))
}

/// Parts of the script URLs of one build.
struct ScriptUrls {
    /// URL through the `k=` segment, without a slash at the end.
    head: String,
    /// The `k=` segment that identifies this build across script and metadata URLs.
    key_segment: String,
    /// The `am=` segment.
    am: String,
    /// The `rs=` segment from the base script URL, used by `md=1` metadata requests.
    base_signature: String,
    /// Optional `ee=` segment.
    ee: Option<String>,
    /// Style key in `_F_cssRowKey`.
    css_key: String,
    /// Signature in `_F_combinedSignature`.
    signature: String,
}

impl ScriptUrls {
    /// Reads the URL parts from the base script URL and the page document.
    fn parse(base_url: &str, html: &str) -> Option<Self> {
        let clean = base_url.split(['?', '#']).next().unwrap_or(base_url);
        let rest = clean.strip_prefix(SCRIPT_URL_PREFIX)?;
        let segment = |prefix: &str| rest.split('/').find(|part| part.starts_with(prefix));
        let key_segment = segment("k=")?.to_string();
        Some(Self {
            head: format!("{SCRIPT_URL_PREFIX}{key_segment}"),
            key_segment,
            am: segment("am=")?.to_string(),
            base_signature: segment("rs=")?.to_string(),
            ee: segment("ee=").map(ToString::to_string),
            css_key: script_assignment(html, "_F_cssRowKey")?,
            signature: script_assignment(html, "_F_combinedSignature")?,
        })
    }

    /// Returns the URL that serves the Closure `md=1` module graph JSON.
    fn metadata(&self) -> String {
        format!(
            "{SCRIPT_URL_PREFIX}md=1/{}/{}/{}/dti=1",
            self.key_segment, self.am, self.base_signature
        )
    }

    /// Returns the URL that serves `name` without its dependencies (`d=0`).
    fn single_module(&self, name: &str) -> String {
        match &self.ee {
            Some(ee) => format!(
                "{}/ck={}/{}/d=0/exm=_b/excm=_b/ed=1/br=1/wt=2/ujg=1/rs={}/{}/dti=1/m={}",
                self.head, self.css_key, self.am, self.signature, ee, name
            ),
            None => format!(
                "{}/ck={}/{}/d=0/exm=_b/excm=_b/ed=1/br=1/wt=2/ujg=1/rs={}/dti=1/m={}",
                self.head, self.css_key, self.am, self.signature, name
            ),
        }
    }
}

/// Returns the quoted string that an inline script assigns to `name`.
fn script_assignment(html: &str, name: &str) -> Option<String> {
    let after = &html[html.find(name)? + name.len()..];
    let open = after.find('\'')?;
    if !after[..open].chars().all(|c| c == '=' || c.is_whitespace()) {
        return None;
    }
    let value = &after[open + 1..];
    let value = &value[..value.find('\'')?];
    let safe = !value.is_empty()
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'));
    safe.then(|| value.to_string())
}

/// Returns the shared HTTP client for script downloads.
fn http_client() -> &'static reqwest::Client {
    static HTTP: OnceLock<reqwest::Client> = OnceLock::new();
    HTTP.get_or_init(|| {
        reqwest::Client::builder()
            .connect_timeout(Duration::from_secs(15))
            .timeout(Duration::from_secs(120))
            .build()
            .unwrap_or_else(|_| reqwest::Client::new())
    })
}

/// Downloads `url` as UTF-8 text.
async fn download_text(url: &str) -> Result<String> {
    let response = http_client()
        .get(url)
        .send()
        .await
        .context("Failed to request a Flow script")?
        .error_for_status()
        .context("Google did not serve a Flow script")?;
    response
        .text()
        .await
        .context("Failed to read a Flow script")
}

/// Downloads `url` as raw bytes, retrying once on a transient error.
async fn download_bytes_with_retry(url: &str) -> Result<Vec<u8>> {
    match download_bytes_once(url).await {
        Ok(bytes) => Ok(bytes),
        Err(_) => download_bytes_once(url).await,
    }
}

/// Downloads `url` as raw bytes in a single attempt.
async fn download_bytes_once(url: &str) -> Result<Vec<u8>> {
    let response = http_client()
        .get(url)
        .send()
        .await
        .context("Failed to request a Flow module")?
        .error_for_status()
        .context("Google did not serve a Flow module")?;
    let bytes = response
        .bytes()
        .await
        .context("Failed to read a Flow module")?;
    Ok(bytes.to_vec())
}

/// Downloads every module in `modules` with bounded concurrency and returns a map by module name.
async fn download_all_modules(
    urls: &ScriptUrls,
    modules: &[String],
) -> Result<HashMap<String, Vec<u8>>> {
    let semaphore = Arc::new(Semaphore::new(MODULE_DOWNLOAD_CONCURRENCY));
    let mut set = JoinSet::new();
    for name in modules {
        let permit = Arc::clone(&semaphore)
            .acquire_owned()
            .await
            .context("Module download semaphore closed")?;
        let module_name = name.clone();
        let url = urls.single_module(name);
        set.spawn(async move {
            let _permit = permit;
            let bytes = download_bytes_with_retry(&url)
                .await
                .with_context(|| format!("Failed to download Flow module {module_name}"))?;
            Ok::<(String, Vec<u8>), anyhow::Error>((module_name, bytes))
        });
    }
    let mut fetched = HashMap::with_capacity(modules.len());
    while let Some(joined) = set.join_next().await {
        let (name, bytes) = joined.context("A Flow module download task failed")??;
        fetched.insert(name, bytes);
    }
    Ok(fetched)
}

/// Packs downloaded modules into one archive buffer and builds the byte-span index.
fn pack_modules(
    modules: &[String],
    fetched: &HashMap<String, Vec<u8>>,
) -> Result<(Vec<u8>, BTreeMap<String, ModuleSpan>)> {
    let total_size: usize = fetched.values().map(Vec::len).sum();
    let mut archive = Vec::with_capacity(total_size);
    let mut spans = BTreeMap::new();
    for name in modules {
        let bytes = fetched
            .get(name)
            .with_context(|| format!("Missing downloaded Flow module {name}"))?;
        let offset = u64::try_from(archive.len()).context("Flow module archive offset overflow")?;
        let len = u64::try_from(bytes.len()).context("Flow module length overflow")?;
        archive.extend_from_slice(bytes);
        spans.insert(name.clone(), ModuleSpan { offset, len });
    }
    Ok((archive, spans))
}

/// A Flow page document that Chrome received from Google.
#[derive(Debug)]
pub(crate) struct LivePage {
    /// Build label of the document.
    pub(crate) build: String,
    /// URL of the document.
    pub(crate) url: String,
    /// Text of the document.
    pub(crate) html: String,
    /// Response headers of the document, without cookies.
    pub(crate) headers: Vec<Header>,
    /// URL of the base script.
    pub(crate) base_url: String,
}

/// Data written to disk for one version 2 snapshot.
struct SnapshotPayload {
    /// Manifest describing the snapshot.
    manifest: Manifest,
    /// Session-stripped page HTML.
    page: String,
    /// Base `_b` script text.
    base: String,
    /// Raw `md=1` module graph JSON.
    module_graph: String,
    /// Packed module scripts referenced by `manifest.module_spans`.
    archive: Vec<u8>,
}

/// Downloads the base script, `md=1` module graph, and all lazy modules of `page` into a version 2 snapshot.
pub(crate) async fn capture(page: LivePage) -> Result<()> {
    anyhow::ensure!(valid_build_label(&page.build), "Invalid Flow build label");
    let urls = ScriptUrls::parse(&page.base_url, &page.html)
        .context("The Flow page does not state its script addresses")?;
    let metadata_url = urls.metadata();
    let (base, module_graph) =
        tokio::try_join!(download_text(&page.base_url), download_text(&metadata_url),)?;
    let graph = ModuleGraph::parse_json(&module_graph)?;
    let modules = graph.non_base_names();
    anyhow::ensure!(
        !modules.is_empty(),
        "The Flow module graph lists no lazy modules"
    );
    anyhow::ensure!(modules.len() <= MAX_MODULES, "Too many Flow modules");

    let fetched = download_all_modules(&urls, &modules).await?;
    let (archive, module_spans) = pack_modules(&modules, &fetched)?;
    let saved_html = without_session_data(&page.html, &page.build)
        .context("The Flow page does not state its session data")?;
    let manifest = Manifest {
        format_version: SNAPSHOT_FORMAT_VERSION,
        build: page.build,
        page_url: page.url,
        page_headers: page.headers,
        base_url: page.base_url,
        script_prefix: format!("{}/", urls.head),
        key_segment: urls.key_segment,
        modules,
        module_spans,
        captured_at: SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|elapsed| elapsed.as_secs())
            .unwrap_or(0),
    };
    let payload = SnapshotPayload {
        manifest,
        page: saved_html,
        base,
        module_graph,
        archive,
    };
    tokio::task::spawn_blocking(move || save_snapshot(payload))
        .await
        .context("The snapshot write task did not complete")?
}

/// Writes the files of one version 2 snapshot, the manifest last, and removes snapshots over the limit.
fn save_snapshot(payload: SnapshotPayload) -> Result<()> {
    let dir = frontend_snapshots_dir().join(&payload.manifest.build);
    write_private_file_atomic(&dir.join(PAGE_FILE), payload.page.as_bytes())?;
    write_private_file_atomic(&dir.join(BASE_FILE), payload.base.as_bytes())?;
    write_private_file_atomic(
        &dir.join(MODULE_GRAPH_FILE),
        payload.module_graph.as_bytes(),
    )?;
    write_private_file_atomic(&dir.join(MODULES_ARCHIVE_FILE), &payload.archive)?;
    write_private_file_atomic(
        &dir.join(MANIFEST_FILE),
        serde_json::to_string_pretty(&payload.manifest)?.as_bytes(),
    )?;
    let _ = std::fs::remove_file(dir.join(LEGACY_MODULES_FILE));
    prune();
    Ok(())
}

/// Reads every complete snapshot on disk, preferring version 2 snapshots and newest captures first.
fn snapshots() -> Vec<Snapshot> {
    let Ok(entries) = std::fs::read_dir(frontend_snapshots_dir()) else {
        return Vec::new();
    };
    let mut found: Vec<Snapshot> = entries
        .flatten()
        .filter_map(|entry| {
            let dir = entry.path();
            let text = std::fs::read_to_string(dir.join(MANIFEST_FILE)).ok()?;
            let manifest = serde_json::from_str::<Manifest>(&text).ok()?;
            let name = dir.file_name()?.to_str()?;
            (valid_build_label(&manifest.build) && manifest.build == name).then(|| Snapshot {
                manifest,
                dir,
                graph: OnceLock::new(),
            })
        })
        .collect();
    found.sort_by_key(|snapshot| {
        std::cmp::Reverse((snapshot.is_complete_v2(), snapshot.manifest.captured_at))
    });
    found
}

/// Returns the build labels of all complete snapshots, newest first.
pub(crate) fn snapshot_builds() -> Vec<String> {
    snapshots()
        .into_iter()
        .map(|snapshot| snapshot.manifest.build)
        .collect()
}

/// Returns true when a complete version 2 snapshot of `build` is on disk.
pub(crate) fn has_snapshot(build: &str) -> bool {
    if !valid_build_label(build) {
        return false;
    }
    let dir = frontend_snapshots_dir().join(build);
    let Ok(text) = std::fs::read_to_string(dir.join(MANIFEST_FILE)) else {
        return false;
    };
    let Ok(manifest) = serde_json::from_str::<Manifest>(&text) else {
        return false;
    };
    manifest.build == build
        && manifest.format_version >= SNAPSHOT_FORMAT_VERSION
        && !manifest.key_segment.is_empty()
        && !manifest.module_spans.is_empty()
        && dir.join(MODULE_GRAPH_FILE).is_file()
        && dir.join(MODULES_ARCHIVE_FILE).is_file()
}

/// Returns the newest snapshot of a build that this program supports.
pub(crate) fn latest_verified() -> Option<Snapshot> {
    snapshots()
        .into_iter()
        .find(|snapshot| is_verified_build(&snapshot.manifest.build))
}

/// Deletes all snapshots except the newest ones.
fn prune() {
    for old in snapshots().into_iter().skip(KEPT_SNAPSHOTS) {
        let _ = std::fs::remove_dir_all(&old.dir);
    }
}
