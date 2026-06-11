//! # product-cisco
//!
//! Cisco — multi-OS network products (IOS / IOS-XE / IOS-XR / NX-OS); 
//! switches, routers, datacenter fabrics; mgmt via SSH CLI / NETCONF / 
//! RESTCONF / DNAC API.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub mgmt_endpoint: String,
    pub auth_token_env: String,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("HTTP / API error: {0}")]
    Api(String),
    #[error("auth error: {0}")]
    Auth(String),
    #[error("malformed config: {0}")]
    Config(String),
}
