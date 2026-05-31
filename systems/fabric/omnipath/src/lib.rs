//! # product-omnipath
//!
//! Intel Omni-Path Architecture (OPA) — discontinued by Intel 2017 but 
//! still in deployed HPC clusters; sold to Cornelis Networks for 
//! continued support. 100 Gbps host fabric interface.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub fabric_id: String,
    pub mgmt_endpoint: String,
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
