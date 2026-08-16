//! # product-infinibox
//!
//! Vendor: Lenovo (OEM of Infinidat InfiniBox). Product-fndn crate for
//! **InfiniBox** — the high-end block + file array, driven through the
//! InfiniBox REST API (`/api/rest/...`).
//!
//! Listed under the Lenovo badge because that is how it reaches this
//! estate; the platform is Infinidat's.
//!
//! Connection profile is the standard host/port/user/password shape;
//! vendor-specific knobs (pool filters, the session token) ride in
//! `options`.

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
    #[error("InfiniBox returned HTTP {status}: {message}")]
    Server { status: u16, message: String },
    #[error("JSON parse error at {endpoint}: {message}")]
    JsonParse { endpoint: String, message: String },
    #[error("malformed config: {0}")]
    Config(String),
}

/// Storage-product characteristics — see
/// [`fnas_asset::StorAttribute`] for the vocabulary. InfiniBox serves
/// both block and file from one array.
pub const ATTRIBUTES: &[fnas_asset::StorAttribute] = &[
    fnas_asset::StorAttribute::Block,
    fnas_asset::StorAttribute::File,
    fnas_asset::StorAttribute::Appliance,
    fnas_asset::StorAttribute::Enterprise,
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_never_serializes_the_password() {
        let c = Config {
            host: "ibox1.example".into(),
            password: Some("hunter2".into()),
            ..Default::default()
        };
        let j = serde_json::to_string(&c).unwrap();
        assert!(!j.contains("hunter2"), "{j}");
    }

    #[test]
    fn attributes_cover_both_access_models() {
        assert!(ATTRIBUTES.contains(&fnas_asset::StorAttribute::Block));
        assert!(ATTRIBUTES.contains(&fnas_asset::StorAttribute::File));
    }
}

// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-stor-lenovo-infinibox",
    category: "stor",
    vendor: "lenovo-infinibox",
    object_kinds: &[fnas_asset::AssetKind::Storage(fnas_asset::StorageKind::Volume)],
    capabilities: &[fnas_asset::KnownCapability::Discoverable, fnas_asset::KnownCapability::Protectable],
    actions: &[fnas_asset::KnownAction::Discover, fnas_asset::KnownAction::Protect, fnas_asset::KnownAction::Snapshot, fnas_asset::KnownAction::Pack, fnas_asset::KnownAction::Unpack],
    links: &[fnas_asset::RelationshipKind::HostedOn, fnas_asset::RelationshipKind::ConnectedTo],
}}
