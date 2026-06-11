//! # product-ontap
//!
//! Vendor: NetApp Inc. Product-fndn crate for **ONTAP** —
//! REST 2.x at `/api/...`. Native auth is HTTP Basic against the
//! cluster management URL; `svm_filter` scopes extraction to a
//! single SVM.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use fndn_asset::HttpServiceAuth as Auth;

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
/// [`fndn_asset::StorAttribute`] for the vocabulary.
pub const ATTRIBUTES: &[fndn_asset::StorAttribute] = &[
    fndn_asset::StorAttribute::Block,
    fndn_asset::StorAttribute::File,
    fndn_asset::StorAttribute::Object,
    fndn_asset::StorAttribute::Multiprotocol,
    fndn_asset::StorAttribute::Unified,
    fndn_asset::StorAttribute::Appliance,
    fndn_asset::StorAttribute::Enterprise,
];
