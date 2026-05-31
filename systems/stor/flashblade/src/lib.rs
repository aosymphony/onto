//! # product-flashblade
//!
//! Vendor: Pure Storage Inc. Product-foundation crate for
//! **FlashBlade** (file via NFS / SMB + object via S3). Sister to
//! [`product-flasharray`] (block).
//!
//! Auth: FlashBlade uses `x-auth-token: <session-token>` per
//! request, same as FlashArray. Operators run the `/login` dance
//! (POST with `api-token: <key>`) separately and pass the
//! resulting session token in.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// FlashBlade REST 2.x base endpoint (e.g. `https://fb1.example.com`).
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
    #[error("FlashBlade returned HTTP {status}: {message}")]
    Server { status: u16, message: String },
    #[error("JSON parse error at {endpoint}: {message}")]
    JsonParse { endpoint: String, message: String },
    #[error("malformed config: {0}")]
    Config(String),
}

/// Storage-product characteristics — see
/// [`foundation_asset::StorAttribute`] for the vocabulary.
pub const ATTRIBUTES: &[foundation_asset::StorAttribute] = &[
    foundation_asset::StorAttribute::File,
    foundation_asset::StorAttribute::Object,
    foundation_asset::StorAttribute::Multiprotocol,
    foundation_asset::StorAttribute::Distributed,
    foundation_asset::StorAttribute::Appliance,
    foundation_asset::StorAttribute::Enterprise,
    foundation_asset::StorAttribute::AllFlash,
];
