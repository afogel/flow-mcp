// Copyright 2026 ByteLand Technology Limited
// SPDX-License-Identifier: MIT

//! Keeps the Flow page rendering when its Chrome window is minimized or hidden.
//!
//! A minimized window makes Chrome report `visibilityState` as `hidden`. The page then stops
//! rendering frames. After a page reload in this state, the Flow loading overlay keeps
//! `opacity: 1` and `pointer-events: auto`, and the page ignores the submit click.
//! Focus emulation makes the page act as a focused page, so it renders again while the
//! window stays minimized.

use std::time::Duration;

use anyhow::Result;
use serde_json::{Value, json};
use tokio::time::{Instant, sleep};

use crate::engine::ChromeEngine;

/// Longest wait for the loading overlay to leave the page after focus emulation starts.
const OVERLAY_WAIT: Duration = Duration::from_secs(5);

/// Pause between two page state reads.
const POLL: Duration = Duration::from_millis(100);

/// Page script that reports the visibility state and whether a loading overlay is present.
const STATE_JS: &str = r#"({
  hidden: document.visibilityState !== "visible",
  overlay: Boolean(document.querySelector("flow-loading-page, .projects-loading-container")),
})"#;

/// Reads the page state that this module checks.
async fn read_state(engine: &ChromeEngine) -> Result<(bool, bool)> {
    let res = engine
        .cdp_call(
            "Runtime.evaluate",
            json!({ "expression": STATE_JS, "returnByValue": true }),
        )
        .await?;
    let state = res.pointer("/result/value").cloned().unwrap_or(Value::Null);
    Ok((
        state["hidden"].as_bool().unwrap_or(false),
        state["overlay"].as_bool().unwrap_or(false),
    ))
}

/// Turns on focus emulation and returns `true` when the page was hidden before.
///
/// Chrome keeps the setting while the CDP session of the page lives, also after a reload.
/// When the page was hidden, this function waits for the loading overlay to leave. The step
/// is best effort: a failed command does not fail the job, because the job can still succeed
/// on a page that renders.
pub(crate) async fn keep_page_rendering(engine: &ChromeEngine) -> Result<bool> {
    let hidden = read_state(engine).await?.0;
    let _ = engine
        .cdp_call(
            "Emulation.setFocusEmulationEnabled",
            json!({ "enabled": true }),
        )
        .await;
    if hidden {
        let overlay_by = Instant::now() + OVERLAY_WAIT;
        while read_state(engine).await?.1 && Instant::now() < overlay_by {
            sleep(POLL).await;
        }
    }
    Ok(hidden)
}
