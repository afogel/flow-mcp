// Copyright 2026 ByteLand Technology Limited
// SPDX-License-Identifier: MIT

//! Style packs of the Google Flow account.
//!
//! A style pack is a preset look, such as "Golden hour" or "Low angle". Flow keeps the list
//! for the account, not for a project. A prompt for images takes one style pack.

use anyhow::{Result, ensure};
use serde_json::{Value, json};

use crate::assets::AssetsParams;
use crate::engine::{ChromeEngine, checked_runtime_result};
use crate::project::ensure_signed_in_flow_page;

/// How to use a style pack name from the list.
const USAGE: &str = "Use a name with flow_generate style_pack (mode \"image\", one per prompt) or flow_agent style_packs. For a styled video, make a styled image first and use it as the start frame.";

/// Returns true when a `flow_assets` kind asks for the style packs.
pub(crate) fn is_style_pack_kind(kind: &str) -> bool {
    matches!(
        kind.trim().to_ascii_lowercase().as_str(),
        "style_pack" | "style_packs" | "style" | "styles"
    )
}

/// Returns true when a style pack matches the substring `query` in its name, handle, or group.
fn pack_matches(pack: &Value, query: &str) -> bool {
    ["name", "handle", "category"].iter().any(|field| {
        pack[field]
            .as_str()
            .is_some_and(|text| text.to_lowercase().contains(query))
    })
}

/// Lists the style packs of the account for `flow_assets` with `kind: "style_pack"`.
///
/// Needs a signed-in Flow page, not an open project.
pub(crate) async fn list_style_packs(engine: &ChromeEngine, req: &AssetsParams) -> Result<Value> {
    ensure!(
        req.collection.is_none() && req.refresh.is_none(),
        "collection and refresh do not apply to style packs"
    );
    ensure_signed_in_flow_page(engine).await?;
    let mut result =
        checked_runtime_result(engine.call_flow_async("listStylePacks", json!([])).await?)?;
    let query = req
        .query
        .as_deref()
        .map(|text| text.trim().to_lowercase())
        .filter(|text| !text.is_empty());
    let packs: Vec<Value> = result["style_packs"]
        .as_array_mut()
        .map(std::mem::take)
        .unwrap_or_default()
        .into_iter()
        .filter(|pack| query.as_deref().is_none_or(|text| pack_matches(pack, text)))
        .take(req.limit.unwrap_or(usize::MAX))
        .collect();
    Ok(json!({ "count": packs.len(), "style_packs": packs, "usage": USAGE }))
}
