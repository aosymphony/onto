//! # product-ontap
//!
//! Vendor: NetApp Inc. Product-fndn crate for **ONTAP** —
//! REST 2.x at `/api/...`. Native auth is HTTP Basic against the
//! cluster management URL; `svm_filter` scopes extraction to a
//! single SVM.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use asif_entity::HttpServiceAuth as Auth;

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
/// [`asif_entity::StorAttribute`] for the vocabulary.
pub const ATTRIBUTES: &[asif_entity::StorAttribute] = &[
    asif_entity::StorAttribute::Block,
    asif_entity::StorAttribute::File,
    asif_entity::StorAttribute::Object,
    asif_entity::StorAttribute::Multiprotocol,
    asif_entity::StorAttribute::Unified,
    asif_entity::StorAttribute::Appliance,
    asif_entity::StorAttribute::Enterprise,
];


// ── ontology registration ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-stor-netapp-ontap",
    category: "stor",
    vendor: "netapp-ontap",
    object_kinds: &[asif_entity::AssetKind::Storage(asif_entity::StorageKind::Volume), asif_entity::AssetKind::Storage(asif_entity::StorageKind::Filesystem), asif_entity::AssetKind::Storage(asif_entity::StorageKind::Bucket)],
    capabilities: &[
        asif_entity::KnownCapability::Discoverable,
        asif_entity::KnownCapability::Protectable,
    ],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Protect, asif_entity::KnownAction::Snapshot, asif_entity::KnownAction::SnapDiff, asif_entity::KnownAction::Pack, asif_entity::KnownAction::Unpack],
    links: &[
        asif_entity::RelationshipKind::HostedOn,
        asif_entity::RelationshipKind::ConnectedTo,
    ],
}}
