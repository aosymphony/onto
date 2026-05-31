//! # product-veeam
//!
//! Vendor: Veeam Software. Product-foundation crate for Veeam
//! Backup & Replication (VBR) — REST API at `/api/v1/*`. Native
//! auth is OAuth2 token at `POST /api/oauth2/token`; common
//! integrations also use Basic.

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
