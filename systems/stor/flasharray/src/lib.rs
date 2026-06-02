//! # product-flasharray
//!
//! Vendor: Pure Storage Inc. Product-foundation crate for
//! **FlashArray** (block — iSCSI / FC / NVMe-oF). Sister to
//! [`product-flashblade`] (file + object).
//!
//! Auth: FlashArray uses `x-auth-token: <session-token>` per
//! request, NOT a standard HTTP `Authorization` header.
//! Operators run the `/login` dance (POST with `api-token: <key>`)
//! separately and pass the resulting session token in. We keep
//! `token` as a vendor-native field rather than coercing onto
//! `HttpServiceAuth` because the wire mechanic is different.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// FlashArray REST 2.x base endpoint (e.g. `https://fa1.example.com`).
    pub endpoint: String,
    /// Session token (sent as `x-auth-token`).
    #[serde(default, skip_serializing)]
    pub token: Option<String>,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("HTTP error: {0}")]
    Http(String),
    #[error("auth error (HTTP {status}): {message}")]
    Auth { status: u16, message: String },
    #[error("FlashArray returned HTTP {status}: {message}")]
    Server { status: u16, message: String },
    #[error("JSON parse error at {endpoint}: {message}")]
    JsonParse { endpoint: String, message: String },
    #[error("malformed config: {0}")]
    Config(String),
}

/// Storage-product characteristics — see
/// [`fdn_asset::StorAttribute`] for the vocabulary.
pub const ATTRIBUTES: &[fdn_asset::StorAttribute] = &[
    fdn_asset::StorAttribute::Block,
    fdn_asset::StorAttribute::Appliance,
    fdn_asset::StorAttribute::Enterprise,
    fdn_asset::StorAttribute::AllFlash,
];
