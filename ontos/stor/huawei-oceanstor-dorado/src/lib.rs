//! # product-oceanstor-dorado
//!
//! Vendor: Huawei. Product-fndn crate for **OceanStor
//! Dorado** — all-flash enterprise SAN / NAS appliance line
//! (Dorado V6, Dorado 18000 / 8000 / 6000 / 5000 / 3000). Sister
//! product line to the distributed [`product-oceanstor-pacific`];
//! co-branded under "OceanStor" but a distinct hardware appliance
//! with its own DeviceManager + iBaseToken auth flow.
//!
//! Connection profile is the standard host/port/user/password
//! shape; vendor-specific knobs (`device_id`, `scope`) ride in
//! `options`.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub host: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub port: Option<u16>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    #[serde(default, skip_serializing)]
    pub password: Option<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub options: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscoveryResult {
    pub host: String,
    pub vendor: String,
    pub capabilities: Vec<DiscoveredCapability>,
    pub raw_objects: Vec<DiscoveredObject>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscoveredCapability {
    pub name: String,
    pub description: String,
    pub count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscoveredObject {
    pub object_type: String,
    pub name: String,
    pub properties: BTreeMap<String, serde_json::Value>,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("HTTP error: {0}")]
    Http(String),
    #[error("auth error (HTTP {status}): {message}")]
    Auth { status: u16, message: String },
    #[error("OceanStor Dorado returned HTTP {status}: {message}")]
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
    id: "ontos-stor-huawei-oceanstor-dorado",
    category: "stor",
    vendor: "huawei-oceanstor-dorado",
    object_kinds: &[fndn_asset::AssetKind::Storage(fndn_asset::StorageKind::Volume)],
    capabilities: &[fndn_asset::KnownCapability::Discoverable, fndn_asset::KnownCapability::Protectable],
    actions: &[fndn_asset::KnownAction::Discover, fndn_asset::KnownAction::Protect, fndn_asset::KnownAction::Snapshot, fndn_asset::KnownAction::SnapDiff, fndn_asset::KnownAction::Pack, fndn_asset::KnownAction::Unpack],
    links: &[fndn_asset::RelationshipKind::HostedOn, fndn_asset::RelationshipKind::ConnectedTo],
}}
