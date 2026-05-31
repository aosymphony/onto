//! # product-ontap
//!
//! Vendor: NetApp Inc. Product-foundation crate for **ONTAP** —
//! REST 2.x at `/api/...`. Native auth is HTTP Basic against the
//! cluster management URL; `svm_filter` scopes extraction to a
//! single SVM.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use foundation_asset::HttpServiceAuth as Auth;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Cluster management URL — e.g. `https://cluster.example.com`.
    pub base_url: String,
    pub auth: Auth,
    /// Optional SVM filter — when set, scope extraction to volumes /
    /// LUNs / exports / replication owned by this SVM. None = all SVMs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub svm_filter: Option<String>,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("HTTP error: {0}")]
    Http(String),
    #[error("auth error (HTTP {status}): {message}")]
    Auth { status: u16, message: String },
    #[error("ONTAP returned HTTP {status}: {message}")]
    Server { status: u16, message: String },
    #[error("JSON parse error at {endpoint}: {message}")]
    JsonParse { endpoint: String, message: String },
    #[error("malformed config: {0}")]
    Config(String),
}

/// Storage-product characteristics — see
/// [`foundation_asset::StorAttribute`] for the vocabulary.
pub const ATTRIBUTES: &[foundation_asset::StorAttribute] = &[
    foundation_asset::StorAttribute::Block,
    foundation_asset::StorAttribute::File,
    foundation_asset::StorAttribute::Object,
    foundation_asset::StorAttribute::Multiprotocol,
    foundation_asset::StorAttribute::Unified,
    foundation_asset::StorAttribute::Appliance,
    foundation_asset::StorAttribute::Enterprise,
];
