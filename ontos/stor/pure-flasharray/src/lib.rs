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
/// [`fndn_asset::StorAttribute`] for the vocabulary.
pub const ATTRIBUTES: &[fndn_asset::StorAttribute] = &[
    fndn_asset::StorAttribute::Block,
    fndn_asset::StorAttribute::Appliance,
    fndn_asset::StorAttribute::Enterprise,
    fndn_asset::StorAttribute::AllFlash,
];


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-stor-pure-flasharray",
    category: "stor",
    vendor: "pure-flasharray",
    object_kinds: &[fndn_asset::AssetKind::Storage(fndn_asset::StorageKind::Volume)],
    capabilities: &[fndn_asset::KnownCapability::Discoverable, fndn_asset::KnownCapability::Protectable],
    actions: &[fndn_asset::KnownAction::Discover, fndn_asset::KnownAction::Protect, fndn_asset::KnownAction::Snapshot, fndn_asset::KnownAction::SnapDiff, fndn_asset::KnownAction::Pack, fndn_asset::KnownAction::Unpack],
    links: &[fndn_asset::RelationshipKind::HostedOn, fndn_asset::RelationshipKind::ConnectedTo],
}}
