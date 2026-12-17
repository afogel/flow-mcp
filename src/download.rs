// Copyright 2026 ByteLand Technology Limited
// SPDX-License-Identifier: MIT

//! Streaming media downloads, signed CDN detection, on-demand ID lookup, and SQLite indexing.

use anyhow::{Context, Result};
use base64::{Engine as _, engine::general_purpose::STANDARD as BASE64};
use serde_json::{Value, json};
use std::path::{Component, Path, PathBuf};
use std::sync::OnceLock;
use tokio::io::{AsyncWriteExt, BufWriter};
use tokio::time::Duration;
use url::Url;

use crate::assets::{DownloadParams, FlowAsset, reload_open_project, resolve_asset};
use crate::config::downloads_dir;
use crate::db::{DownloadRecord, FlowDb, NewDownloadRecord};
use crate::engine::{ChromeEngine, DEFAULT_CHROME_UA};
use crate::media_files::{
    MEDIA_KIND_MISMATCH_TAG, disambiguate_dest, natural_asset_filename, resolve_stored_path,
    validate_content_type_header, validate_downloaded_file,
};
use crate::platform::create_private_dir_all;
use crate::project::ensure_signed_in_flow_page;
use crate::project_route::project_id_from_url;
use crate::queue::JobQueue;

/// Default upper bound for one downloaded file, including streamed transfers.
const DEFAULT_DOWNLOAD_BYTES: u64 = 2 * 1024 * 1024 * 1024;
/// Maximum bytes in one decoded browser transfer reply.
const BROWSER_CHUNK_BYTES: usize = 262_144;
/// Marker that prevents a rejected oversized file from being fetched twice.
const DOWNLOAD_LIMIT_TAG: &str = "[download_limit]";

/// Reads the shared download byte limit without accepting values that JavaScript rounds.
fn download_byte_limit() -> Result<u64> {
    let value = match std::env::var("FLOW_MCP_MAX_DOWNLOAD_BYTES") {
        Ok(raw) => raw
            .parse::<u64>()
            .context("FLOW_MCP_MAX_DOWNLOAD_BYTES must be a positive integer")?,
        Err(std::env::VarError::NotPresent) => DEFAULT_DOWNLOAD_BYTES,
        Err(error) => return Err(error).context("Cannot read FLOW_MCP_MAX_DOWNLOAD_BYTES"),
    };
    anyhow::ensure!(
        value > 0 && value <= 9_007_199_254_740_991,
        "FLOW_MCP_MAX_DOWNLOAD_BYTES must be in 1..=9007199254740991"
    );
    Ok(value)
}

/// Source location for the media bytes of one [`FlowAsset`].
#[derive(Debug, Clone)]
enum DownloadSource {
    /// Pre-populated signed CDN URL that `reqwest` streams without session cookies.
    DirectSigned {
        /// Signed HTTPS media URL.
        url: String,
        /// Optional primary media ID for a fallback lookup if the direct URL fails.
        fallback_media_id: Option<String>,
    },
    /// Media ID for an on-demand `as29s` lookup, with an optional unsigned store URL.
    ResolveMediaId {
        /// Primary media ID for `resolveVideoUrl`.
        media_id: String,
        /// Optional unsigned URL from the project store for fallback.
        fallback_url: Option<String>,
    },
    /// Unsigned media URL when the asset has no media ID.
    UnsignedUrl(String),
}

/// Ordered URL candidates and media kind from `resolveVideoUrl`.
struct ResolvedMediaUrls {
    /// Candidate URLs with signed direct URLs before unsigned URLs.
    urls: Vec<String>,
    /// Media family from the `as29s` wire message when present.
    media_kind: Option<String>,
}

/// Returns the shared HTTP client for streaming media downloads.
fn download_client() -> &'static reqwest::Client {
    static CLIENT: OnceLock<reqwest::Client> = OnceLock::new();
    CLIENT.get_or_init(|| {
        reqwest::Client::builder()
            .user_agent(DEFAULT_CHROME_UA)
            .connect_timeout(Duration::from_secs(30))
            // A limit on the full transfer stops a large file on a slow link. Thus the limit
            // applies to each read: the download fails only when no data arrives.
            .read_timeout(Duration::from_secs(60))
            .build()
            .unwrap_or_else(|_| reqwest::Client::new())
    })
}

/// Streams a direct HTTP media URL to a staging file and omits session cookies on signed CDNs.
async fn stream_http_to_temp(
    engine: &ChromeEngine,
    media_url: &str,
    expected_kind: &str,
    temp_path: &Path,
) -> Result<(Option<String>, Option<String>, u64)> {
    let limit = download_byte_limit()?;
    let signed_url = is_signed_direct_url(media_url);
    let cookie_header = if signed_url {
        None
    } else {
        engine.cookie_header_for_url(media_url).await
    };
    let ua = engine.user_agent().await;
    let client = download_client();
    let mut req = client
        .get(media_url)
        .header(reqwest::header::USER_AGENT, ua);
    if !signed_url
        && let Ok(parsed) = Url::parse(media_url)
        && let Some(host) = parsed.host_str().map(str::to_ascii_lowercase)
        && (host == "flow.google.com"
            || host.ends_with(".google.com")
            || host.ends_with(".googleusercontent.com"))
    {
        req = req.header(reqwest::header::REFERER, "https://flow.google.com/");
    }
    if let Some(ref cookie) = cookie_header {
        req = req.header(reqwest::header::COOKIE, cookie);
    }

    let mut resp = req.send().await?.error_for_status()?;
    anyhow::ensure!(
        resp.content_length().is_none_or(|length| length <= limit),
        "{DOWNLOAD_LIMIT_TAG} Media exceeds the {limit} byte limit"
    );
    let raw_ct = resp
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .map(str::to_string);
    validate_content_type_header(raw_ct.as_deref(), expected_kind)?;
    let disp = resp
        .headers()
        .get(reqwest::header::CONTENT_DISPOSITION)
        .and_then(|v| v.to_str().ok())
        .map(str::to_string);

    let file = tokio::fs::File::create(temp_path).await?;
    let mut writer = BufWriter::new(file);
    let mut size_bytes = 0u64;
    while let Some(chunk) = resp.chunk().await? {
        anyhow::ensure!(
            chunk.len() as u64 <= limit.saturating_sub(size_bytes),
            "{DOWNLOAD_LIMIT_TAG} Media exceeds the {limit} byte limit"
        );
        writer.write_all(&chunk).await?;
        size_bytes += chunk.len() as u64;
    }
    writer.flush().await?;
    if size_bytes == 0 {
        anyhow::bail!("Media URL returned empty body");
    }
    let validated_ct = validate_downloaded_file(temp_path, raw_ct, expected_kind).await?;
    Ok((validated_ct, disp, size_bytes))
}

/// Streams authenticated media from the active page in bounded CDP replies.
async fn fetch_via_browser_to_temp(
    engine: &ChromeEngine,
    media_url: &str,
    expected_kind: &str,
    temp_path: &Path,
) -> Result<(Option<String>, Option<String>, u64)> {
    let limit = download_byte_limit()?;
    let info = engine
        .call_flow_async("beginMediaRead", json!([media_url, expected_kind, limit]))
        .await?;
    let id = info
        .get("id")
        .and_then(Value::as_str)
        .context("Browser fetch returned no transfer ID")?;
    let result = read_browser_media(engine, id, &info, expected_kind, temp_path, limit).await;
    let _ = engine.call_flow_async("closeMediaRead", json!([id])).await;
    result
}

/// Writes each browser chunk before it requests the next chunk.
async fn read_browser_media(
    engine: &ChromeEngine,
    id: &str,
    info: &Value,
    expected_kind: &str,
    temp_path: &Path,
    limit: u64,
) -> Result<(Option<String>, Option<String>, u64)> {
    let raw_ct = info
        .get("contentType")
        .and_then(Value::as_str)
        .map(str::to_string);
    validate_content_type_header(raw_ct.as_deref(), expected_kind)?;
    let disp = info
        .get("disposition")
        .and_then(Value::as_str)
        .map(str::to_string);
    let file = tokio::fs::File::create(temp_path).await?;
    let mut writer = BufWriter::new(file);
    let mut size_bytes = 0u64;
    loop {
        let chunk = engine
            .call_flow_async("readMediaChunk", json!([id]))
            .await?;
        let b64 = chunk
            .get("b64")
            .and_then(Value::as_str)
            .context("Browser fetch returned no media chunk")?;
        anyhow::ensure!(
            b64.len() <= BROWSER_CHUNK_BYTES.div_ceil(3) * 4,
            "Browser fetch exceeded the chunk size limit"
        );
        let bytes = BASE64
            .decode(b64)
            .context("Invalid browser media Base64 chunk")?;
        anyhow::ensure!(
            bytes.len() <= BROWSER_CHUNK_BYTES,
            "Browser media chunk is too large"
        );
        anyhow::ensure!(
            bytes.len() as u64 <= limit.saturating_sub(size_bytes),
            "{DOWNLOAD_LIMIT_TAG} Media exceeds the {limit} byte limit"
        );
        let eof = chunk
            .get("eof")
            .and_then(Value::as_bool)
            .context("Missing media EOF flag")?;
        anyhow::ensure!(
            !bytes.is_empty() || eof,
            "Browser fetch returned an empty nonterminal chunk"
        );
        size_bytes += bytes.len() as u64;
        anyhow::ensure!(
            chunk.get("size").and_then(Value::as_u64) == Some(size_bytes),
            "Browser media byte count does not match the received data"
        );
        writer.write_all(&bytes).await?;
        if eof {
            break;
        }
    }
    writer.flush().await?;
    anyhow::ensure!(size_bytes > 0, "Browser fetch returned empty body");
    let validated_ct = validate_downloaded_file(temp_path, raw_ct, expected_kind).await?;
    Ok((validated_ct, disp, size_bytes))
}

/// Returns `true` when `raw_url` carries signed GCS/Flow CDN hosts or V2/V4 query signatures.
fn is_signed_direct_url(raw_url: &str) -> bool {
    let Ok(parsed) = Url::parse(raw_url) else {
        return false;
    };
    let Some(host) = parsed.host_str().map(str::to_ascii_lowercase) else {
        return false;
    };
    host == "storage.googleapis.com"
        || host.ends_with(".storage.googleapis.com")
        || host == "flow-content.google"
        || host.ends_with(".flow-content.google")
        || host == "labs-flow.dev"
        || host.ends_with(".labs-flow.dev")
        || host == "video-downloads.googleusercontent.com"
        || host.ends_with(".video-downloads.googleusercontent.com")
        || parsed.query_pairs().any(|(k, _)| {
            matches!(
                k.to_ascii_lowercase().as_str(),
                "signature"
                    | "googleaccessid"
                    | "x-goog-signature"
                    | "x-goog-algorithm"
                    | "x-goog-credential"
                    | "x-goog-date"
                    | "x-goog-expires"
                    | "x-goog-signedheaders"
            )
        })
}

/// Appends `raw` to `out` when it uses an allowed scheme and is not already present.
fn push_unique_url(out: &mut Vec<String>, raw: &str) {
    let trimmed = raw.trim();
    let lower = trimmed.to_ascii_lowercase();
    if !(lower.starts_with("http://")
        || lower.starts_with("https://")
        || lower.starts_with("blob:")
        || lower.starts_with("data:"))
    {
        return;
    }
    if !out.iter().any(|existing| existing == trimmed) {
        out.push(trimmed.to_string());
    }
}

/// Removes trailing `=...` FIFE resize/format suffixes from the final path segment.
fn strip_fife_path_options(path: &str) -> String {
    match path.rsplit_once('/') {
        Some((dir, leaf)) => {
            let clean_leaf = match leaf.rfind('=') {
                Some(idx) => &leaf[..idx],
                None => leaf,
            };
            format!("{}/{}", dir, clean_leaf)
        }
        None => match path.rfind('=') {
            Some(idx) => path[..idx].to_string(),
            None => path.to_string(),
        },
    }
}

/// Expands unsigned image or video FIFE URLs into prioritized original/download variants.
fn push_fife_candidates(out: &mut Vec<String>, raw_url: &str, expected_kind: &str) {
    if expected_kind == "audio" || is_signed_direct_url(raw_url) {
        return;
    }
    let Ok(parsed) = Url::parse(raw_url) else {
        return;
    };
    let Some(host) = parsed.host_str().map(str::to_ascii_lowercase) else {
        return;
    };
    if !(host == "flow.google.com"
        || host.ends_with(".googleusercontent.com")
        || host.ends_with(".fife.usercontent.google.com"))
    {
        return;
    }
    let is_video = expected_kind == "video";
    let stripped_path = strip_fife_path_options(parsed.path());
    let use_proxy_first = host == "flow.google.com" || stripped_path.starts_with("/asb/");

    if !use_proxy_first {
        let mut orig_parsed = parsed.clone();
        let suffixes: &[&str] = if is_video {
            &["=mm,22,15", "=dv", "=d"]
        } else {
            &["=d", "=s0"]
        };
        for suffix in suffixes {
            orig_parsed.set_path(&format!("{}{}", stripped_path, suffix));
            push_unique_url(out, orig_parsed.as_str());
        }
    }

    let mut flow_parsed = parsed;
    if flow_parsed.set_host(Some("flow.google.com")).is_ok() {
        let suffixes: &[&str] = if is_video {
            &["=mm,22,15", "=mm,18,15", "=dv", "=d"]
        } else {
            &["=d", "=s0"]
        };
        for suffix in suffixes {
            flow_parsed.set_path(&format!("{}{}", stripped_path, suffix));
            push_unique_url(out, flow_parsed.as_str());
        }
    }
}

/// Gets the media URLs from Chrome within the optional browser request budget.
pub(crate) async fn eval_resolve_media_url(
    engine: &ChromeEngine,
    media_id: &str,
    timeout_ms: Option<u64>,
) -> Option<Value> {
    eval_resolve_media_url_opts(engine, media_id, timeout_ms, false).await
}

/// Calls `resolveVideoUrl` in Chrome with optional timeout and cache bypass flags.
async fn eval_resolve_media_url_opts(
    engine: &ChromeEngine,
    media_id: &str,
    timeout_ms: Option<u64>,
    bypass_cache: bool,
) -> Option<Value> {
    let val = engine
        .call_flow_async(
            "resolveVideoUrl",
            json!([media_id, timeout_ms, bypass_cache]),
        )
        .await
        .ok()?;
    (val.get("ok").and_then(|v| v.as_bool()) == Some(true)).then_some(val)
}

/// Expands `eval_resolve_media_url` output and puts signed direct URLs before unsigned URLs.
async fn query_resolved_media_urls(
    engine: &ChromeEngine,
    media_id: &str,
    fallback_kind: &str,
    bypass_cache: bool,
) -> ResolvedMediaUrls {
    let Some(val) = eval_resolve_media_url_opts(engine, media_id, None, bypass_cache).await else {
        return ResolvedMediaUrls {
            urls: Vec::new(),
            media_kind: None,
        };
    };
    let media_kind = val
        .get("media_kind")
        .and_then(|v| v.as_str())
        .map(str::to_string);
    let effective_kind = if media_kind.as_deref() == Some("audio") {
        "audio"
    } else {
        fallback_kind
    };

    let mut signed = Vec::new();
    let mut unsigned = Vec::new();
    let mut record_cand = |raw: &str| {
        if is_signed_direct_url(raw) {
            push_unique_url(&mut signed, raw);
        } else {
            push_unique_url(&mut unsigned, raw);
            push_fife_candidates(&mut unsigned, raw, effective_kind);
        }
    };

    if let Some(dl_url) = val.get("download_url").and_then(|v| v.as_str()) {
        record_cand(dl_url);
    }
    if let Some(url) = val.get("url").and_then(|v| v.as_str()) {
        record_cand(url);
    }
    if let Some(cands) = val.get("candidates").and_then(|v| v.as_array()) {
        for cand in cands.iter().filter_map(|v| v.as_str()) {
            record_cand(cand);
        }
    }

    let mut urls = signed;
    for cand in unsigned {
        push_unique_url(&mut urls, &cand);
    }
    ResolvedMediaUrls { urls, media_kind }
}

/// Selects the [`DownloadSource`] for `target` from its pre-populated URL and media ID.
fn select_download_source(target: &FlowAsset, label: &str) -> Result<DownloadSource> {
    let raw_url = target
        .url
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    let media_id = target
        .primary_media_id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .or_else(|| {
            (raw_url.is_none() && !matches!(target.kind.as_str(), "character" | "scene"))
                .then(|| target.id.trim().to_string())
                .filter(|s| !s.is_empty())
        });

    match (raw_url, media_id) {
        (Some(url), fallback_media_id) if is_signed_direct_url(&url) => {
            Ok(DownloadSource::DirectSigned {
                url,
                fallback_media_id,
            })
        }
        (fallback_url, Some(media_id)) => Ok(DownloadSource::ResolveMediaId {
            media_id,
            fallback_url,
        }),
        (Some(url), None) => Ok(DownloadSource::UnsignedUrl(url)),
        (None, None) => anyhow::bail!("Asset '{}' has no media URL or media ID", label),
    }
}

/// Downloads signed URLs over HTTP first and streams other URLs through the browser or live CDP cookies.
async fn try_download_candidates(
    engine: &ChromeEngine,
    candidates: &[String],
    expected_kind: &str,
    temp_path: &Path,
) -> Result<((Option<String>, Option<String>, u64), String)> {
    let mut attempts = Vec::new();
    for cand_url in candidates {
        let lower = cand_url.to_ascii_lowercase();
        let is_http = lower.starts_with("http://") || lower.starts_with("https://");
        if is_http && is_signed_direct_url(cand_url) {
            let _ = tokio::fs::remove_file(temp_path).await;
            match stream_http_to_temp(engine, cand_url, expected_kind, temp_path).await {
                Ok(res) => return Ok((res, cand_url.clone())),
                Err(http_err) => {
                    let _ = tokio::fs::remove_file(temp_path).await;
                    if is_rejected_media(&http_err) {
                        attempts.push(format!("{} (HTTP: {})", cand_url, http_err));
                        continue;
                    }
                    match fetch_via_browser_to_temp(engine, cand_url, expected_kind, temp_path)
                        .await
                    {
                        Ok(res) => return Ok((res, cand_url.clone())),
                        Err(browser_err) => {
                            let _ = tokio::fs::remove_file(temp_path).await;
                            attempts.push(format!(
                                "{} (HTTP: {}; browser: {})",
                                cand_url, http_err, browser_err
                            ));
                        }
                    }
                }
            }
        } else if is_http {
            let _ = tokio::fs::remove_file(temp_path).await;
            match fetch_via_browser_to_temp(engine, cand_url, expected_kind, temp_path).await {
                Ok(res) => return Ok((res, cand_url.clone())),
                Err(browser_err) => {
                    let _ = tokio::fs::remove_file(temp_path).await;
                    if is_rejected_media(&browser_err) {
                        attempts.push(format!("{} (browser: {})", cand_url, browser_err));
                        continue;
                    }
                    match stream_http_to_temp(engine, cand_url, expected_kind, temp_path).await {
                        Ok(res) => return Ok((res, cand_url.clone())),
                        Err(http_err) => {
                            let _ = tokio::fs::remove_file(temp_path).await;
                            attempts.push(format!(
                                "{} (browser: {}; HTTP: {})",
                                cand_url, browser_err, http_err
                            ));
                        }
                    }
                }
            }
        } else {
            let _ = tokio::fs::remove_file(temp_path).await;
            match fetch_via_browser_to_temp(engine, cand_url, expected_kind, temp_path).await {
                Ok(res) => return Ok((res, cand_url.clone())),
                Err(browser_err) => {
                    let _ = tokio::fs::remove_file(temp_path).await;
                    attempts.push(format!("{} (browser: {})", cand_url, browser_err));
                }
            }
        }
    }
    anyhow::bail!("{}", attempts.join(" | "))
}

/// Returns true when a second transport cannot fix a size or media type rejection.
fn is_rejected_media(error: &anyhow::Error) -> bool {
    let message = error.to_string();
    message.contains(MEDIA_KIND_MISMATCH_TAG) || message.contains(DOWNLOAD_LIMIT_TAG)
}

/// Downloads a resolved [`FlowAsset`] into `<home>/downloads` and indexes it in SQLite.
pub(crate) async fn download_resolved_asset(
    engine: &ChromeEngine,
    db: &FlowDb,
    target: &FlowAsset,
    project_id: Option<String>,
    project_title: Option<String>,
) -> Result<DownloadRecord> {
    save_resolved_asset(engine, db, target, (project_id, project_title), None).await
}

/// Returns the folder and file name for `save_as`, inside `stage_dir`.
///
/// `save_as` is relative to `stage_dir`. An absolute path, a drive prefix, and `..` are
/// refused, so that all downloads stay in `<home>/downloads`. A name without an extension
/// gets the extension of `natural`.
fn save_as_target(stage_dir: &Path, raw: &str, natural: &str) -> Result<(PathBuf, String)> {
    let path = Path::new(raw.trim());
    anyhow::ensure!(
        path.components()
            .all(|c| matches!(c, Component::Normal(_) | Component::CurDir))
            && matches!(path.components().next_back(), Some(Component::Normal(_))),
        "save_as must be a relative file path in the downloads folder, without '..'"
    );
    let full = stage_dir.join(path);
    let name = full
        .file_name()
        .and_then(|n| n.to_str())
        .filter(|n| !n.trim().is_empty())
        .context("save_as must end with a file name")?;
    let name = match (
        Path::new(name).extension(),
        Path::new(natural).extension().and_then(|e| e.to_str()),
    ) {
        (None, Some(ext)) => format!("{name}.{ext}"),
        _ => name.to_string(),
    };
    let dir = full
        .parent()
        .map_or_else(|| stage_dir.to_path_buf(), Path::to_path_buf);
    Ok((dir, name))
}

/// Moves the finished download to `dest`, and copies it when `dest` is on another volume.
async fn move_download(temp_path: &Path, dest: &Path) -> Result<()> {
    if tokio::fs::rename(temp_path, dest).await.is_ok() {
        return Ok(());
    }
    let copied = tokio::fs::copy(temp_path, dest).await;
    let _ = tokio::fs::remove_file(temp_path).await;
    copied
        .map(|_| ())
        .with_context(|| format!("Failed to save download to {}", dest.display()))
}

/// Downloads `target` to the downloads folder, or to `save_as`, and records it in SQLite.
async fn save_resolved_asset(
    engine: &ChromeEngine,
    db: &FlowDb,
    target: &FlowAsset,
    (project_id, project_title): (Option<String>, Option<String>),
    save_as: Option<&str>,
) -> Result<DownloadRecord> {
    download_byte_limit()?;
    let label = if target.name.is_empty() {
        &target.id
    } else {
        &target.name
    };
    let source = select_download_source(target, label)?;

    let raw_dir = downloads_dir();
    create_private_dir_all(&raw_dir)?;
    let stage_dir = std::fs::canonicalize(&raw_dir).unwrap_or(raw_dir);
    let temp_path = tempfile::Builder::new()
        .prefix(".flow-mcp-")
        .suffix(".part")
        .tempfile_in(&stage_dir)?
        .into_temp_path();

    let mut effective_kind = target.kind.clone();
    let download_res = match source {
        DownloadSource::DirectSigned {
            url,
            fallback_media_id,
        } => {
            let direct = std::slice::from_ref(&url);
            match try_download_candidates(engine, direct, &effective_kind, &temp_path).await {
                Ok(res) => Ok(res),
                Err(first_err) => {
                    if let Some(media_id) = fallback_media_id {
                        let resolved =
                            query_resolved_media_urls(engine, &media_id, &effective_kind, true)
                                .await;
                        if effective_kind == "image"
                            && resolved.media_kind.as_deref() == Some("audio")
                        {
                            effective_kind = "audio".to_string();
                        }
                        let mut extra = Vec::new();
                        for cand in resolved.urls {
                            if cand != url {
                                push_unique_url(&mut extra, &cand);
                            }
                        }
                        if extra.is_empty() {
                            Err(first_err)
                        } else {
                            try_download_candidates(engine, &extra, &effective_kind, &temp_path)
                                .await
                                .map_err(|extra_err| {
                                    anyhow::anyhow!("{} | {}", first_err, extra_err)
                                })
                        }
                    } else {
                        Err(first_err)
                    }
                }
            }
        }
        DownloadSource::ResolveMediaId {
            media_id,
            fallback_url,
        } => {
            let resolved =
                query_resolved_media_urls(engine, &media_id, &effective_kind, false).await;
            if effective_kind == "image" && resolved.media_kind.as_deref() == Some("audio") {
                effective_kind = "audio".to_string();
            }
            let mut candidates = resolved.urls;
            if let Some(raw_fallback) = fallback_url {
                push_fife_candidates(&mut candidates, &raw_fallback, &effective_kind);
                push_unique_url(&mut candidates, &raw_fallback);
            }
            if candidates.is_empty() {
                Err(anyhow::anyhow!(
                    "media lookup returned no URLs for media ID '{}'",
                    media_id
                ))
            } else {
                try_download_candidates(engine, &candidates, &effective_kind, &temp_path).await
            }
        }
        DownloadSource::UnsignedUrl(raw_url) => {
            let mut candidates = Vec::new();
            push_fife_candidates(&mut candidates, &raw_url, &effective_kind);
            push_unique_url(&mut candidates, &raw_url);
            try_download_candidates(engine, &candidates, &effective_kind, &temp_path).await
        }
    };

    let ((content_type, disposition, size_bytes), media_url) = match download_res {
        Ok(res) => res,
        Err(e) => {
            let _ = tokio::fs::remove_file(&temp_path).await;
            anyhow::bail!("Failed to download '{}': {}", label, e);
        }
    };

    let natural = natural_asset_filename(
        target,
        &effective_kind,
        &media_url,
        content_type.as_deref(),
        disposition.as_deref(),
    );
    let (dest_dir, filename) = match save_as.map(str::trim).filter(|s| !s.is_empty()) {
        Some(raw) => match save_as_target(&stage_dir, raw, &natural) {
            Ok(found) => found,
            Err(e) => {
                let _ = tokio::fs::remove_file(&temp_path).await;
                return Err(e);
            }
        },
        None => (stage_dir.clone(), natural.clone()),
    };
    if let Err(e) = create_private_dir_all(&dest_dir) {
        let _ = tokio::fs::remove_file(&temp_path).await;
        return Err(e).with_context(|| format!("Cannot make folder {}", dest_dir.display()));
    }
    let dest = disambiguate_dest(db, &dest_dir, &filename, &target.id).await;
    move_download(&temp_path, &dest).await?;

    let file_path = resolve_stored_path(&dest);
    let file_name = dest
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or(&filename)
        .to_string();

    db.record_download(NewDownloadRecord {
        asset_id: target.id.clone(),
        project_id,
        project_title,
        name: target.name.clone(),
        kind: effective_kind,
        prompt: target.prompt.clone(),
        source_url: Some(media_url),
        file_path,
        file_name,
        mime_type: content_type,
        size_bytes,
        asset_created_at: target.created_at.clone(),
    })
    .await
}

/// Returns a download target for a media ID that the project store does not show.
///
/// The media can come from the Flow Agent page or from another project. The lookup also
/// tells a media item that is still rendering from one that Flow did not make.
async fn media_target(
    engine: &ChromeEngine,
    media_id: &str,
) -> Result<(FlowAsset, Option<String>, Option<String>)> {
    anyhow::ensure!(
        (16..=128).contains(&media_id.len())
            && media_id
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_'),
        "No asset matches '{media_id}' in the active project"
    );
    let result = engine
        .call_flow_async("lookupMedia", json!([[{ "media_id": media_id }]]))
        .await?;
    let state = &result["media"][0];
    match state["status"].as_str() {
        Some("done") => {}
        Some("pending") => anyhow::bail!(
            "Media '{media_id}' is still rendering. Wait (for example, flow_agent action \"wait\"), then download again"
        ),
        Some("not_found") => anyhow::bail!(
            "No asset or media matches '{media_id}'. Flow has no media with this ID. If the ID comes from a Flow Agent turn, Flow usually did not make the media because it refused the prompt, and it charged no credits"
        ),
        _ => anyhow::bail!(
            "No asset matches '{media_id}', and the media lookup failed: {}",
            state["error"].as_str().unwrap_or("unknown")
        ),
    }
    let asset: FlowAsset = serde_json::from_value(json!({
        "id": state["asset_id"].as_str().unwrap_or(media_id),
        "name": "",
        "kind": state["media_kind"].as_str().unwrap_or("image"),
        "primary_media_id": media_id,
    }))?;
    let project_id = state["project_id"].as_str().map(str::to_string);
    Ok((asset, project_id, None))
}

/// Resolves the matched Flow asset, downloads it, and records it in SQLite.
///
/// When no asset matches, the project opens again (if no job is active) to read assets
/// that the Flow Agent made, and then the match is tried as a media ID. When the main page
/// shows no project (the Flow Agent works in its own page), the match must be a media ID.
pub(crate) async fn download_asset(
    engine: &ChromeEngine,
    db: &FlowDb,
    queue: &JobQueue,
    req: &DownloadParams,
) -> Result<DownloadRecord> {
    let match_str = req.r#match.trim();
    let save_as = req.save_as.as_deref();
    let url = engine.current_url().await.unwrap_or_default();
    if project_id_from_url(&url).is_none() {
        ensure_signed_in_flow_page(engine).await?;
        let (target, project_id, project_title) = media_target(engine, match_str)
            .await
            .context("No Flow project is open. Open it with flow_projects, or use a media ID")?;
        return save_resolved_asset(engine, db, &target, (project_id, project_title), save_as)
            .await;
    }
    let found = match resolve_asset(engine, match_str, false, "flow_download").await {
        Ok(found) => found,
        Err(miss) if miss.to_string().starts_with("No asset matches") => {
            let mut again = None;
            if let Ok(_execution) = queue.try_lock_execution()
                && reload_open_project(engine).await.is_ok()
            {
                again = resolve_asset(engine, match_str, false, "flow_download")
                    .await
                    .ok();
            }
            match again {
                Some(found) => found,
                None => media_target(engine, match_str).await?,
            }
        }
        Err(other) => return Err(other),
    };
    let (target, project_id, project_title) = found;
    save_resolved_asset(engine, db, &target, (project_id, project_title), save_as).await
}
