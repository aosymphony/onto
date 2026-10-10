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
/// [`asif_entity::StorAttribute`] for the vocabulary. InfiniBox serves
/// both block and file from one array.
pub const ATTRIBUTES: &[asif_entity::StorAttribute] = &[
    asif_entity::StorAttribute::Block,
    asif_entity::StorAttribute::File,
    asif_entity::StorAttribute::Appliance,
    asif_entity::StorAttribute::Enterprise,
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
        assert!(ATTRIBUTES.contains(&asif_entity::StorAttribute::Block));
        assert!(ATTRIBUTES.contains(&asif_entity::StorAttribute::File));
    }
}

// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-stor-lenovo-infinibox",
    category: "stor",
    vendor: "lenovo-infinibox",
    object_kinds: &[asif_entity::AssetKind::Storage(asif_entity::StorageKind::Volume)],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Protectable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Protect, asif_entity::KnownAction::Snapshot, asif_entity::KnownAction::Pack, asif_entity::KnownAction::Unpack],
    links: &[asif_entity::RelationshipKind::HostedOn, asif_entity::RelationshipKind::ConnectedTo],
}}
