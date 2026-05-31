//! # product-activiti
//!
//! Vendor: Activiti Foundation. Product-foundation crate for the
//! Activiti BPMN engine — Java BPMN runtime with REST API at
//! `/activiti-rest/service/*`.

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
