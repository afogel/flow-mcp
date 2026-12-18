// Copyright 2026 ByteLand Technology Limited
// SPDX-License-Identifier: MIT

//! Profile activity leases, local diagnostics, and safe idle page parking.

use anyhow::{Context, Result};
use serde_json::{Value, json};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use tokio::sync::{OwnedRwLockReadGuard, RwLock, watch};
use tokio::time::{Duration, Instant};

use crate::agent::AgentChat;
use crate::cdp::{CdpConnection, page_target_socket};
use crate::config;
use crate::engine::{ChromeEngine, NetworkResponseEvent, bind_browser_instances, set_local_files};
use crate::frontend_pin::FrontendPin;
use crate::queue::JobQueue;

/// Retry time when an external page condition blocks parking.
const PARK_RETRY: Duration = Duration::from_secs(30);

/// Records manual activity and exact automated values in weakly held page elements.
const INPUT_PROBE: &str = r#"(() => {
 if (window.__flowMcpInput) return;
 const hidden = node => node.hidden || node.getAttribute('aria-hidden') === 'true'
   || Boolean(node.closest('[id^="g-recaptcha"],.grecaptcha-badge,[hidden]'))
   || /^g-recaptcha/i.test(node.id || node.name || '') || node.getClientRects().length === 0;
 const editors = () => Array.from(document.querySelectorAll('textarea,input:focus,[contenteditable=true]'))
   .filter(node => !hidden(node));
 const content = node => typeof node.value === 'string' ? node.value : node.textContent || '';
 const automated = new WeakMap();
 const state = window.__flowMcpInput = {
   last:0, manualEvents:0, dirty:editors().some(node => Boolean(content(node).trim())),
   manualFiles:new Map(), automatingInputs:new WeakMap(), automationUncertain:0,
   recordAutomation:node => {
     const value = content(node);
     if (value.length <= 131072) automated.set(node, value);
     else automated.delete(node);
   },
   pruneManual:() => {
     for (const node of state.manualFiles.keys()) if (!node.isConnected) state.manualFiles.delete(node);
   },
   hasManualFile:() => { state.pruneManual(); return state.manualFiles.size > 0; },
   clearManualFile:node => { if (node) state.manualFiles.delete(node); else state.manualFiles.clear(); },
   hasUntrackedDraft:() => editors().some(node => {
     const value = content(node);
     return Boolean(value.trim()) && automated.get(node) !== value;
   }),
 };
 const fileState = event => {
   const input = event.target;
   if (!(input instanceof HTMLInputElement) || input.type !== 'file') return false;
   state.pruneManual();
   if (!input.files?.length) state.manualFiles.delete(input);
   else if (event.isTrusted && !((state.automatingInputs.get(input) || 0) > Date.now())) state.manualFiles.set(input, true);
   return true;
 };
 for (const name of ['pointerdown','keydown','input','change']) document.addEventListener(name, event => {
   if (!event.isTrusted) return;
   if ((name === 'input' || name === 'change') && fileState(event)) {
     state.manualEvents += 1; state.last = Date.now(); return;
   }
   const editor = event.target?.closest?.('textarea,input,[contenteditable=true]') || event.target;
   if (name === 'input' && state.automatingInput) {
     state.recordAutomation(editor); return;
   }
   if (name === 'input' && event.inputType === 'insertText' && state.expectedInput
       && Date.now() < state.expectedInput.until && event.data === state.expectedInput.text
       && event.target === state.expectedInput.target
       && state.manualEvents === state.expectedInput.manualEvents) {
     state.expectedInput = null; state.recordAutomation(editor); return;
   }
   state.expectedInput = null;
   state.manualEvents += 1;
   state.last = Date.now();
   if (name === 'input' && event.target?.type !== 'file') state.dirty = true;
 }, {capture:true, passive:true});
})()"#;

/// CDP connection to a separate page in the signed-in Chrome profile.
pub(crate) struct BackgroundPage {
    /// Connection to this page only.
    pub(crate) cdp: Arc<CdpConnection>,
    /// Target that this handle creates and owns.
    pub(crate) target_id: String,
    /// True after explicit target cleanup.
    pub(crate) closed: bool,
}

impl BackgroundPage {
    /// Closes this owned target and its connection.
    pub(crate) async fn close(&mut self) -> Result<()> {
        let result = self
            .cdp
            .call("Target.closeTarget", json!({"targetId": self.target_id}))
            .await?;
        anyhow::ensure!(
            result["success"].as_bool() == Some(true),
            "The owned Agent page did not close"
        );
        self.closed = true;
        Ok(())
    }

    /// Verifies that this owned page has no manual or remote work to preserve.
    pub(crate) async fn safe_to_park(
        &self,
        idle: Duration,
        project_id: &str,
    ) -> Result<Option<String>> {
        if let Some(reason) = crate::browser_lifecycle::page_safe_to_park(&self.cdp, idle).await? {
            return Ok(Some(reason));
        }
        let busy = self.call("agentBusy", json!([project_id])).await?;
        match busy.as_bool() {
            Some(false) => Ok(None),
            Some(true) => Ok(Some("The Agent page reports active work".to_string())),
            None => anyhow::bail!("The Agent page did not report a valid activity state"),
        }
    }

    /// Returns true while the page connection is open.
    pub(crate) fn is_alive(&self) -> bool {
        self.cdp.is_alive()
    }

    /// Loads the URL in the background page.
    pub(crate) async fn navigate(&self, url: &str) -> Result<()> {
        let result = self.cdp.call("Page.navigate", json!({"url": url})).await?;
        if let Some(error) = result.get("errorText").and_then(Value::as_str) {
            anyhow::bail!("Chrome could not open the Agent page: {error}");
        }
        Ok(())
    }

    /// Calls a browser runtime method in this page.
    pub(crate) async fn call(&self, method: &str, args: Value) -> Result<Value> {
        self.call_with_timeout(method, args, Duration::from_secs(30))
            .await
    }

    /// Calls a browser runtime method with a specified time limit.
    pub(crate) async fn call_with_timeout(
        &self,
        method: &str,
        args: Value,
        timeout: Duration,
    ) -> Result<Value> {
        ChromeEngine::eval_flow_method_on(&self.cdp, method, args, true, timeout).await
    }

    /// Assigns local paths to the temporary file input in the Agent page.
    pub(crate) async fn stage_agent_files(&self, files: &[String]) -> Result<()> {
        set_local_files(&self.cdp, "window.__flowMcp.stageMediaFiles()", files, None).await
    }

    /// Binds the Agent runtime to the specified project page.
    pub(crate) async fn bind_agent(&self, project_id: &str) -> Result<bool> {
        let result = bind_browser_instances(
            &self.cdp,
            "window.__flowMcp?.agentPrototype()",
            "bindAgent",
            project_id,
        )
        .await?;
        Ok(result.and_then(|value| value.as_bool()).unwrap_or(false))
    }
}

impl Drop for BackgroundPage {
    /// Removes abandoned owned pages without touching other targets.
    fn drop(&mut self) {
        if !self.closed
            && let Ok(runtime) = tokio::runtime::Handle::try_current()
        {
            let cdp = Arc::clone(&self.cdp);
            let id = self.target_id.clone();
            runtime.spawn(async move {
                let _ = cdp
                    .call("Target.closeTarget", json!({"targetId": id}))
                    .await;
            });
        }
    }
}

/// Activity admission state shared by calls, detached jobs, and the idle monitor.
pub(crate) struct BrowserActivity {
    /// Read leases block the exclusive idle transition.
    gate: Arc<RwLock<()>>,
    /// Last completed or admitted activity and its change notification.
    changed: watch::Sender<Instant>,
    /// Number of live leases, including nested leases.
    active: AtomicUsize,
    /// First unresolved remote outcome; only explicit reconciliation can clear it.
    blocked: std::sync::Mutex<Option<String>>,
    /// Last temporary condition that prevents parking.
    skip: std::sync::Mutex<Option<String>>,
    /// Completed idle page replacements.
    parks: AtomicU64,
    /// Completed restores of the saved route.
    wakes: AtomicU64,
    /// Duration of the last restore in milliseconds.
    wake_ms: AtomicU64,
    /// Time of the last completed restore.
    woke_at: std::sync::Mutex<Option<Instant>>,
    /// Sequence of explicit remote submission attempts.
    mutations: AtomicU64,
    /// Counts every request to block parking, also when a block already exists.
    block_epoch: AtomicU64,
}

/// Read lease that protects browser work until its actual future completes.
pub(crate) struct BrowserLease {
    /// Shared counters and activity clock.
    activity: Arc<BrowserActivity>,
    /// Admission lock; the monitor never queues a write waiter.
    _guard: OwnedRwLockReadGuard<()>,
}

impl Drop for BrowserLease {
    /// Starts a fresh grace period after the last operation releases its lease.
    fn drop(&mut self) {
        self.activity.active.fetch_sub(1, Ordering::AcqRel);
        self.activity.changed.send_replace(Instant::now());
    }
}

impl BrowserActivity {
    /// Creates a cold controller and preserves any earlier unresolved outcome.
    pub(crate) fn new() -> Arc<Self> {
        let (changed, _) = watch::channel(Instant::now());
        let blocked = config::home_dir()
            .join("idle-block.json")
            .exists()
            .then(|| {
                "A previous remote operation needs reconciliation; inspect idle-block.json"
                    .to_string()
            });
        Arc::new(Self {
            gate: Arc::new(RwLock::new(())),
            changed,
            active: AtomicUsize::new(0),
            blocked: std::sync::Mutex::new(blocked),
            skip: std::sync::Mutex::new(None),
            parks: AtomicU64::new(0),
            wakes: AtomicU64::new(0),
            wake_ms: AtomicU64::new(0),
            woke_at: std::sync::Mutex::new(None),
            mutations: AtomicU64::new(0),
            block_epoch: AtomicU64::new(0),
        })
    }

    /// Records one completed page restore.
    pub(crate) fn record_wake(&self, elapsed: Duration) {
        self.wakes.fetch_add(1, Ordering::Relaxed);
        self.wake_ms.store(
            elapsed.as_millis().min(u64::MAX as u128) as u64,
            Ordering::Relaxed,
        );
        if let Ok(mut woke) = self.woke_at.lock() {
            *woke = Some(Instant::now());
        }
        self.set_skip(None);
    }

    /// Returns true when a parked page was restored within `window`.
    pub(crate) fn woke_within(&self, window: Duration) -> bool {
        self.woke_at
            .lock()
            .ok()
            .and_then(|woke| *woke)
            .is_some_and(|at| at.elapsed() < window)
    }

    /// Sets a bounded temporary diagnostic without changing the idle clock.
    fn set_skip(&self, reason: Option<String>) {
        if let Ok(mut slot) = self.skip.lock() {
            *slot = reason;
        }
    }

    /// Returns the first unresolved outcome, failing closed on lock errors.
    fn blocked_reason(&self) -> Option<String> {
        match self.blocked.lock() {
            Ok(value) => value.clone(),
            Err(_) => Some("Browser activity state is unavailable".to_string()),
        }
    }
}

impl ChromeEngine {
    /// Returns the front-end pin state for `flow_status`.
    pub(crate) fn frontend_pin_status(&self) -> Value {
        match &self.pin {
            Some(pin) => pin.status(),
            None => json!({ "enabled": false }),
        }
    }

    /// Returns the front-end pin shared by all page connections.
    pub(crate) fn frontend_pin(&self) -> Option<Arc<FrontendPin>> {
        self.pin.clone()
    }

    /// Marks a provider mutation and dispatches the click that starts it.
    pub(crate) async fn click_mutation(&self, point: &Value) -> Result<bool> {
        self.mark_mutation();
        self.click_point(point).await
    }

    /// Marks a provider mutation and activates the focused control with a trusted Enter key press.
    pub(crate) async fn activate_focused_mutation(&self) -> Result<()> {
        self.mark_mutation();
        crate::tile_menu::press_enter(self).await?;
        tokio::time::sleep(Duration::from_millis(300)).await;
        Ok(())
    }

    /// Assigns local `files` to the `<input>` element matching `selector` through CDP `DOM.setFileInputFiles`.
    pub(crate) async fn upload_files(&self, selector: &str, files: &[String]) -> Result<()> {
        let sel_json = serde_json::to_string(selector)?;
        let query_expr = format!("document.querySelector({})", sel_json);
        self.upload_mutating_files_to(&query_expr, files).await
    }

    /// Assigns local `files` to the `<input>` element that the JavaScript expression `query_expr` returns.
    pub(crate) async fn upload_files_to(&self, query_expr: &str, files: &[String]) -> Result<()> {
        let cdp = self.active_cdp().await?;
        set_local_files(&cdp, query_expr, files, None).await
    }

    /// Assigns files to a real upload input and records the provider dispatch boundary.
    pub(crate) async fn upload_mutating_files_to(
        &self,
        query_expr: &str,
        files: &[String],
    ) -> Result<()> {
        let cdp = self.active_cdp().await?;
        set_local_files(&cdp, query_expr, files, Some(self)).await
    }

    /// Subscribes to CDP network response events captured from the active page.
    pub(crate) async fn subscribe_network(
        &self,
    ) -> Result<tokio::sync::broadcast::Receiver<NetworkResponseEvent>> {
        self.ensure_page().await?;
        Ok(self.network_tx.subscribe())
    }

    /// Inserts exact automation text without marking it as an unsaved manual edit.
    pub(crate) async fn insert_automation_text(&self, text: &str) -> Result<()> {
        let value = serde_json::to_string(text)?;
        let arm = format!(
            "(() => {{ const state=window.__flowMcpInput; if (state) state.expectedInput={{text:{value},until:Date.now()+3000,target:document.activeElement,manualEvents:state.manualEvents}}; }})()"
        );
        self.cdp_call("Runtime.evaluate", json!({"expression":arm}))
            .await?;
        let result = self
            .cdp_call("Input.insertText", json!({"text":text}))
            .await;
        let _ = self.cdp_call("Runtime.evaluate", json!({"expression":"if (window.__flowMcpInput) window.__flowMcpInput.expectedInput=null;"})).await;
        result.map(|_| ())
    }

    /// Reads the sequence before an operation performs its preflight checks.
    pub(crate) fn mutation_sequence(&self) -> u64 {
        self.activity_state.mutations.load(Ordering::Acquire)
    }

    /// Records an imminent provider mutation before it can leave this process.
    pub(crate) fn mark_mutation(&self) {
        self.activity_state.mutations.fetch_add(1, Ordering::AcqRel);
    }

    /// Protects a call or detached job from the idle transition.
    pub(crate) async fn activity(&self) -> BrowserLease {
        let activity = Arc::clone(&self.activity_state);
        let guard = Arc::clone(&activity.gate).read_owned().await;
        activity.active.fetch_add(1, Ordering::AcqRel);
        activity.changed.send_replace(Instant::now());
        BrowserLease {
            activity,
            _guard: guard,
        }
    }

    /// Returns the count of block requests, so an operation can tell if it raised one.
    pub(crate) fn block_epoch(&self) -> u64 {
        self.activity_state.block_epoch.load(Ordering::Acquire)
    }

    /// Prevents automatic parking after an unresolved remote operation.
    pub(crate) fn block_idle(&self, reason: &str) {
        self.activity_state
            .block_epoch
            .fetch_add(1, Ordering::AcqRel);
        let reason: String = reason.chars().take(256).collect();
        if let Ok(mut blocked) = self.activity_state.blocked.lock() {
            if blocked.is_some() {
                return;
            }
            *blocked = Some(reason.clone());
        }
        let data = json!({"reason":reason,"recorded_at_ms":crate::db::now_epoch_ms()});
        if let Err(error) = crate::platform::write_private_file_atomic(
            &config::home_dir().join("idle-block.json"),
            data.to_string().as_bytes(),
        ) {
            eprintln!("Cannot persist the unresolved browser outcome: {error}");
        }
    }

    /// Clears an unresolved outcome with the reason `reason` after a read confirmed the state.
    pub(crate) fn clear_idle_block_matching(&self, reason: &str) {
        let matches = self
            .activity_state
            .blocked
            .lock()
            .is_ok_and(|blocked| blocked.as_deref() == Some(reason));
        if matches {
            self.clear_idle_block();
        }
    }

    /// Clears an unresolved outcome after a later change completed with a confirmed result.
    pub(crate) fn clear_idle_block(&self) {
        let had_block = match self.activity_state.blocked.lock() {
            Ok(mut blocked) => blocked.take().is_some(),
            Err(_) => false,
        };
        if had_block
            && let Err(error) = std::fs::remove_file(config::home_dir().join("idle-block.json"))
            && error.kind() != std::io::ErrorKind::NotFound
        {
            eprintln!("Cannot remove the unresolved browser outcome file: {error}");
        }
    }

    /// Returns true when the page was restored from a park within `window`.
    pub(crate) fn woke_within(&self, window: Duration) -> bool {
        self.activity_state.woke_within(window)
    }

    /// Returns true while the owned Flow page is parked on a blank target.
    pub(crate) async fn is_parked(&self) -> bool {
        let inner = self.inner.lock().await;
        inner
            .as_ref()
            .is_some_and(|active| active.cdp.is_alive() && active.resume_url.is_some())
    }

    /// Reads controller state without CDP, navigation, or idle-clock updates.
    pub(crate) async fn runtime_status(&self) -> Value {
        let activity = &self.activity_state;
        let inner = self.inner.lock().await;
        let state = match inner.as_ref() {
            Some(active) if active.cdp.is_alive() && active.resume_url.is_some() => "parked",
            Some(active) if active.cdp.is_alive() => "ready",
            Some(_) => "disconnected",
            None => "cold",
        };
        json!({
            "state":state, "idle_enabled":config::browser_idle_secs() > 0,
            "idle_timeout_secs":config::browser_idle_secs(),
            "idle_seconds":activity.changed.borrow().elapsed().as_secs(),
            "active_leases":activity.active.load(Ordering::Acquire),
            "blocked_reason":activity.blocked_reason(),
            "park_skip_reason":activity.skip.lock().ok().and_then(|v|v.clone()),
            "park_count":activity.parks.load(Ordering::Relaxed),
            "wake_count":activity.wakes.load(Ordering::Relaxed),
            "last_wake_ms":activity.wake_ms.load(Ordering::Relaxed),
            "profile_preserved":true,
            "chrome_pid":inner.as_ref().and_then(|a|a.managed.process_id()),
        })
    }

    /// Starts one event-driven idle monitor with weak references to the service.
    pub(crate) fn start_idle_monitor(
        self: &Arc<Self>,
        queue: Arc<JobQueue>,
        agent: Arc<AgentChat>,
    ) {
        let seconds = config::browser_idle_secs();
        if seconds == 0 {
            return;
        }
        let engine = Arc::downgrade(self);
        let queue = Arc::downgrade(&queue);
        let agent = Arc::downgrade(&agent);
        let activity = Arc::clone(&self.activity_state);
        let mut changed = activity.changed.subscribe();
        tokio::spawn(async move {
            let idle = Duration::from_secs(seconds);
            loop {
                let last = *changed.borrow_and_update();
                tokio::select! {
                    value = changed.changed() => { if value.is_err() { break; } continue; }
                    _ = tokio::time::sleep_until(last + idle) => {}
                }
                let (Some(engine), Some(queue), Some(agent)) =
                    (engine.upgrade(), queue.upgrade(), agent.upgrade())
                else {
                    break;
                };
                let parked = engine.try_park(&queue, &agent, idle).await;
                drop(engine);
                drop(queue);
                drop(agent);
                if parked {
                    if changed.changed().await.is_err() {
                        break;
                    }
                } else {
                    tokio::select! {
                        value = changed.changed() => { if value.is_err() { break; } }
                        _ = tokio::time::sleep(PARK_RETRY) => {}
                    }
                }
            }
        });
    }

    /// Acquires exclusive admission, then checks work and page safety before parking.
    async fn try_park(&self, queue: &JobQueue, agent: &AgentChat, idle: Duration) -> bool {
        let activity = &self.activity_state;
        // Never await a writer: calls can acquire nested read leases.
        let Ok(_transition) = Arc::clone(&activity.gate).try_write_owned() else {
            return false;
        };
        if activity.changed.borrow().elapsed() < idle {
            return false;
        }
        if activity.blocked_reason().is_some() {
            return true;
        }
        if self.has_login_chrome().await || self.is_window_visible() {
            activity.set_skip(Some("Interactive login owns the browser".to_string()));
            return false;
        }
        let Ok(_execution) = queue.try_lock_execution() else {
            return false;
        };
        if queue.has_active_jobs().await {
            return false;
        }
        let _ensure = self.ensure_lock.lock().await;
        let mut inner = self.inner.lock().await;
        let Some(active) = inner.as_mut() else {
            return true;
        };
        if active.resume_url.is_some() {
            return true;
        }
        match page_safe_to_park(&active.cdp, idle).await {
            Ok(Some(reason)) => {
                activity.set_skip(Some(reason));
                return false;
            }
            Err(_) => {
                activity.set_skip(Some("Cannot verify page activity".to_string()));
                return false;
            }
            Ok(None) => {}
        }
        if let Err(error) = agent.park_idle_page(idle).await {
            activity.set_skip(Some(error.to_string()));
            return false;
        }
        match replace_main_page(active, self.network_tx.clone(), self.frontend_pin(), idle).await {
            Ok(changed) => {
                if changed {
                    activity.parks.fetch_add(1, Ordering::Relaxed);
                }
                activity.set_skip(None);
                true
            }
            Err(_) => {
                activity.set_skip(Some("Cannot park the owned page".to_string()));
                false
            }
        }
    }
}

/// Installs a small observer in current and future documents of an owned target.
pub(crate) async fn install_activity_probe(cdp: &CdpConnection) -> Result<()> {
    cdp.call(
        "Page.addScriptToEvaluateOnNewDocument",
        json!({"source":INPUT_PROBE}),
    )
    .await?;
    cdp.call("Runtime.evaluate", json!({"expression":INPUT_PROBE}))
        .await?;
    Ok(())
}

/// Arms the per-input automation token that suppresses the trusted change event.
pub(crate) async fn arm_automation_file(cdp: &CdpConnection, object_id: &str) -> Result<()> {
    let marked = cdp
        .call(
            "Runtime.callFunctionOn",
            json!({"objectId": object_id, "functionDeclaration":"function(){const s=window.__flowMcpInput;if(s){s.automatingInputs.set(this,Date.now()+15000);s.automationUncertain+=1}}", "returnByValue":true}),
        )
        .await?;
    anyhow::ensure!(
        marked.get("exceptionDetails").is_none(),
        "Automation file token did not arm"
    );
    Ok(())
}

/// Returns true when two URLs target the same route, ignoring query and fragment.
pub(crate) fn same_route(left: &str, right: &str) -> bool {
    let parse = |value: &str| url::Url::parse(value).ok();
    match (parse(left), parse(right)) {
        (Some(a), Some(b)) => {
            a.scheme() == b.scheme()
                && a.host_str() == b.host_str()
                && a.port_or_known_default() == b.port_or_known_default()
                && a.path().trim_end_matches('/') == b.path().trim_end_matches('/')
        }
        _ => false,
    }
}

/// Accepts a restored route when it matches the saved route or shows that the session ended.
///
/// A saved route that redirects to Google sign-in or a Flow landing page means that the
/// session expired while the page was parked. The page then stays on that route, so the
/// sign-in checks and `flow_login` can recover. Any other route change is an error.
pub(crate) fn check_restored_route(final_url: &str, saved: &str) -> Result<()> {
    if same_route(final_url, saved) {
        return Ok(());
    }
    let signed_out = crate::auth::is_about_landing_url(final_url)
        || url::Url::parse(final_url)
            .is_ok_and(|parsed| parsed.host_str() == Some("accounts.google.com"));
    anyhow::ensure!(
        signed_out,
        "Restored route {final_url} differs from the saved route {saved}"
    );
    Ok(())
}

/// Waits for the requested document with a single bounded navigation deadline.
///
/// A document that is still `interactive` after this grace time counts as ready, so a page
/// that never reaches `complete` cannot block the restore.
pub(crate) async fn navigate_page(cdp: &CdpConnection, url: &str) -> Result<()> {
    const COMPLETE_GRACE: Duration = Duration::from_secs(12);
    const SETTLE: Duration = Duration::from_millis(350);
    tokio::time::timeout(Duration::from_secs(25), async {
        let started = Instant::now();
        let result = cdp.call("Page.navigate", json!({"url":url})).await?;
        if let Some(error) = result.get("errorText").and_then(Value::as_str) {
            anyhow::bail!("Chrome navigation failed: {error}");
        }
        let frame_id = result["frameId"].as_str().context("Navigation frame ID is missing")?;
        let loader_id = result["loaderId"].as_str();
        loop {
            let tree = cdp.call("Page.getFrameTree", json!({})).await?;
            let frame = tree.pointer("/frameTree/frame").context("Navigation frame is missing")?;
            let committed = frame["id"].as_str() == Some(frame_id)
                && match loader_id {
                    Some(loader) => frame["loaderId"].as_str() == Some(loader),
                    None => frame["url"].as_str() == Some(url),
                };
            let result = cdp.call("Runtime.evaluate", json!({
                "expression":"({ready:document.readyState,url:location.href})", "returnByValue":true,
            })).await?;
            let state = result.pointer("/result/value").and_then(|v| v["ready"].as_str());
            let ready = match state {
                Some("complete") => true,
                Some("interactive") => started.elapsed() >= COMPLETE_GRACE,
                _ => false,
            };
            if committed && ready {
                // The front end needs a short time after `load` to show the project data.
                tokio::time::sleep(SETTLE).await;
                return Ok(());
            }
            tokio::time::sleep(Duration::from_millis(250)).await;
        }
    }).await.context("Chrome navigation did not become ready within 25 seconds")?
}

/// Checks trusted manual input, visible work, and unresolved uploads without navigation.
pub(crate) async fn page_safe_to_park(
    cdp: &CdpConnection,
    idle: Duration,
) -> Result<Option<String>> {
    let expression = format!(
        r#"(() => {{
      if (location.href === 'about:blank') return null;
      if (!['flow.google.com','labs.google','labs.google.com'].includes(location.hostname)) return 'A non-Flow page owns the target';
      const input = window.__flowMcpInput;
      if (!input) return 'Manual activity observer is unavailable';
      if (input.dirty) return 'Manual input needs review before parking';
      if (input.automationUncertain > 0) return 'An automated file upload did not confirm cleanup';
      if (typeof input.hasManualFile !== 'function' || input.hasManualFile()) return 'A manually selected file needs review before parking';
      if (typeof input.hasUntrackedDraft !== 'function' || input.hasUntrackedDraft()) return 'An editable draft needs review before parking';
      if (Date.now() - input.last < {}) return 'Recent manual page activity';
      if (document.querySelector('[aria-busy="true"],[role="progressbar"]')) return 'The page reports active work';
      const state = window.__flowMcp?.runtimeIdleState?.();
      if (!state) return 'Flow runtime activity is unavailable';
      if (typeof state.upload_pending !== 'boolean' || !Number.isFinite(state.media_transfers) || state.media_transfers < 0) return 'Flow runtime activity is invalid';
      if (state.upload_pending || state.media_transfers) return 'An upload or media transfer is active';
      return null;
    }})()"#,
        idle.as_millis()
    );
    let result = cdp
        .call(
            "Runtime.evaluate",
            json!({"expression":expression,"returnByValue":true}),
        )
        .await?;
    anyhow::ensure!(
        result.get("exceptionDetails").is_none(),
        "Idle probe failed"
    );
    let value = result
        .pointer("/result/value")
        .context("Idle probe did not return state")?;
    match value {
        Value::Null => Ok(None),
        Value::String(reason) => Ok(Some(reason.clone())),
        _ => anyhow::bail!("Idle probe returned invalid state"),
    }
}

/// Replaces only the owned main target with one blank keeper and saves its route.
async fn replace_main_page(
    active: &mut crate::engine::ActiveChrome,
    network_tx: tokio::sync::broadcast::Sender<crate::engine::NetworkResponseEvent>,
    pin: Option<Arc<FrontendPin>>,
    idle: Duration,
) -> Result<bool> {
    let result = active
        .cdp
        .call(
            "Runtime.evaluate",
            json!({"expression":"location.href","returnByValue":true}),
        )
        .await?;
    let url = result
        .pointer("/result/value")
        .and_then(Value::as_str)
        .context("No active route")?
        .to_string();
    if url == "about:blank" {
        return Ok(false);
    }
    let target = active
        .cdp
        .call(
            "Target.createTarget",
            json!({"url":"about:blank","background":true}),
        )
        .await?;
    let id = target["targetId"]
        .as_str()
        .context("No keeper target ID")?
        .to_string();
    let connected = async {
        let socket = page_target_socket(&active.managed.http_endpoint, &id).await?;
        let cdp = Arc::new(CdpConnection::connect_page(&socket, network_tx, pin).await?);
        install_activity_probe(&cdp).await?;
        Ok::<_, anyhow::Error>(cdp)
    }
    .await;
    let cdp = match connected {
        Ok(cdp) => cdp,
        Err(error) => {
            let _ = active
                .cdp
                .call("Target.closeTarget", json!({"targetId":id}))
                .await;
            return Err(error);
        }
    };
    let closed = async {
        anyhow::ensure!(
            page_safe_to_park(&active.cdp, idle).await?.is_none(),
            "The owned page became active before parking"
        );
        let current = active
            .cdp
            .call(
                "Runtime.evaluate",
                json!({"expression":"location.href","returnByValue":true}),
            )
            .await?;
        anyhow::ensure!(
            current.pointer("/result/value").and_then(Value::as_str) == Some(url.as_str()),
            "The owned page route changed before parking"
        );
        let result = cdp
            .call("Target.closeTarget", json!({"targetId":active.target_id}))
            .await?;
        anyhow::ensure!(
            result["success"].as_bool() == Some(true),
            "The owned page did not close"
        );
        Ok::<_, anyhow::Error>(())
    }
    .await;
    if let Err(error) = closed {
        let _ = cdp.call("Target.closeTarget", json!({"targetId":id})).await;
        return Err(error);
    }
    active.cdp = cdp;
    active.target_id = id;
    active.resume_url = Some(url);
    Ok(true)
}
