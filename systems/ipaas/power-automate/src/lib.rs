//! # product-power-automate
//!
//! Vendor: Microsoft. Product-foundation crate for Power Automate
//! (cloud + desktop). Native auth is Azure AD OAuth2 client-
//! credentials (use `Auth::OAuth2`); `tenant_id` is the Azure AD
//! tenant for the token endpoint.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use foundation_asset::HttpServiceAuth as Auth;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub base_url: String,
    pub auth: Auth,
    /// Azure AD tenant id (used for token endpoint URL).
    pub tenant_id: String,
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
