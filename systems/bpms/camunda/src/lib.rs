//! # product-camunda
//!
//! Vendor: Camunda Services GmbH. Product-foundation crate
//! covering both **Camunda Platform 7** (REST API at
//! `/engine-rest/*`) and **Camunda 8 / Zeebe** (gRPC + REST,
//! optional `zeebe_gateway` URL).

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use foundation_asset::HttpServiceAuth as Auth;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub base_url: String,
    pub auth: Auth,
    /// Camunda 8 / Zeebe gateway URL — distinct from the Camunda 7
    /// REST `base_url`. None = Camunda Platform 7 only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zeebe_gateway: Option<String>,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("transport: {0}")]
    Transport(String),
    #[error("http {status}: {message}")]
    HttpStatus { status: u16, message: String },
    #[error("auth: {0}")]
    Auth(String),
    #[error("bpmn parse: {0}")]
    BpmnParse(String),
}
