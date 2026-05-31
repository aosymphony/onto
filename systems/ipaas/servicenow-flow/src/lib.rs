//! # product-servicenow-flow
//!
//! Vendor: ServiceNow Inc. Product-foundation crate for the
//! ServiceNow Flow Designer — the citizen-automation entry point on
//! the ServiceNow Now Platform. Native auth is Basic over the
//! ServiceNow Table API.
//!
//! Note: the unrelated `product-anow` crate covers **Beta Systems
//! ANOW!** workload-automation (`/automatenow/api/...`), not
//! ServiceNow's "Advanced Workflow". Don't conflate the two — the
//! naming collision is unfortunate.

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
    #[error("schema: {0}")]
    Schema(String),
}
