//! # product-spectrum-protect
//!
//! Vendor: IBM. Product-foundation crate for IBM Spectrum Protect
//! (formerly Tivoli Storage Manager / TSM). `base_url` is the
//! Operations Center (OC) URL. Native auth is Basic; the
//! `dsmadmc_path` field optionally configures a local
//! command-line `dsmadmc` binary path for shell-mediated queries.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use foundation_asset::HttpServiceAuth as Auth;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub base_url: String,
    pub auth: Auth,
    /// Optional local `dsmadmc` binary path (for shell fallback).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dsmadmc_path: Option<String>,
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
