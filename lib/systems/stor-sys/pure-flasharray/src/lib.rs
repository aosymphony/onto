//! # product-flasharray
//!
//! Vendor: Pure Storage Inc. Product-fndn crate for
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
/// [`iasf_entity::StorAttribute`] for the vocabulary.
pub const ATTRIBUTES: &[iasf_entity::StorAttribute] = &[
    iasf_entity::StorAttribute::Block,
    iasf_entity::StorAttribute::Appliance,
    iasf_entity::StorAttribute::Enterprise,
    iasf_entity::StorAttribute::AllFlash,
];


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-stor-pure-flasharray",
    category: "stor",
    vendor: "pure-flasharray",
    object_kinds: &[iasf_entity::AssetKind::Storage(iasf_entity::StorageKind::Volume)],
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Protectable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Protect, iasf_entity::KnownAction::Snapshot, iasf_entity::KnownAction::Pack, iasf_entity::KnownAction::Unpack],
    links: &[iasf_entity::RelationshipKind::HostedOn, iasf_entity::RelationshipKind::ConnectedTo],
}}
