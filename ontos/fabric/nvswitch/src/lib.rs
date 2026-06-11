//! # product-nvswitch
//!
//! NVIDIA NVSwitch — switch chip that extends NVLink across N GPUs 
//! (NVLink Fabric); used in DGX H100 / B200 racks for fully-connected 
//! 8-72 GPU domains.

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
