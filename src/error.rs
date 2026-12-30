use axum::{
    body::Body,
    http::{HeaderValue, StatusCode},
    response::{IntoResponse, Response},
};
use std::net::AddrParseError;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("config: {0}")]
    Config(String),
    #[error("cache: {0}")]
    Cache(String),
    #[error("limiter: {0}")]
    Limiter(String),
    #[error("proxy: {0}")]
    Proxy(String),
    #[error("transport: {0}")]
    Transport(#[from] reqwest::Error),
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
    #[error("addr: {0}")]
    Addr(#[from] AddrParseError),
    #[error("toml de: {0}")]
    TomlDe(#[from] toml::de::Error),
    #[error("toml ser: {0}")]
    TomlSer(#[from] toml::ser::Error),
    #[error("parse: {0}")]
    Parse(#[from] std::num::ParseIntError),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, body) = match &self {
            AppError::Limiter(_) => (
                StatusCode::TOO_MANY_REQUESTS,
                self.to_string().into_bytes(),
            ),
            _ => (
                StatusCode::BAD_GATEWAY,
                self.to_string().into_bytes(),
            ),
        };
        let mut response = Response::new(Body::from(body));
        *response.status_mut() = status;
        response
            .headers_mut()
            .insert("content-type", HeaderValue::from_static("text/plain; charset=utf-8"));
        response
    }
}
