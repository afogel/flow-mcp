// Copyright 2026 ByteLand Technology Limited
// SPDX-License-Identifier: MIT

//! Streamable HTTP transport for the MCP server, with optional bearer token authentication.
//!
//! The server accepts native clients using a loopback HTTP authority, including through an IAP
//! TCP tunnel. When configured, the bearer token is required on every request.

use anyhow::{Context, Result};
use axum::extract::{Request, State};
use axum::http::{StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use rmcp::transport::streamable_http_server::session::local::LocalSessionManager;
use rmcp::transport::streamable_http_server::{StreamableHttpServerConfig, StreamableHttpService};
use std::future::Future;
use std::net::SocketAddr;
use std::sync::Arc;

use crate::mcp::FlowMcpServer;

/// URL path of the MCP endpoint.
const MCP_PATH: &str = "/mcp";

/// Settings for the Streamable HTTP transport.
#[derive(Debug, Clone)]
pub(crate) struct HttpOptions {
    /// Socket address to listen on.
    pub(crate) addr: SocketAddr,
    /// Bearer token that each request must send, or `None` for no authentication.
    pub(crate) token: Option<String>,
}

/// Returns `true` when `a` equals `b`, in a time that depends only on the lengths.
fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

/// Rejects browser origins and checks the bearer token when one is configured.
async fn guard_request(
    State(token): State<Option<Arc<str>>>,
    request: Request,
    next: Next,
) -> Response {
    if request.headers().contains_key(header::ORIGIN) {
        return (StatusCode::FORBIDDEN, "Browser origins are not allowed.").into_response();
    }
    if let Some(token) = token {
        let authorized = request
            .headers()
            .get(header::AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.strip_prefix("Bearer "))
            .is_some_and(|given| constant_time_eq(given.as_bytes(), token.as_bytes()));
        if !authorized {
            // A 401 would start an OAuth flow, which this server does not support.
            return (
                StatusCode::FORBIDDEN,
                "Missing or wrong bearer token. Send Authorization: Bearer <token>.",
            )
                .into_response();
        }
    }
    next.run(request).await
}

/// Serves `server` over Streamable HTTP at `<addr>/mcp` until `shutdown` completes.
///
/// Fails when `options.addr` is not a loopback address and `options.token` is `None`.
pub(crate) async fn serve_http(
    server: FlowMcpServer,
    options: HttpOptions,
    shutdown: impl Future<Output = ()> + Send + 'static,
) -> Result<()> {
    if options.token.is_none() && !options.addr.ip().is_loopback() {
        anyhow::bail!(
            "Set --http-token or FLOW_MCP_HTTP_TOKEN to listen on {}, because it is not a loopback address",
            options.addr
        );
    }

    let config =
        StreamableHttpServerConfig::default().with_allowed_hosts(["localhost", "127.0.0.1", "::1"]);
    let cancel = config.cancellation_token.clone();
    let server = server.restrict_http_tools();
    let service = StreamableHttpService::new(
        move || Ok(server.clone()),
        Arc::new(LocalSessionManager::default()),
        config,
    );
    let router =
        axum::Router::new()
            .nest_service(MCP_PATH, service)
            .layer(middleware::from_fn_with_state(
                options.token.map(Arc::<str>::from),
                guard_request,
            ));

    let listener = tokio::net::TcpListener::bind(options.addr)
        .await
        .with_context(|| format!("Failed to listen on {}", options.addr))?;
    let local = listener.local_addr()?;
    eprintln!("flow-mcp serves MCP over HTTP at http://{local}{MCP_PATH}");
    axum::serve(listener, router)
        .with_graceful_shutdown(async move {
            shutdown.await;
            cancel.cancel();
        })
        .await?;
    Ok(())
}
