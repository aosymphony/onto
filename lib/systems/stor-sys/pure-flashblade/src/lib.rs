//! # product-flashblade
//!
//! Vendor: Pure Storage Inc. Product-fndn crate for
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
/// [`asif_entity::StorAttribute`] for the vocabulary.
pub const ATTRIBUTES: &[asif_entity::StorAttribute] = &[
    asif_entity::StorAttribute::File,
    asif_entity::StorAttribute::Object,
    asif_entity::StorAttribute::Multiprotocol,
    asif_entity::StorAttribute::Distributed,
    asif_entity::StorAttribute::Appliance,
    asif_entity::StorAttribute::Enterprise,
    asif_entity::StorAttribute::AllFlash,
];


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-stor-pure-flashblade",
    category: "stor",
    vendor: "pure-flashblade",
    object_kinds: &[asif_entity::AssetKind::Storage(asif_entity::StorageKind::Filesystem), asif_entity::AssetKind::Storage(asif_entity::StorageKind::Bucket)],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Protectable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Protect, asif_entity::KnownAction::Snapshot, asif_entity::KnownAction::SnapDiff, asif_entity::KnownAction::Pack, asif_entity::KnownAction::Unpack],
    links: &[asif_entity::RelationshipKind::HostedOn, asif_entity::RelationshipKind::ConnectedTo],
}}
