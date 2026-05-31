//! # product-uipath
//!
//! Vendor: UiPath Inc. Product-foundation crate for UiPath
//! Orchestrator (cloud + on-prem) — RPA management plane. Native
//! auth is OAuth2 client-credentials (use `Auth::OAuth2`);
//! `tenant_name` selects the orchestrator tenant.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use foundation_asset::HttpServiceAuth as Auth;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub base_url: String,
    pub auth: Auth,
    /// UiPath orchestrator tenant name.
    pub tenant_name: String,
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
