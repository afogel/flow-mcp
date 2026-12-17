// Copyright 2026 ByteLand Technology Limited
// SPDX-License-Identifier: MIT

//! Compact Agent turn results, the live state of their media, and turn waits.
//!
//! Flow keeps the media status of a turn at the value that it had when the turn
//! ended, so a video stays "scheduled" after it is done or after Flow refuses it.
//! This module asks Flow for the live state of each media item, removes a repeated
//! reply, and removes the raw rich content unless the caller asks for it.

use anyhow::{Context, Result};
use serde_json::{Map, Value, json};
use std::collections::{HashMap, HashSet};
use tokio::time::{Duration, Instant, sleep};

use crate::engine::{BackgroundPage, checked_runtime_result};

/// Media states that do not change again.
const FINAL_STATES: [&str; 3] = ["done", "failed", "not_created"];

/// Explanation for media that Flow did not have in one lookup.
const NOT_FOUND_NOTE: &str = "Flow has no media with this ID now. This usually means that Flow refused the prompt or a reference image. Use the wait action to confirm it.";

/// Explanation for media that Flow did not have in consecutive lookups after the turn ended.
const NOT_CREATED_NOTE: &str = "Flow did not make this media: it had no media with this ID in consecutive checks after the turn ended. Flow does this when it refuses a prompt or a reference image under its content policy, and it then charges no credits. Ask the Agent for the reason, then change the prompt or the keyframe. Do not send the same request again.";

/// Consecutive `not_found` lookups after which a wait reports `not_created`.
const NOT_FOUND_CONFIRMATIONS: u32 = 2;

/// Maximum length of a media label in a compact result.
const LABEL_LIMIT: usize = 120;

/// Time between turn checks while the Agent works.
const TURN_POLL: Duration = Duration::from_secs(2);

/// Time between media checks after the turn ends.
const MEDIA_POLL: Duration = Duration::from_secs(8);

/// Kind and label of one media item in the rich content of a turn.
struct MediaHint {
    /// Media kind: `video`, `image`, or `audio`.
    kind: String,
    /// Gallery label (usually the prompt).
    label: Option<String>,
}

/// Progress of a turn for a wait.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum WaitState {
    /// The Agent waits for an answer or a permission.
    NeedsResponse,
    /// The Agent or a media item still works.
    Working,
    /// The turn and all of its media are finished.
    Finished,
}

impl WaitState {
    /// Returns the name of the state in tool results.
    fn as_str(self) -> &'static str {
        match self {
            Self::NeedsResponse => "needs_response",
            Self::Working => "working",
            Self::Finished => "finished",
        }
    }
}

/// Collects media kinds and labels from gallery options in rich content.
fn collect_hints(value: &Value, hints: &mut HashMap<String, MediaHint>) {
    match value {
        Value::Array(items) => items.iter().for_each(|item| collect_hints(item, hints)),
        Value::Object(fields) => {
            for kind in ["video", "image", "audio"] {
                if let Some(id) = fields
                    .get(kind)
                    .and_then(|v| v.get("literalString"))
                    .and_then(Value::as_str)
                {
                    let label = fields
                        .get("label")
                        .and_then(|v| v.get("literalString"))
                        .and_then(Value::as_str)
                        .map(short_label);
                    hints.insert(
                        id.to_string(),
                        MediaHint {
                            kind: kind.to_string(),
                            label,
                        },
                    );
                }
            }
            fields.values().for_each(|item| collect_hints(item, hints));
        }
        _ => {}
    }
}

/// Shortens a label to `LABEL_LIMIT` characters.
fn short_label(text: &str) -> String {
    let text = text.trim();
    if text.chars().count() <= LABEL_LIMIT {
        return text.to_string();
    }
    let mut short: String = text.chars().take(LABEL_LIMIT).collect();
    short.push('…');
    short
}

/// Returns one copy of a reply that is the same text two times, separated by a blank line.
fn collapse_repeat(text: &str) -> &str {
    let trimmed = text.trim();
    let half = trimmed.len().saturating_sub(2) / 2;
    match (
        trimmed.get(..half),
        trimmed.get(half..half + 2),
        trimmed.get(half + 2..),
    ) {
        (Some(first), Some("\n\n"), Some(second)) if !first.is_empty() && first == second => first,
        _ => text,
    }
}

/// Removes repeated rich content blocks and keeps the first copy of each.
fn dedupe_blocks(blocks: &mut Vec<Value>) {
    let mut seen = HashSet::new();
    blocks.retain(|block| seen.insert(block.to_string()));
}

/// Compacts one turn: removes repeated text, adds media kinds and labels, and drops raw rich content.
fn compact_turn(turn: &mut Value, verbose: bool) {
    let Some(assistant) = turn.get_mut("assistant").and_then(Value::as_object_mut) else {
        return;
    };
    let mut hints = HashMap::new();
    if let Some(rich) = assistant.get("rich_content") {
        collect_hints(rich, &mut hints);
    }
    if let Some(text) = assistant.get("text").and_then(Value::as_str) {
        let text = collapse_repeat(text).to_string();
        assistant.insert("text".into(), Value::String(text));
    }
    if verbose {
        if let Some(Value::Array(blocks)) = assistant.get_mut("rich_content") {
            dedupe_blocks(blocks);
        }
    } else {
        assistant.remove("rich_content");
    }
    let Some(Value::Array(media)) = assistant.get_mut("media") else {
        return;
    };
    for item in media.iter_mut().filter_map(Value::as_object_mut) {
        let id = item
            .get("media_id")
            .and_then(Value::as_str)
            .unwrap_or_default();
        if let Some(hint) = hints.get(id) {
            item.insert("kind".into(), Value::String(hint.kind.clone()));
            if let Some(label) = &hint.label {
                item.insert("label".into(), Value::String(label.clone()));
            }
        }
        let flow_status = item
            .get("status")
            .and_then(Value::as_str)
            .unwrap_or_default();
        if flow_status == "success" {
            item.insert("status".into(), Value::String("done".into()));
        }
        if item.get("error").is_some_and(Value::is_null) {
            item.remove("error");
        }
    }
}

/// Returns the media items of a turn whose state can still change.
fn open_media(turn: &Value) -> Vec<Value> {
    turn["assistant"]["media"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|item| !FINAL_STATES.contains(&item["status"].as_str().unwrap_or_default()))
        .map(|item| json!({ "media_id": item["media_id"], "kind": item["kind"] }))
        .collect()
}

/// Replaces the stored status of open media items with the live state from Flow.
async fn reconcile_media(page: &BackgroundPage, turn: &mut Value) {
    let queries = open_media(turn);
    if queries.is_empty() {
        return;
    }
    let Ok(result) = page.call("lookupMedia", json!([queries])).await else {
        return;
    };
    let in_progress = turn["status"].as_str() == Some("in_progress");
    let mut states: HashMap<String, Value> = HashMap::new();
    for state in result["media"].as_array().into_iter().flatten() {
        if let Some(id) = state["media_id"].as_str() {
            states.insert(id.to_string(), state.clone());
        }
    }
    if let Some(Value::Array(media)) = turn.pointer_mut("/assistant/media") {
        for item in media.iter_mut().filter_map(Value::as_object_mut) {
            let id = item
                .get("media_id")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let Some(state) = states.get(id) else {
                continue;
            };
            apply_state(item, state, in_progress);
        }
    }
}

/// Writes the live state of one media item into its compact turn entry.
fn apply_state(item: &mut Map<String, Value>, state: &Value, in_progress: bool) {
    if let Some(stored) = item.get("status").cloned() {
        item.insert("stored_status".into(), stored);
    }
    let live = state["status"].as_str().unwrap_or("unknown");
    let status = match live {
        "done" => "done",
        "not_found" if !in_progress => "not_found",
        _ => "pending",
    };
    item.insert("status".into(), Value::String(status.into()));
    if let Some(asset_id) = state["asset_id"].as_str() {
        item.insert("asset_id".into(), Value::String(asset_id.into()));
    }
    if status == "not_found" {
        item.insert("note".into(), Value::String(NOT_FOUND_NOTE.into()));
    }
    if live == "unknown"
        && let Some(error) = state["error"].as_str()
    {
        item.insert("lookup_error".into(), Value::String(error.into()));
    }
}

/// Compacts the turns of an Agent result and, when `reconcile` is true, reads live media states.
pub(crate) async fn present(
    page: &BackgroundPage,
    value: &mut Value,
    verbose: bool,
    reconcile: bool,
) {
    if let Some(turn) = value.get_mut("turn").filter(|turn| turn.is_object()) {
        compact_turn(turn, verbose);
        if reconcile {
            reconcile_media(page, turn).await;
        }
    }
    if let Some(Value::Array(turns)) = value.get_mut("turns") {
        turns
            .iter_mut()
            .for_each(|turn| compact_turn(turn, verbose));
    }
}

/// Marks media `not_created` after `NOT_FOUND_CONFIRMATIONS` consecutive `not_found` lookups.
fn confirm_not_created(turn: &mut Value, misses: &mut HashMap<String, u32>) {
    let Some(Value::Array(media)) = turn.pointer_mut("/assistant/media") else {
        return;
    };
    for item in media.iter_mut().filter_map(Value::as_object_mut) {
        let id = item
            .get("media_id")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();
        if item.get("status").and_then(Value::as_str) != Some("not_found") {
            misses.remove(&id);
            continue;
        }
        let count = misses.entry(id).or_insert(0);
        *count += 1;
        if *count >= NOT_FOUND_CONFIRMATIONS {
            item.insert("status".into(), Value::String("not_created".into()));
            item.insert("note".into(), Value::String(NOT_CREATED_NOTE.into()));
        }
    }
}

/// Returns the wait progress of a compact turn.
fn wait_state(turn: &Value) -> WaitState {
    match turn["status"].as_str().unwrap_or_default() {
        "action_required" => WaitState::NeedsResponse,
        "in_progress" => WaitState::Working,
        _ if open_media(turn).is_empty() => WaitState::Finished,
        _ => WaitState::Working,
    }
}

/// Request for one turn wait.
pub(crate) struct WaitRequest<'a> {
    /// Agent page bound to the project.
    pub(crate) page: &'a BackgroundPage,
    /// Google Flow project ID.
    pub(crate) project_id: &'a str,
    /// Agent session ID.
    pub(crate) session_id: &'a str,
    /// Turn number, or the latest turn when `None`.
    pub(crate) turn: Option<u32>,
    /// Maximum wait.
    pub(crate) timeout: Duration,
    /// Keep raw rich content in the result.
    pub(crate) verbose: bool,
}

/// Returns the number of the latest turn in a session.
async fn latest_turn(request: &WaitRequest<'_>) -> Result<u64> {
    let args = json!({
        "action": "list_messages",
        "project_id": request.project_id,
        "session_id": request.session_id,
        "limit": 1,
    });
    let value = checked_runtime_result(request.page.call("agentOp", json!([args])).await?)?;
    value["turns"]
        .as_array()
        .and_then(|turns| turns.last())
        .and_then(|turn| turn["turn"].as_u64())
        .context("The session has no turns")
}

/// Waits until the turn needs a response, or the turn and all of its media finish, or the time ends.
pub(crate) async fn wait_for_turn(request: WaitRequest<'_>) -> Result<Value> {
    let turn = match request.turn {
        Some(turn) => u64::from(turn),
        None => latest_turn(&request).await?,
    };
    let args = json!({
        "action": "get_turn",
        "project_id": request.project_id,
        "session_id": request.session_id,
        "turn": turn,
    });
    let started = Instant::now();
    let mut misses = HashMap::new();
    loop {
        let mut value =
            checked_runtime_result(request.page.call("agentOp", json!([args.clone()])).await?)?;
        present(request.page, &mut value, request.verbose, true).await;
        confirm_not_created(&mut value["turn"], &mut misses);
        let state = wait_state(&value["turn"]);
        let waited = started.elapsed();
        if state != WaitState::Working || waited >= request.timeout {
            value["wait"] = json!({
                "state": state.as_str(),
                "timed_out": state == WaitState::Working,
                "waited_secs": waited.as_secs(),
            });
            return Ok(value);
        }
        let pause = if value["turn"]["status"].as_str() == Some("in_progress") {
            TURN_POLL
        } else {
            MEDIA_POLL
        };
        sleep(pause.min(request.timeout.saturating_sub(waited))).await;
    }
}
