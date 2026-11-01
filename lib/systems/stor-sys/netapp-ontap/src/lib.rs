//! # product-ontap
//!
//! Vendor: NetApp Inc. Product-fndn crate for **ONTAP** —
//! REST 2.x at `/api/...`. Native auth is HTTP Basic against the
//! cluster management URL; `svm_filter` scopes extraction to a
//! single SVM.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use iasf_entity::HttpServiceAuth as Auth;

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
/// [`iasf_entity::StorAttribute`] for the vocabulary.
pub const ATTRIBUTES: &[iasf_entity::StorAttribute] = &[
    iasf_entity::StorAttribute::Block,
    iasf_entity::StorAttribute::File,
    iasf_entity::StorAttribute::Object,
    iasf_entity::StorAttribute::Multiprotocol,
    iasf_entity::StorAttribute::Unified,
    iasf_entity::StorAttribute::Appliance,
    iasf_entity::StorAttribute::Enterprise,
];


// ── ontology registration ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-stor-netapp-ontap",
    category: "stor",
    vendor: "netapp-ontap",
    object_kinds: &[iasf_entity::AssetKind::Storage(iasf_entity::StorageKind::Volume), iasf_entity::AssetKind::Storage(iasf_entity::StorageKind::Filesystem), iasf_entity::AssetKind::Storage(iasf_entity::StorageKind::Bucket)],
    capabilities: &[
        iasf_entity::KnownCapability::Discoverable,
        iasf_entity::KnownCapability::Protectable,
    ],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Protect, iasf_entity::KnownAction::Snapshot, iasf_entity::KnownAction::SnapDiff, iasf_entity::KnownAction::Pack, iasf_entity::KnownAction::Unpack],
    links: &[
        iasf_entity::RelationshipKind::HostedOn,
        iasf_entity::RelationshipKind::ConnectedTo,
    ],
}}
