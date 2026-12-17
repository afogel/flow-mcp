// Copyright 2026 ByteLand Technology Limited
// SPDX-License-Identifier: MIT

//! Application service routing Google Flow tools, job queuing, and SQLite persistence.

use anyhow::{Context, Result};
use base64::{Engine as _, engine::general_purpose::STANDARD as BASE64};
use rmcp::model::{Resource, ResourceContents};
use serde_json::{Value, json};
use std::sync::Arc;

use crate::agent::{AgentChat, AgentParams};
use crate::assets::{self, AssetAction, AssetsParams, DownloadParams, RenameEntry};
use crate::auth::{self, LoginParams};
use crate::characters::{self, CharacterEditParams, CharacterParams, VoicesParams};
use crate::collections::{self, CollectionsAction, CollectionsParams};
use crate::config;
use crate::db::{
    DOWNLOAD_ASSET_RESOURCE_PREFIX, DOWNLOAD_RESOURCE_PREFIX, DownloadRecord, DownloadsParams,
    FlowDb, effective_mime_type,
};
use crate::download;
use crate::engine::{ChromeEngine, ENGINE_NAME};
use crate::errors::OutcomeUnknown;
use crate::generation::{self, EditParams, GenerateParams};
use crate::media_files;
use crate::project::{self, ProjectsAction, ProjectsParams};
use crate::queue::{JobKind, JobQueue, JobRunner, JobView, SceneParams, WaitParams};
use crate::scenes::{
    self, ScenesAction, ScenesParams, VideoAction, VideoParams, write_could_have_happened,
};
use crate::style_packs;
use crate::tile_menu::PageHold;
use crate::upload::{local_upload_paths, upload_project_files};
use crate::voices::{self, VoicePreviewParams};
use crate::write_gate::ensure_verified_build;

/// Maximum downloaded file size served directly through MCP `resources/read` (`64 MiB`).
const MAX_RESOURCE_READ_BYTES: u64 = 64 * 1024 * 1024;

/// Keeps the browser available when a provider operation ends without proof.
struct PendingOperation {
    /// Browser whose page can still contain pending provider work.
    engine: Arc<ChromeEngine>,
    /// True until the operation returns its normal completion result.
    pending: bool,
    /// Mutation sequence before this operation dispatches provider work.
    initial_mutation: u64,
    /// Block request count before this operation starts.
    initial_block_epoch: u64,
}

impl PendingOperation {
    /// Starts a conservative guard before a provider operation.
    fn new(engine: &Arc<ChromeEngine>) -> Self {
        Self {
            engine: Arc::clone(engine),
            pending: true,
            initial_mutation: engine.mutation_sequence(),
            initial_block_epoch: engine.block_epoch(),
        }
    }

    /// Records the result of the operation before the browser lease is released.
    ///
    /// A result with a confirmed answer from the page ends the guard. A confirmed failure
    /// ends it too, because the provider answered. Only an error that can hide a sent
    /// request keeps the guard until the operation drops. A confirmed change also clears an
    /// older unresolved block, because the page answered a later change in order.
    fn settle<T>(&mut self, result: &Result<T>) {
        match result {
            Ok(_) => {
                self.pending = false;
                // A block that this operation raised itself stays until a later change.
                if self.engine.mutation_sequence() != self.initial_mutation
                    && self.engine.block_epoch() == self.initial_block_epoch
                {
                    self.engine.clear_idle_block();
                }
            }
            Err(error) if !outcome_unknown(error) => self.pending = false,
            Err(_) => {}
        }
    }
}

/// Returns true when the error can hide a request that already left for the page.
fn outcome_unknown(error: &anyhow::Error) -> bool {
    write_could_have_happened(error)
        || error.downcast_ref::<OutcomeUnknown>().is_some()
        || format!("{error:#}").contains("outcome_unknown")
}

impl Drop for PendingOperation {
    /// Blocks parking when a mutation has an unknown result.
    fn drop(&mut self) {
        if self.pending && self.engine.mutation_sequence() != self.initial_mutation {
            self.engine.block_idle(
                "Provider operation ended without a confirmed result; reconcile before parking",
            );
        }
    }
}

/// Returns true when a batch result reports no failed item.
fn no_failed_items(value: &Value) -> bool {
    value.get("failed").and_then(Value::as_u64).unwrap_or(0) == 0
}

/// Failure reasons when reading a downloaded file as an MCP resource.
pub(crate) enum ResourceReadError {
    /// The URI does not match a valid `flow://downloads/...` format.
    InvalidUri(String),
    /// No matching database row or managed disk file exists.
    NotFound(String),
    /// The file exceeds the 64 MiB `resources/read` limit and must be fetched with `read_chunk`.
    TooLarge(String),
    /// Unexpected storage or I/O error.
    Internal(String),
}

/// Converts a [`DownloadRecord`] into an MCP [`Resource`] descriptor.
pub(crate) fn record_to_mcp_resource(rec: &DownloadRecord) -> Resource {
    let mime = effective_mime_type(rec.mime_type.as_deref(), &rec.file_path);
    let mut resource = Resource::new(rec.resource_uri.clone(), rec.file_name.clone())
        .with_mime_type(mime)
        .with_size(rec.size_bytes)
        .with_description(format!("Google Flow {} ({})", rec.kind, rec.asset_id));
    if !rec.name.is_empty() {
        resource = resource.with_title(rec.name.clone());
    }
    resource
}

/// Application service that coordinates Flow tools, background jobs, and SQLite storage.
pub(crate) struct FlowService {
    /// Managed Chrome CDP browser engine.
    engine: Arc<ChromeEngine>,
    /// Browser session for Flow Agent conversations.
    agent: Arc<AgentChat>,
    /// Single-worker serial automation queue.
    queue: Arc<JobQueue>,
    /// SQLite handle for downloads and character metadata.
    db: FlowDb,
}

impl FlowService {
    /// Creates a [`FlowService`] connected to [`ChromeEngine`], [`FlowDb`], and a serial [`JobQueue`].
    pub(crate) fn new(engine: Arc<ChromeEngine>) -> Arc<Self> {
        let db = FlowDb::new();
        let engine_for_runner = Arc::clone(&engine);
        let db_for_runner = db.clone();
        let runner: JobRunner = Arc::new(move |scene, on_progress| {
            let engine = Arc::clone(&engine_for_runner);
            let db = db_for_runner.clone();
            Box::pin(async move {
                let _activity = engine.activity().await;
                let mut pending = PendingOperation::new(&engine);
                // A menu operation must not click the page or change its route while this job runs.
                let _page = PageHold::new();
                // Each job changes data, so it runs only on a verified front-end build.
                ensure_verified_build(&engine).await?;
                let result = match scene.kind {
                    JobKind::Generation => {
                        generation::run_generation(&engine, &db, &scene, on_progress).await
                    }
                    JobKind::Edit => {
                        let source = scene
                            .edit_from
                            .as_deref()
                            .context("The edit job has no source asset")?;
                        generation::run_edit(&engine, &db, source, &scene.prompt, on_progress).await
                    }
                    JobKind::VideoExtend => {
                        let source = scene
                            .video_extend_from
                            .as_deref()
                            .context("The video extend job has no source video")?;
                        let target = scene.scene_id.as_deref();
                        scenes::run_video_extend(
                            &engine,
                            &db,
                            source,
                            &scene.prompt,
                            target,
                            on_progress,
                        )
                        .await
                    }
                    JobKind::CharacterCreate | JobKind::CharacterEdit => {
                        let is_edit = scene.kind == JobKind::CharacterEdit;
                        characters::create_or_update_character_job(
                            &engine,
                            &db,
                            &scene,
                            is_edit,
                            on_progress,
                        )
                        .await
                    }
                };
                pending.settle(&result);
                result
            })
        });

        let queue = JobQueue::new(runner);
        let service = Arc::new(Self {
            engine,
            queue,
            db,
            agent: Arc::new(AgentChat::new()),
        });
        service
            .engine
            .start_idle_monitor(Arc::clone(&service.queue), Arc::clone(&service.agent));
        service
    }

    /// Returns Flow browser state, jobs, engine capabilities, saved looks, download count, and paths.
    pub(crate) async fn status(&self, probe: bool, local: bool) -> Result<Value> {
        let _activity = if local {
            None
        } else {
            Some(self.engine.activity().await)
        };
        let (flow_st, (jobs, jobs_omitted), looks_res, downloads_res) = tokio::join!(
            async {
                if local {
                    json!({"observed": false, "authentication": "not_checked", "source": "local_runtime"})
                } else {
                    json!(project::get_flow_state(&self.engine, probe).await)
                }
            },
            async {
                if local {
                    (Value::Null, 0)
                } else {
                    let (jobs, omitted) = self.queue.summaries().await;
                    (json!(jobs), omitted)
                }
            },
            async {
                if local {
                    Ok(Value::Null)
                } else {
                    self.db
                        .load_character_looks()
                        .await
                        .map(|looks| json!(looks))
                }
            },
            self.db.count_downloads(),
        );
        let looks = looks_res?;
        let downloads_indexed = downloads_res?;
        Ok(json!({
            "flow": flow_st,
            "jobs": jobs,
            "jobs_omitted": jobs_omitted,
            "engine": ENGINE_NAME,
            "local": local,
            "details_omitted": local,
            "runtime": self.engine.runtime_status().await,
            "capabilities": {
                "chrome_cdp": true,
            },
            "characters_saved": looks,
            "downloads_indexed": downloads_indexed,
            "db_path": config::db_path().to_string_lossy(),
            "downloads_dir": config::downloads_dir().to_string_lossy(),
            "cookies_path": config::cookies_path().to_string_lossy(),
            "persistent_profile": true,
            "profile_dir": config::chrome_profile_dir().to_string_lossy(),
            "cdp_endpoint": self.engine.cdp_endpoint().await,
            "frontend_pin": self.engine.frontend_pin_status(),
            "frontend_snapshots_dir": config::frontend_snapshots_dir().to_string_lossy(),
            "chrome_binary": crate::chrome::find_chrome().map(|p| p.to_string_lossy().into_owned()),
        }))
    }

    /// Returns all currently tracked queue jobs.
    pub(crate) async fn list_jobs(&self) -> Vec<JobView> {
        self.queue.list().await
    }

    /// Saves any supplied character look in SQLite, appends it to `prompt`, and queues the job.
    pub(crate) async fn generate(&self, req: GenerateParams) -> Result<JobView> {
        let mode = generation::generation_mode(req.mode.as_deref())?;
        if let Some(pack) = &req.style_pack {
            anyhow::ensure!(!pack.trim().is_empty(), "style_pack must contain text");
            anyhow::ensure!(
                mode == "image",
                "style_pack works only with mode \"image\": Flow does not accept style packs for video. Make a styled image, then animate it with mode \"video\" and the image as a start frame"
            );
        }
        let mut scene = SceneParams {
            prompt: req.prompt,
            mode: req.mode,
            model: req.model,
            aspect: req.aspect,
            count: req.count,
            frames: req.frames,
            name: req.name,
            download: req.download,
            character_role: req.character_role,
            character_look: req.character_look,
            asset_ids: req.asset_ids,
            characters: req.characters,
            style_pack: req.style_pack,
            video_type: req.video_type,
            duration: req.duration,
            resolution: req.resolution,
            ..Default::default()
        };
        characters::apply_character_look(&self.db, &mut scene).await?;
        Ok(self.queue.enqueue(scene).await)
    }

    /// Manages Flow Agent sessions and turns.
    pub(crate) async fn agent(&self, req: AgentParams) -> Result<Value> {
        let (agent, engine, queue) = (
            Arc::clone(&self.agent),
            Arc::clone(&self.engine),
            Arc::clone(&self.queue),
        );
        tokio::spawn(async move {
            let _activity = engine.activity().await;
            agent.run(&engine, &queue, req).await
        })
        .await?
    }

    /// Queues an asset edit job that matches `req.match`.
    pub(crate) async fn edit(&self, req: EditParams) -> Result<JobView> {
        let scene = SceneParams {
            kind: JobKind::Edit,
            prompt: req.prompt,
            edit_from: Some(req.r#match),
            ..Default::default()
        };
        Ok(self.queue.enqueue(scene).await)
    }

    /// Lists, creates, adds clips to, renames, or trashes Google Flow scenes.
    pub(crate) async fn scenes(&self, req: ScenesParams) -> Result<Value> {
        let _activity = self.engine.activity().await;
        let mut pending = PendingOperation::new(&self.engine);
        if req.action != ScenesAction::List {
            ensure_verified_build(&self.engine).await?;
        }
        let result = scenes::handle_scenes(&self.engine, &self.db, req).await;
        if result.as_ref().map_or(true, no_failed_items) {
            pending.settle(&result);
        }
        result
    }

    /// Queues a character entity creation job.
    pub(crate) async fn character(&self, req: CharacterParams) -> Result<JobView> {
        let scene = SceneParams {
            prompt: req.prompt.unwrap_or_default(),
            character: Some(req.name),
            description: req.description,
            bio: req.bio,
            voice: req.voice,
            voice_sample: req.voice_sample,
            voice_performance: req.voice_performance,
            voice_name: req.voice_name,
            asset_ids: req.asset_ids,
            refs: req.refs,
            kind: JobKind::CharacterCreate,
            ..Default::default()
        };
        Ok(self.queue.enqueue(scene).await)
    }

    /// Queues a character entity edit job.
    pub(crate) async fn character_edit(&self, req: CharacterEditParams) -> Result<JobView> {
        let scene = SceneParams {
            prompt: req.prompt.unwrap_or_default(),
            character: Some(req.name),
            new_name: req.new_name,
            bio: req.bio,
            voice: req.voice,
            voice_sample: req.voice_sample,
            voice_performance: req.voice_performance,
            voice_name: req.voice_name,
            replace_portrait: req.replace_portrait,
            asset_ids: req.asset_ids,
            refs: req.refs,
            kind: JobKind::CharacterEdit,
            ..Default::default()
        };
        Ok(self.queue.enqueue(scene).await)
    }

    /// Lists saved character entities in the active Google Flow project.
    pub(crate) async fn characters(&self) -> Result<Value> {
        let _activity = self.engine.activity().await;
        characters::list_characters(&self.engine, &self.db).await
    }

    /// Lists available Google Flow character voices.
    pub(crate) async fn voices(&self, req: VoicesParams) -> Result<Value> {
        let _activity = self.engine.activity().await;
        let mut pending = PendingOperation::new(&self.engine);
        let result =
            characters::list_voices(&self.engine, &self.db, req.character.as_deref()).await;
        pending.settle(&result);
        result
    }

    /// Plays a character voice preview and downloads the audio.
    pub(crate) async fn voice_preview(&self, req: VoicePreviewParams) -> Result<Value> {
        let _activity = self.engine.activity().await;
        voices::preview_voice(&self.engine, &req).await
    }

    /// Trims a video immediately or queues a video extension job.
    pub(crate) async fn video(&self, req: VideoParams) -> Result<Value> {
        match req.action {
            VideoAction::Trim => {
                let _activity = self.engine.activity().await;
                let mut pending = PendingOperation::new(&self.engine);
                ensure_verified_build(&self.engine).await?;
                let result = scenes::trim_video(
                    &self.engine,
                    &req.r#match,
                    req.start_seconds,
                    req.end_seconds,
                )
                .await;
                pending.settle(&result);
                result
            }
            VideoAction::Extend => {
                let prompt = req
                    .prompt
                    .filter(|s| !s.trim().is_empty())
                    .ok_or_else(|| anyhow::anyhow!("flow_video extend requires 'prompt'"))?;
                let scene = SceneParams {
                    kind: JobKind::VideoExtend,
                    prompt,
                    video_extend_from: Some(req.r#match),
                    scene_id: req.scene_id,
                    ..Default::default()
                };
                let job = self.queue.enqueue(scene).await;
                Ok(serde_json::to_value(job)?)
            }
        }
    }

    /// Waits for `req.ids` or all jobs up to `req.timeout` seconds (default `600`).
    pub(crate) async fn wait(&self, req: WaitParams) -> Result<Value> {
        let ids = req
            .ids
            .filter(|v| !v.is_empty())
            .or_else(|| req.id.map(|s| vec![s]));
        let timeout_s = req.timeout.unwrap_or(600);
        let jobs = self
            .queue
            .wait_for(ids.as_deref(), timeout_s.saturating_mul(1000))
            .await?;
        Ok(json!({ "jobs": jobs }))
    }

    /// Cancels a queued or running job by `id`.
    pub(crate) async fn cancel(&self, id: &str) -> Result<Value> {
        let res = self.queue.cancel(id).await?;
        Ok(json!({ "job": res }))
    }

    /// Retries a failed or cancelled job by `id`.
    pub(crate) async fn retry(&self, id: &str) -> Result<Value> {
        let res = self.queue.retry(id).await?;
        Ok(json!({ "job": res }))
    }

    /// Opens the Flow home page, clicks "New project", and saves `title` when given.
    ///
    /// Fails while a media job or an Agent turn is active, because the operation moves the
    /// page away from the project of that job.
    pub(crate) async fn new_project(&self, title: Option<&str>) -> Result<Value> {
        let _activity = self.engine.activity().await;
        let _execution = self.queue.try_lock_execution()?;
        let mut pending = PendingOperation::new(&self.engine);
        ensure_verified_build(&self.engine).await?;
        let result = project::create_project(&self.engine, title).await;
        pending.settle(&result);
        result
    }

    /// Lists, creates, opens, renames, or deletes Google Flow projects.
    ///
    /// Fails while a media job or an Agent turn is active, because each action moves the
    /// page away from the project of that job.
    pub(crate) async fn projects(&self, req: ProjectsParams) -> Result<Value> {
        let _activity = self.engine.activity().await;
        let _execution = self.queue.try_lock_execution()?;
        let mut pending = PendingOperation::new(&self.engine);
        let is_delete = req.action == ProjectsAction::Delete;
        let req_id = req.id.clone();
        if req.action.writes() {
            ensure_verified_build(&self.engine).await?;
        }
        let res = project::handle_projects(&self.engine, req).await;
        pending.settle(&res);
        let res = res?;
        if is_delete
            && let Some(pid) = res
                .get("deleted_id")
                .and_then(|v| v.as_str())
                .or(req_id.as_deref())
        {
            let _ = self.db.delete_characters_by_project(pid).await;
        }
        Ok(res)
    }

    /// Runs `flow_login` actions for Google Sign-In, cookie synchronization, status, and logout.
    pub(crate) async fn login(&self, req: LoginParams) -> Result<Value> {
        let _activity = self.engine.activity().await;
        auth::handle_login(&self.engine, req).await
    }

    /// Lists assets or uploads local media to the active Google Flow project.
    pub(crate) async fn assets(&self, req: AssetsParams) -> Result<Value> {
        if req.action == AssetAction::Upload {
            anyhow::ensure!(
                req.query.is_none()
                    && req.kind.is_none()
                    && req.collection.is_none()
                    && req.limit.is_none()
                    && req.refresh.is_none()
                    && req.resolve_urls.is_none(),
                "List filters apply only to flow_assets list"
            );
            let files = req.files.as_deref().unwrap_or_default();
            anyhow::ensure!(!files.is_empty(), "flow_assets upload requires files");
            let paths = local_upload_paths(files, "Media upload").await?;
            let queue = Arc::clone(&self.queue);
            let engine = Arc::clone(&self.engine);
            // Keep the execution and page guards if the client disconnects during upload.
            return tokio::spawn(async move {
                let _activity = engine.activity().await;
                let _execution = queue.try_lock_execution()?;
                let mut pending = PendingOperation::new(&engine);
                let _page = PageHold::new();
                ensure_verified_build(&engine).await?;
                let result = upload_project_files(&engine, &paths).await;
                pending.settle(&result);
                result
            })
            .await?;
        }
        anyhow::ensure!(req.files.is_none(), "Use files with flow_assets upload");
        let _activity = self.engine.activity().await;
        if req
            .kind
            .as_deref()
            .is_some_and(style_packs::is_style_pack_kind)
        {
            return style_packs::list_style_packs(&self.engine, &req).await;
        }
        if req.refresh == Some(true) {
            let _execution = self.queue.try_lock_execution()?;
            assets::reload_open_project(&self.engine).await?;
        }
        let list = assets::list_assets(&self.engine, &req).await?;
        Ok(json!({ "count": list.len(), "assets": list }))
    }

    /// Renames one or more assets or collections in the active Google Flow project.
    pub(crate) async fn rename(&self, items: Vec<RenameEntry>) -> Result<Value> {
        anyhow::ensure!(!items.is_empty(), "flow_rename requires at least one item");
        let _activity = self.engine.activity().await;
        let mut pending = PendingOperation::new(&self.engine);
        ensure_verified_build(&self.engine).await?;
        let res = assets::rename_assets(&self.engine, items).await;
        if res.as_ref().map_or(true, no_failed_items) {
            pending.settle(&res);
        }
        let res = res?;
        if let Some(renamed) = res.get("items").and_then(|v| v.as_array()) {
            for item in renamed {
                if let (Some(id), Some(name)) = (
                    item.get("id").and_then(|v| v.as_str()),
                    item.get("name").and_then(|v| v.as_str()),
                ) {
                    let _ = self.db.rename_character_if_exists(id, name).await;
                }
            }
        }
        Ok(res)
    }

    /// Lists, creates, renames, or populates collections in the active Flow project.
    pub(crate) async fn collections(&self, req: CollectionsParams) -> Result<Value> {
        let _activity = self.engine.activity().await;
        let mut pending = PendingOperation::new(&self.engine);
        if req.action != CollectionsAction::List {
            ensure_verified_build(&self.engine).await?;
        }
        let result = collections::handle_collections(&self.engine, req).await;
        pending.settle(&result);
        result
    }

    /// Moves the asset or collection matching `match_str` to trash in the active Google Flow project.
    pub(crate) async fn trash(&self, match_str: &str) -> Result<Value> {
        let _activity = self.engine.activity().await;
        let mut pending = PendingOperation::new(&self.engine);
        ensure_verified_build(&self.engine).await?;
        let result = assets::trash_asset(&self.engine, &self.db, match_str).await;
        pending.settle(&result);
        result
    }

    /// Downloads the asset matching `req.match` into `<home>/downloads` and records it in SQLite.
    pub(crate) async fn download(&self, req: DownloadParams) -> Result<DownloadRecord> {
        let _activity = self.engine.activity().await;
        download::download_asset(&self.engine, &self.db, &self.queue, &req).await
    }

    /// Resolves one download record by row `id` or latest `asset_id` for inspection or chunk reads.
    async fn resolve_download_for_get_or_chunk(
        &self,
        id: Option<i64>,
        asset_id: Option<&str>,
        existing_only: bool,
    ) -> Result<DownloadRecord> {
        if let Some(row_id) = id {
            return self
                .db
                .get_download_by_id(row_id)
                .await?
                .ok_or_else(|| anyhow::anyhow!("No download record with id {}", row_id));
        }
        let aid = asset_id
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| anyhow::anyhow!("Specify 'id' or 'asset_id'"))?;
        let rec = if existing_only {
            self.db.find_existing_file_for_asset(aid).await?
        } else {
            self.db.get_latest_download_for_asset(aid).await?
        };
        rec.ok_or_else(|| anyhow::anyhow!("No download record for asset '{}'", aid))
    }

    /// Queries, inspects, reads chunks from, prunes, deletes, or clears indexed downloads.
    pub(crate) async fn downloads(&self, req: DownloadsParams) -> Result<Value> {
        let action = req.action.as_deref().unwrap_or("list");
        match action {
            "list" => {
                let (total_indexed, total_indexed_bytes, downloads) =
                    self.db.list_downloads(req).await?;
                let matched_bytes: u64 = downloads.iter().map(|r| r.size_bytes).sum();
                Ok(json!({
                    "action": "list",
                    "count": downloads.len(),
                    "total_indexed": total_indexed,
                    "matched_bytes": matched_bytes,
                    "total_indexed_bytes": total_indexed_bytes,
                    "db_path": config::db_path().to_string_lossy(),
                    "downloads_dir": config::downloads_dir().to_string_lossy(),
                    "downloads": downloads,
                }))
            }
            "get" => {
                let rec = self
                    .resolve_download_for_get_or_chunk(req.id, req.asset_id.as_deref(), false)
                    .await?;
                Ok(json!({
                    "action": "get",
                    "record": rec,
                }))
            }
            "read_chunk" => {
                let rec = self
                    .resolve_download_for_get_or_chunk(req.id, req.asset_id.as_deref(), true)
                    .await?;
                media_files::read_download_chunk(&rec, req.offset.unwrap_or(0), req.length).await
            }
            "delete" | "remove" => {
                let records = self
                    .db
                    .select_downloads_by_selector(req.id, req.asset_id.as_deref())
                    .await?;
                if records.is_empty() {
                    anyhow::bail!("No download record matches the given selector");
                }
                let (ids, deleted_files, freed_bytes, items) =
                    media_files::remove_managed_download_files(&records).await?;
                let (deleted_records, remaining_records) =
                    self.db.delete_downloads_by_ids(&ids).await?;
                Ok(json!({
                    "action": "delete",
                    "deleted_records": deleted_records,
                    "deleted_files": deleted_files,
                    "freed_bytes": freed_bytes,
                    "remaining_records": remaining_records,
                    "items": items,
                }))
            }
            "prune" => {
                let (pruned_records, remaining_records) = self.db.prune_missing_downloads().await?;
                Ok(json!({
                    "action": "prune",
                    "pruned_records": pruned_records,
                    "remaining_records": remaining_records,
                }))
            }
            "clear" => {
                let records = self
                    .db
                    .select_downloads_for_clear(req.older_than_days)
                    .await?;
                if records.is_empty() {
                    let remaining_records = self.db.count_downloads().await?;
                    return Ok(json!({
                        "action": "clear",
                        "deleted_records": 0,
                        "deleted_files": 0,
                        "freed_bytes": 0,
                        "remaining_records": remaining_records,
                    }));
                }
                let (ids, deleted_files, freed_bytes, _) =
                    media_files::remove_managed_download_files(&records).await?;
                let (deleted_records, remaining_records) =
                    self.db.delete_downloads_by_ids(&ids).await?;
                Ok(json!({
                    "action": "clear",
                    "deleted_records": deleted_records,
                    "deleted_files": deleted_files,
                    "freed_bytes": freed_bytes,
                    "remaining_records": remaining_records,
                }))
            }
            other => anyhow::bail!("Unknown downloads action: {}", other),
        }
    }

    /// Lists all existing downloaded files as MCP [`Resource`] descriptors.
    pub(crate) async fn list_download_resources(&self) -> Result<Vec<Resource>> {
        let records = self.db.list_all_existing_downloads().await?;
        Ok(records.iter().map(record_to_mcp_resource).collect())
    }

    /// Reads one downloaded file addressed by `flow://downloads/{id}` or `flow://downloads/asset/{asset_id}`.
    pub(crate) async fn read_download_resource(
        &self,
        uri: &str,
    ) -> std::result::Result<ResourceContents, ResourceReadError> {
        let rec = if let Some(asset_id) = uri.strip_prefix(DOWNLOAD_ASSET_RESOURCE_PREFIX) {
            if asset_id.is_empty() || asset_id.contains('/') {
                return Err(ResourceReadError::InvalidUri(format!(
                    "Invalid asset resource URI: {}",
                    uri
                )));
            }
            self.db
                .find_existing_file_for_asset(asset_id)
                .await
                .map_err(|e| ResourceReadError::Internal(e.to_string()))?
                .ok_or_else(|| {
                    ResourceReadError::NotFound(format!(
                        "No downloaded file found for asset '{}'",
                        asset_id
                    ))
                })?
        } else if let Some(id_str) = uri.strip_prefix(DOWNLOAD_RESOURCE_PREFIX) {
            let id = id_str
                .parse::<i64>()
                .ok()
                .filter(|&n| n > 0)
                .ok_or_else(|| {
                    ResourceReadError::InvalidUri(format!("Invalid download resource URI: {}", uri))
                })?;
            self.db
                .get_download_by_id(id)
                .await
                .map_err(|e| ResourceReadError::Internal(e.to_string()))?
                .ok_or_else(|| {
                    ResourceReadError::NotFound(format!("No download record with id {}", id))
                })?
        } else {
            return Err(ResourceReadError::InvalidUri(format!(
                "Unsupported resource URI scheme: {}",
                uri
            )));
        };

        let path =
            media_files::verified_managed_download_path(&rec.file_path).ok_or_else(|| {
                ResourceReadError::NotFound(format!(
                    "Downloaded file is missing from managed downloads directory: {}",
                    rec.file_path
                ))
            })?;
        let meta = tokio::fs::metadata(&path)
            .await
            .map_err(|e| ResourceReadError::Internal(e.to_string()))?;
        if meta.len() > MAX_RESOURCE_READ_BYTES {
            return Err(ResourceReadError::TooLarge(format!(
                "Resource {} is {} bytes (exceeds {} byte limit for resources/read). Use flow_downloads with action=\"read_chunk\" and id={}.",
                uri,
                meta.len(),
                MAX_RESOURCE_READ_BYTES,
                rec.id
            )));
        }

        let bytes = tokio::fs::read(&path)
            .await
            .map_err(|e| ResourceReadError::Internal(e.to_string()))?;
        let mime = effective_mime_type(rec.mime_type.as_deref(), &rec.file_path);
        Ok(ResourceContents::blob(BASE64.encode(&bytes), uri.to_string()).with_mime_type(mime))
    }
}
