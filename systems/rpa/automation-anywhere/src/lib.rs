//! # product-automation-anywhere
//!
//! Vendor: Automation Anywhere Inc. Product-foundation crate for
//! Automation Anywhere Control Room (A360). Native auth is the
//! v2 username + API-key combination — packaged here as
//! `Auth::Basic { user, password = api_key }`.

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
