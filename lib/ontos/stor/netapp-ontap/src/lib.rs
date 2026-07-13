//! # product-ontap
//!
//! Vendor: NetApp Inc. Product-fndn crate for **ONTAP** —
//! REST 2.x at `/api/...`. Native auth is HTTP Basic against the
//! cluster management URL; `svm_filter` scopes extraction to a
//! single SVM.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use fnas_asset::HttpServiceAuth as Auth;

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
/// [`fnas_asset::StorAttribute`] for the vocabulary.
pub const ATTRIBUTES: &[fnas_asset::StorAttribute] = &[
    fnas_asset::StorAttribute::Block,
    fnas_asset::StorAttribute::File,
    fnas_asset::StorAttribute::Object,
    fnas_asset::StorAttribute::Multiprotocol,
    fnas_asset::StorAttribute::Unified,
    fnas_asset::StorAttribute::Appliance,
    fnas_asset::StorAttribute::Enterprise,
];


// ── ontology registration ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-stor-netapp-ontap",
    category: "stor",
    vendor: "netapp-ontap",
    object_kinds: &[fnas_asset::AssetKind::Storage(fnas_asset::StorageKind::Volume), fnas_asset::AssetKind::Storage(fnas_asset::StorageKind::Filesystem), fnas_asset::AssetKind::Storage(fnas_asset::StorageKind::Bucket)],
    capabilities: &[
        fnas_asset::KnownCapability::Discoverable,
        fnas_asset::KnownCapability::Protectable,
    ],
    actions: &[fnas_asset::KnownAction::Discover, fnas_asset::KnownAction::Protect, fnas_asset::KnownAction::Snapshot, fnas_asset::KnownAction::SnapDiff, fnas_asset::KnownAction::Pack, fnas_asset::KnownAction::Unpack],
    links: &[
        fnas_asset::RelationshipKind::HostedOn,
        fnas_asset::RelationshipKind::ConnectedTo,
    ],
}}
