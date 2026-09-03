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
/// [`iasf_entity::StorAttribute`] for the vocabulary.
pub const ATTRIBUTES: &[iasf_entity::StorAttribute] = &[
    iasf_entity::StorAttribute::Block,
    iasf_entity::StorAttribute::Appliance,
    iasf_entity::StorAttribute::Enterprise,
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
        assert!(ATTRIBUTES.contains(&iasf_entity::StorAttribute::Block));
        assert!(
            !ATTRIBUTES.contains(&iasf_entity::StorAttribute::File),
            "VSP is the block line; HNAS is the file one"
        );
    }
}

// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-stor-hitachi-vsp",
    category: "stor",
    vendor: "hitachi-vsp",
    object_kinds: &[iasf_entity::AssetKind::Storage(iasf_entity::StorageKind::Volume)],
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Protectable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Protect, iasf_entity::KnownAction::Snapshot, iasf_entity::KnownAction::Pack, iasf_entity::KnownAction::Unpack],
    links: &[iasf_entity::RelationshipKind::HostedOn, iasf_entity::RelationshipKind::ConnectedTo],
}}
