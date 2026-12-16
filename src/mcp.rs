// Copyright 2026 ByteLand Technology Limited
// SPDX-License-Identifier: MIT

//! Model Context Protocol (MCP) server adapter powered by `rmcp`.

use anyhow::Result;
use rmcp::{
    ErrorData, ServerHandler, ServiceExt,
    handler::server::{router::tool::ToolRouter, wrapper::Parameters},
    model::{
        CallToolResult, ContentBlock, Implementation, ListResourceTemplatesResult,
        ListResourcesResult, PaginatedRequestParams, ProtocolVersion, ReadResourceRequestParams,
        ReadResourceResponse, ReadResourceResult, ResourceTemplate, ServerCapabilities, ServerInfo,
    },
    service::{RequestContext, RoleServer},
    tool, tool_handler, tool_router,
};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::json;
use std::future::Future;
use std::sync::Arc;
use tokio::time::Duration;

use crate::agent::AgentParams;
use crate::assets::{AssetAction, AssetsParams, DownloadParams, RenameParams, TrashParams};
use crate::auth::LoginParams;
use crate::background::BackgroundTasks;
use crate::characters::{CharacterEditParams, CharacterParams, VoicesParams};
use crate::collections::CollectionsParams;
use crate::db::{DOWNLOAD_ASSET_RESOURCE_PREFIX, DOWNLOAD_RESOURCE_PREFIX, DownloadsParams};
use crate::generation::{EditParams, GenerateParams};
use crate::project::{NewProjectParams, ProjectsAction, ProjectsParams, StatusParams};
use crate::queue::{JobIdParams, WaitParams};
use crate::scenes::{ScenesAction, ScenesParams, VideoAction, VideoParams};
use crate::service::{self, FlowService, ResourceReadError};
use crate::voices::VoicePreviewParams;

/// Inline wait limit (`45_000` ms) before slow tools return a pending task handle.
const PATIENCE_MS: u64 = 45_000;

/// Maximum resource entries returned per `resources/list` page.
const RESOURCE_PAGE_SIZE: usize = 100;

/// Tools available to HTTP clients. A new tool must be reviewed before adding it here.
const HTTP_TOOLS: &[&str] = &[
    "flow_assets",
    "flow_cancel",
    "flow_character",
    "flow_characters",
    "flow_download",
    "flow_downloads",
    "flow_edit",
    "flow_generate",
    "flow_new_project",
    "flow_projects",
    "flow_retry",
    "flow_scenes",
    "flow_status",
    "flow_video",
    "flow_voice_preview",
    "flow_voices",
    "flow_wait",
];

/// MCP server that routes tool calls to [`FlowService`] over standard input and output or HTTP.
#[derive(Clone)]
pub(crate) struct FlowMcpServer {
    /// Application service instance.
    service: Arc<FlowService>,
    /// Generated `rmcp` router for registered tools.
    tool_router: ToolRouter<Self>,
    /// Results of tool calls that continued after the inline wait limit.
    background: BackgroundTasks,
    /// Whether tool calls use the restricted HTTP policy.
    restricted_http: bool,
}

impl FlowMcpServer {
    /// Creates a [`FlowMcpServer`] that delegates tool calls to `service`.
    pub(crate) fn new(service: Arc<FlowService>) -> Self {
        Self {
            service,
            tool_router: Self::tool_router(),
            background: BackgroundTasks::default(),
            restricted_http: false,
        }
    }

    /// Removes local-only tools from both the HTTP tool list and dispatcher.
    pub(crate) fn restrict_http_tools(mut self) -> Self {
        self.restricted_http = true;
        for tool in self.tool_router.list_all() {
            if !HTTP_TOOLS.contains(&tool.name.as_ref()) {
                self.tool_router.remove_route(tool.name.as_ref());
            }
        }
        self
    }

    /// Returns a tool error for an action that requires local access.
    fn local_only() -> CallToolResult {
        CallToolResult::error(vec![ContentBlock::text(
            "This action requires local access. For media references over HTTP, use project asset IDs.",
        )])
    }

    /// Serializes `value` as pretty JSON inside an MCP tool success result.
    fn ok_json<T: Serialize>(value: &T) -> CallToolResult {
        match serde_json::to_string_pretty(value) {
            Ok(body) => CallToolResult::success(vec![ContentBlock::text(body)]),
            Err(e) => CallToolResult::error(vec![ContentBlock::text(format!(
                "Failed to serialize response JSON: {}",
                e
            ))]),
        }
    }

    /// Formats a fallible service result as an MCP tool success or error response.
    fn format_result<T: Serialize>(res: Result<T>) -> CallToolResult {
        match res {
            Ok(v) => Self::ok_json(&v),
            Err(e) => CallToolResult::error(vec![ContentBlock::text(format!("{e:#}"))]),
        }
    }

    /// Runs `fut` in a background task and waits up to 45 seconds before returning a pending payload.
    async fn run_patiently<F>(&self, tool: &str, fut: F) -> CallToolResult
    where
        F: Future<Output = Result<Vec<ContentBlock>>> + Send + 'static,
    {
        let task_id = format!("task_{}", &uuid::Uuid::new_v4().to_string()[..8]);
        let (tx, rx) =
            tokio::sync::oneshot::channel::<std::result::Result<Vec<ContentBlock>, String>>();
        let background = self.background.clone();
        let (id, name) = (task_id.clone(), tool.to_string());
        tokio::spawn(async move {
            let payload = fut.await.map_err(|e| format!("{e:#}"));
            if let Err(unsent) = tx.send(payload) {
                // The inline wait ended. Keep the result for the status tool.
                let outcome = unsent
                    .and_then(|blocks| serde_json::to_value(&blocks).map_err(|e| e.to_string()));
                background.finish(&id, &name, outcome);
            }
        });

        let mut rx = rx;
        // `None` is a task that continues. `Some(None)` is a task that ended with no result.
        let inline = match tokio::time::timeout(Duration::from_millis(PATIENCE_MS), &mut rx).await {
            Ok(received) => Some(received.ok()),
            Err(_) => {
                // The task can send its result after the last poll of the channel. Close the
                // channel, so that a later send fails and the task keeps its result. Then read
                // a result that is in the channel already. A closed channel with no result
                // gives an error from `try_recv` while the task continues, so each error is
                // a task that continues.
                rx.close();
                rx.try_recv().ok().map(Some)
            }
        };
        match inline {
            Some(Some(Ok(blocks))) => CallToolResult::success(blocks),
            Some(Some(Err(e))) => CallToolResult::error(vec![ContentBlock::text(e)]),
            Some(None) => CallToolResult::error(vec![ContentBlock::text(format!(
                "{} failed unexpectedly before returning a result",
                tool
            ))]),
            None => {
                self.background.mark_running(&task_id, tool);
                let pending = json!({
                    "pending": true,
                    "task_id": task_id,
                    "message": format!("{} continues in the background. flow_status shows its result under background_tasks with this task_id.", tool)
                });
                Self::ok_json(&pending)
            }
        }
    }

    /// Serves the MCP server over standard input and output until the client disconnects.
    pub(crate) async fn serve_stdio(self) -> Result<()> {
        self.serve(rmcp::transport::stdio())
            .await?
            .waiting()
            .await?;
        Ok(())
    }
}

#[tool_router]
impl FlowMcpServer {
    /// Checks Google Flow session state, active project, queue, SQLite index count, and browser readiness.
    #[tool(
        description = "Check Google Flow session state, active project, job queue, SQLite index count, and browser readiness. Use local=true to read runtime state without waking Chrome."
    )]
    async fn flow_status(&self, Parameters(req): Parameters<StatusParams>) -> CallToolResult {
        let mut res = self
            .service
            .status(req.probe.unwrap_or(false), req.local.unwrap_or(false))
            .await;
        if let Ok(status) = &mut res
            && let Some(map) = status.as_object_mut()
        {
            map.insert(
                "background_tasks".to_string(),
                json!(self.background.list()),
            );
        }
        Self::format_result(res)
    }

    /// Waits for queued or running Google Flow jobs to finish, returning early after 45 seconds if still pending.
    #[tool(description = "Wait for queued or running Google Flow jobs to finish.")]
    async fn flow_wait(&self, Parameters(req): Parameters<WaitParams>) -> CallToolResult {
        match tokio::time::timeout(Duration::from_millis(PATIENCE_MS), self.service.wait(req)).await
        {
            Ok(res) => Self::format_result(res),
            Err(_) => {
                let jobs = self.service.list_jobs().await;
                let pending = json!({
                    "pending": true,
                    "jobs": jobs,
                    "message": "Jobs are still running in the background. Check flow_status or call flow_wait again later."
                });
                Self::ok_json(&pending)
            }
        }
    }

    /// Cancels a queued or running Google Flow job.
    #[tool(description = "Cancel a queued or running Google Flow job.")]
    async fn flow_cancel(&self, Parameters(req): Parameters<JobIdParams>) -> CallToolResult {
        Self::format_result(self.service.cancel(&req.id).await)
    }

    /// Retries a failed or cancelled Google Flow job.
    #[tool(description = "Retry a failed or cancelled Google Flow job.")]
    async fn flow_retry(&self, Parameters(req): Parameters<JobIdParams>) -> CallToolResult {
        Self::format_result(self.service.retry(&req.id).await)
    }

    /// Creates a new Google Flow project.
    #[tool(description = "Create a new Google Flow project.")]
    async fn flow_new_project(
        &self,
        Parameters(req): Parameters<NewProjectParams>,
    ) -> CallToolResult {
        Self::format_result(self.service.new_project(req.title.as_deref()).await)
    }

    /// Lists, creates, opens, renames, or deletes Google Flow projects.
    #[tool(
        description = "List, create, open, rename, or delete Google Flow projects. HTTP allows list, create, and open."
    )]
    async fn flow_projects(&self, Parameters(req): Parameters<ProjectsParams>) -> CallToolResult {
        if self.restricted_http
            && !matches!(
                req.action,
                ProjectsAction::List | ProjectsAction::Create | ProjectsAction::Open
            )
        {
            return Self::local_only();
        }
        Self::format_result(self.service.projects(req).await)
    }

    /// Lists assets or uploads local images and videos to the active Google Flow project.
    #[tool(
        description = "List or upload assets in the active Google Flow project. Use list with optional query, kind, collection, and limit filters. Upload requires local access."
    )]
    async fn flow_assets(&self, Parameters(req): Parameters<AssetsParams>) -> CallToolResult {
        if self.restricted_http && req.action != AssetAction::List {
            return Self::local_only();
        }
        Self::format_result(self.service.assets(req).await)
    }

    /// Renames assets or collections in the active Google Flow project.
    #[tool(description = "Rename assets or collections in the active Google Flow project.")]
    async fn flow_rename(&self, Parameters(req): Parameters<RenameParams>) -> CallToolResult {
        Self::format_result(self.service.rename(req.items).await)
    }

    /// Lists, creates, renames, populates, uncollects, or deletes collections.
    #[tool(
        description = "List, create, rename, populate, uncollect, or delete asset collections in the active Google Flow project."
    )]
    async fn flow_collections(
        &self,
        Parameters(req): Parameters<CollectionsParams>,
    ) -> CallToolResult {
        Self::format_result(self.service.collections(req).await)
    }

    /// Moves a matching asset or collection to trash in the active Google Flow project.
    #[tool(
        description = "Move a matching asset or collection to trash in the active Google Flow project. If more than one asset matches, the tool fails; then use the asset ID."
    )]
    async fn flow_trash(&self, Parameters(req): Parameters<TrashParams>) -> CallToolResult {
        Self::format_result(self.service.trash(&req.r#match).await)
    }

    /// Downloads a media asset from the active Google Flow project.
    #[tool(
        description = "Download an image, video, audio, or character asset from the active Google Flow project."
    )]
    async fn flow_download(
        &self,
        context: RequestContext<RoleServer>,
        Parameters(req): Parameters<DownloadParams>,
    ) -> CallToolResult {
        let service = Arc::clone(&self.service);
        let include_link = context
            .protocol_version()
            .is_none_or(|v| v.as_str() >= ProtocolVersion::V_2025_06_18.as_str());
        self.run_patiently("flow_download", async move {
            let record = service.download(req).await?;
            let payload = json!({
                "file": record.file_path,
                "resource_uri": record.resource_uri,
                "record": record,
            });
            let text = serde_json::to_string_pretty(&payload)?;
            let mut blocks = vec![ContentBlock::text(text)];
            if include_link {
                blocks.push(ContentBlock::resource_link(
                    service::record_to_mcp_resource(&record),
                ));
            }
            Ok(blocks)
        })
        .await
    }

    /// Queries, inspects, reads chunks from, prunes, deletes, or clears local downloads.
    #[tool(
        description = "List, inspect, read binary chunks, prune, delete, or clear locally downloaded media files. HTTP allows list, get, and read_chunk."
    )]
    async fn flow_downloads(&self, Parameters(req): Parameters<DownloadsParams>) -> CallToolResult {
        if self.restricted_http
            && !matches!(
                req.action.as_deref(),
                None | Some("list" | "get" | "read_chunk")
            )
        {
            return Self::local_only();
        }
        Self::format_result(self.service.downloads(req).await)
    }

    /// Signs in to Google Flow through Chrome and manages session cookies.
    #[tool(description = "Sign in to Google Flow through Google Chrome and save session cookies.")]
    async fn flow_login(&self, Parameters(req): Parameters<LoginParams>) -> CallToolResult {
        Self::format_result(self.service.login(req).await)
    }

    /// Queues an image or video generation job in Google Flow.
    #[tool(
        description = "Queue an image or video generation job in Google Flow. Use project asset IDs for media references over HTTP."
    )]
    async fn flow_generate(&self, Parameters(req): Parameters<GenerateParams>) -> CallToolResult {
        if self.restricted_http && req.frames.as_ref().is_some_and(|files| !files.is_empty()) {
            return Self::local_only();
        }
        Self::format_result(self.service.generate(req).await)
    }

    /// Manages Flow Agent project settings, sessions, and turns.
    #[tool(
        description = "Manage Flow Agent project settings and chat. Read or update generation confirmation, image and video defaults, and memory cards. Create, list, rename, or delete sessions, send messages, read history, check or resume turns, respond to requests, or stop a turn."
    )]
    async fn flow_agent(&self, Parameters(req): Parameters<AgentParams>) -> CallToolResult {
        Self::format_result(self.service.agent(req).await)
    }

    /// Queues an edit job for a matching asset in Google Flow.
    #[tool(description = "Queue an edit job for a matching asset in Google Flow.")]
    async fn flow_edit(&self, Parameters(req): Parameters<EditParams>) -> CallToolResult {
        Self::format_result(self.service.edit(req).await)
    }

    /// Lists, creates, adds clips to, renames, or trashes Google Flow scenes.
    #[tool(
        description = "List, create, add clips to, rename, or trash Google Flow scenes. HTTP allows list, create, and add_clips."
    )]
    async fn flow_scenes(&self, Parameters(req): Parameters<ScenesParams>) -> CallToolResult {
        if self.restricted_http
            && !matches!(
                req.action,
                ScenesAction::List | ScenesAction::Create | ScenesAction::AddClips
            )
        {
            return Self::local_only();
        }
        Self::format_result(self.service.scenes(req).await)
    }

    /// Trims a video immediately or queues a video extension job.
    #[tool(
        description = "Trim a Google Flow video immediately or queue a video extension job. HTTP allows extend."
    )]
    async fn flow_video(&self, Parameters(req): Parameters<VideoParams>) -> CallToolResult {
        if self.restricted_http && req.action != VideoAction::Extend {
            return Self::local_only();
        }
        Self::format_result(self.service.video(req).await)
    }

    /// Queues a character reference sheet job in the active Google Flow project.
    #[tool(
        description = "Queue a character reference sheet job in the active Google Flow project. Use project asset IDs for media references over HTTP."
    )]
    async fn flow_character(&self, Parameters(req): Parameters<CharacterParams>) -> CallToolResult {
        if self.restricted_http && req.refs.as_ref().is_some_and(|files| !files.is_empty()) {
            return Self::local_only();
        }
        Self::format_result(self.service.character(req).await)
    }

    /// Queues an edit job for a character asset in Google Flow.
    #[tool(description = "Queue an edit job for a character asset in Google Flow.")]
    async fn flow_character_edit(
        &self,
        Parameters(req): Parameters<CharacterEditParams>,
    ) -> CallToolResult {
        Self::format_result(self.service.character_edit(req).await)
    }

    /// Lists character entities in the active Google Flow project.
    #[tool(description = "List character entities in the active Google Flow project.")]
    async fn flow_characters(&self) -> CallToolResult {
        Self::format_result(self.service.characters().await)
    }

    /// Lists available Google Flow character voices.
    #[tool(description = "List available Google Flow character voices.")]
    async fn flow_voices(&self, Parameters(req): Parameters<VoicesParams>) -> CallToolResult {
        Self::format_result(self.service.voices(req).await)
    }

    /// Plays a character voice preview and downloads the audio file.
    #[tool(
        description = "Play the voice preview of a Google Flow character and download the audio file. With `voice`, audition a base voice with sample and performance text without saving it."
    )]
    async fn flow_voice_preview(
        &self,
        Parameters(req): Parameters<VoicePreviewParams>,
    ) -> CallToolResult {
        Self::format_result(self.service.voice_preview(req).await)
    }
}

#[tool_handler(router = self.tool_router)]
impl ServerHandler for FlowMcpServer {
    /// Returns MCP server capabilities and version metadata.
    fn get_info(&self) -> ServerInfo {
        ServerInfo::new(
            ServerCapabilities::builder()
                .enable_tools()
                .enable_resources()
                .build(),
        )
        .with_server_info(Implementation::new("flow-mcp", env!("CARGO_PKG_VERSION")))
    }

    /// Lists downloaded media files as paginated MCP resources.
    async fn list_resources(
        &self,
        request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> std::result::Result<ListResourcesResult, ErrorData> {
        let all = self
            .service
            .list_download_resources()
            .await
            .map_err(|e| ErrorData::internal_error(format!("{e:#}"), None))?;
        let offset = match request.and_then(|p| p.cursor) {
            Some(c) => c.parse::<usize>().map_err(|_| {
                ErrorData::invalid_params("Invalid pagination cursor for resources/list", None)
            })?,
            None => 0,
        };
        if offset > all.len() || (offset == all.len() && offset > 0) {
            return Err(ErrorData::invalid_params(
                "Pagination cursor out of range for resources/list",
                None,
            ));
        }
        let end = (offset + RESOURCE_PAGE_SIZE).min(all.len());
        let page = all[offset..end].to_vec();
        let mut res = ListResourcesResult::with_all_items(page);
        if end < all.len() {
            res.next_cursor = Some(end.to_string());
        }
        Ok(res)
    }

    /// Advertises MCP resource URI templates for record IDs and Google Flow asset IDs.
    async fn list_resource_templates(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> std::result::Result<ListResourceTemplatesResult, ErrorData> {
        let by_id = ResourceTemplate::new(
            format!("{}{{id}}", DOWNLOAD_RESOURCE_PREFIX),
            "flow-download-by-id",
        )
        .with_title("Downloaded Media by Record ID")
        .with_description("Read a downloaded media file by its SQLite row ID.");

        let by_asset = ResourceTemplate::new(
            format!("{}{{asset_id}}", DOWNLOAD_ASSET_RESOURCE_PREFIX),
            "flow-download-by-asset-id",
        )
        .with_title("Downloaded Media by Asset ID")
        .with_description("Read the latest downloaded media file for a Google Flow asset ID.");

        Ok(ListResourceTemplatesResult::with_all_items(vec![
            by_id, by_asset,
        ]))
    }

    /// Reads one downloaded media file addressed by a `flow://downloads/...` URI.
    async fn read_resource(
        &self,
        request: ReadResourceRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> std::result::Result<ReadResourceResponse, ErrorData> {
        match self.service.read_download_resource(&request.uri).await {
            Ok(contents) => Ok(ReadResourceResult::new(vec![contents]).into()),
            Err(ResourceReadError::NotFound(msg)) => Err(ErrorData::resource_not_found(msg, None)),
            Err(ResourceReadError::InvalidUri(msg) | ResourceReadError::TooLarge(msg)) => {
                Err(ErrorData::invalid_params(msg, None))
            }
            Err(ResourceReadError::Internal(msg)) => Err(ErrorData::internal_error(msg, None)),
        }
    }
}

/// Reads a JSON `null` as the default value of the type.
///
/// Some MCP clients send `null` for an optional argument. The `action` of a tool is an
/// enum, and the plain enum reader refuses `null`. The schema does not change.
pub(crate) fn null_as_default<'de, D, T>(deserializer: D) -> std::result::Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de> + Default,
{
    Ok(Option::<T>::deserialize(deserializer)?.unwrap_or_default())
}
