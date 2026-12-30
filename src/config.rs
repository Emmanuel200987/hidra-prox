use serde::{Deserialize, Serialize};
use std::net::SocketAddr;

use crate::error::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub listen_addr: String,
    pub listen_port: u16,
    pub upstream: String,
    pub cache_ttl_secs: u64,
    pub rate_limit_max: u64,
    pub rate_limit_per_secs: u64,
    pub request_timeout_secs: u64,
}

impl Config {
    pub fn from_cli(
        listen_addr: String,
        listen_port: u16,
        upstream: String,
        cache_ttl_secs: u64,
        rate_limit_max: u64,
        rate_limit_per_secs: u64,
        request_timeout_secs: u64,
    ) -> Result<Self, Error> {
        Ok(Self {
            listen_addr,
            listen_port,
            upstream,
            cache_ttl_secs,
            rate_limit_max,
            rate_limit_per_secs,
            request_timeout_secs,
        })
    }

    pub fn socket_addr(&self) -> Result<SocketAddr, Error> {
        format!("{}:{}", self.listen_addr, self.listen_port)
            .parse()
            .map_err(|e| Error::Addr(e))
    }
}
