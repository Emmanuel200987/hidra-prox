use axum::{
    body::Body,
    extract::{ConnectInfo, Request, State},
    http::{header, HeaderValue, StatusCode, Uri},
    response::Response,
    routing::any,
    Router,
};
use http_body_util::BodyExt;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use crate::cache::Cache;
use crate::config::Config;
use crate::error::AppError;
use crate::limiter::Limiter;

struct AppState {
    config: Config,
    cache: Cache,
    limiter: Limiter,
    client: reqwest::Client,
}

pub async fn run_server(config: Config) -> Result<(), AppError> {
    let addr = config.socket_addr()?;
    let state = Arc::new(AppState {
        config: config.clone(),
        cache: Cache::new(config.cache_ttl_secs),
        limiter: Limiter::new(config.rate_limit_max, config.rate_limit_per_secs),
        client: reqwest::Client::builder()
            .timeout(Duration::from_secs(config.request_timeout_secs))
            .build()
            .map_err(|e| AppError::Proxy(e.to_string()))?,
    });
    let app = Router::new()
        .route("/*path", any(handler))
        .with_state(state);
    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .map_err(|e| AppError::Io(e))?;
    tracing::info!(address = %addr, "hidra-prox listening");
    let make_svc = app.into_make_service_with_connect_info::<SocketAddr>();
    axum::serve(listener, make_svc)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .map_err(|e| AppError::Proxy(e.to_string()))?;
    Ok(())
}

async fn shutdown_signal() {
    let _ = tokio::signal::ctrl_c().await;
}

async fn handler(
    State(state): State<Arc<AppState>>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    request: Request<Body>,
) -> Result<Response, AppError> {
    let (parts, body) = request.into_parts();
    let collected = body.collect().await;
    let bytes = match collected {
        Ok(aggregated) => aggregated.to_bytes(),
        Err(_) => return Err(AppError::Proxy("failed to read request body".to_string())),
    };
    let key = format!("{} {}", parts.method, parts.uri);

    let client_ip = addr.ip().to_string();
    state.limiter.check(&client_ip).await?;

    if let Some(cached) = state.cache.get(&key).await {
        let mut response = Response::new(Body::from(cached));
        *response.status_mut() = StatusCode::OK;
        response
            .headers_mut()
            .insert("x-cache", HeaderValue::from_static("HIT"));
        return Ok(response);
    }

    let upstream = format!("{}{}", state.config.upstream.trim_end_matches('/'), parts.uri);
    let _uri: Uri = upstream
        .parse()
        .map_err(|e: http::uri::InvalidUri| AppError::Proxy(e.to_string()))?;
    let method = reqwest::Method::from_bytes(parts.method.as_str().as_bytes())
        .map_err(|e| AppError::Proxy(e.to_string()))?;
    let mut builder = state.client.request(method, &upstream);
    for (name, value) in parts.headers.iter() {
        if name != header::HOST && name != header::CONTENT_LENGTH {
            let hname = reqwest::header::HeaderName::from_bytes(name.as_str().as_bytes())
                .map_err(|e| AppError::Proxy(e.to_string()))?;
            let hvalue = reqwest::header::HeaderValue::from_bytes(value.as_bytes())
                .map_err(|e| AppError::Proxy(e.to_string()))?;
            builder = builder.header(hname, hvalue);
        }
    }
    builder = builder.body(reqwest::Body::from(bytes.clone()));
    let response = builder.send().await.map_err(|e| AppError::Proxy(e.to_string()))?;
    let status = StatusCode::from_u16(response.status().as_u16())
        .unwrap_or(StatusCode::BAD_GATEWAY);
    let body_bytes = response
        .bytes()
        .await
        .map_err(|e| AppError::Proxy(e.to_string()))?;
    state.cache.set(&key, body_bytes.to_vec()).await;

    let mut out = Response::new(Body::from(body_bytes));
    *out.status_mut() = status;
    out.headers_mut()
        .insert("x-cache", HeaderValue::from_static("MISS"));
    Ok(out)
}
