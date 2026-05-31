//! # product-datto
//!
//! Vendor: Datto / Kaseya. Product-foundation crate for the Datto
//! SIRIS / ALTO platform — REST API auth uses key + secret, mapped
//! onto canonical `Auth::OAuth2` via client_id=key, client_secret=
//! secret (the API uses HMAC over the same pair).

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
