//! # product-jbpm
//!
//! Vendor: Red Hat. Product-foundation crate for jBPM — open-source
//! BPM platform served via the KIE Server REST API at
//! `/kie-server/services/rest/server/*`. `base_url` is the KIE
//! Server URL.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use foundation_asset::HttpServiceAuth as Auth;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub base_url: String,
    pub auth: Auth,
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
