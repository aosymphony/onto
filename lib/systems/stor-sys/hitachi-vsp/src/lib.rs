//! # product-vsp
//!
//! Vendor: Hitachi Vantara. Product-fndn crate for **Virtual Storage
//! Platform** (VSP 5000 / E / F / G series) — the enterprise BLOCK
//! array line, driven through the Configuration Manager REST API.
//!
//! Sister to [`ontos_stor_sys_hitachi_hnas`], which is the FILE
//! (HNAS / BlueArc) line: same vendor, different product and a
//! different management API, so they are separate vocabularies rather
//! than one "Hitachi" entry.
//!
//! Connection profile is the standard host/port/user/password shape;
//! vendor-specific knobs (`storage_device_id`, the session token)
//! ride in `options`.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use thiserror::Error;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Config {
    pub host: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub port: Option<u16>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    /// Never serialized back out — a discovered config must not leak
    /// the credential it was built with.
    #[serde(default, skip_serializing)]
    pub password: Option<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub options: BTreeMap<String, String>,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("HTTP error: {0}")]
    Http(String),
    #[error("auth error (HTTP {status}): {message}")]
    Auth { status: u16, message: String },
    #[error("VSP returned HTTP {status}: {message}")]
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
    fnas_asset::StorAttribute::Appliance,
    fnas_asset::StorAttribute::Enterprise,
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_never_serializes_the_password() {
        let c = Config {
            host: "vsp1.example".into(),
            username: Some("ao".into()),
            password: Some("hunter2".into()),
            ..Default::default()
        };
        let j = serde_json::to_string(&c).unwrap();
        assert!(!j.contains("hunter2"), "{j}");
        assert!(j.contains("vsp1.example"));
    }

    #[test]
    fn attributes_say_block_not_file() {
        assert!(ATTRIBUTES.contains(&fnas_asset::StorAttribute::Block));
        assert!(
            !ATTRIBUTES.contains(&fnas_asset::StorAttribute::File),
            "VSP is the block line; HNAS is the file one"
        );
    }
}

// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-stor-hitachi-vsp",
    category: "stor",
    vendor: "hitachi-vsp",
    object_kinds: &[fnas_asset::AssetKind::Storage(fnas_asset::StorageKind::Volume)],
    capabilities: &[fnas_asset::KnownCapability::Discoverable, fnas_asset::KnownCapability::Protectable],
    actions: &[fnas_asset::KnownAction::Discover, fnas_asset::KnownAction::Protect, fnas_asset::KnownAction::Snapshot, fnas_asset::KnownAction::Pack, fnas_asset::KnownAction::Unpack],
    links: &[fnas_asset::RelationshipKind::HostedOn, fnas_asset::RelationshipKind::ConnectedTo],
}}
