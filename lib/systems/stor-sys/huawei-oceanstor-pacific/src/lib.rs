//! # product-oceanstor-pacific
//!
//! Vendor: Huawei. Product-fndn crate for **OceanStor
//! Pacific** — distributed scale-out storage (file / object /
//! HDFS / block) running on Huawei's distributed software stack.
//! Distinct product line from the all-flash [`product-oceanstor-dorado`];
//! co-branded under "OceanStor" but with a different access surface
//! (DeviceManager REST + DPC client + S3 / HDFS endpoints).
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
    #[error("OceanStor Pacific returned HTTP {status}: {message}")]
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
    iasf_entity::StorAttribute::Distributed,
    iasf_entity::StorAttribute::Appliance,
    iasf_entity::StorAttribute::Enterprise,
    iasf_entity::StorAttribute::Hpc,
];


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-stor-huawei-oceanstor-pacific",
    category: "stor",
    vendor: "huawei-oceanstor-pacific",
    object_kinds: &[iasf_entity::AssetKind::Storage(iasf_entity::StorageKind::Volume), iasf_entity::AssetKind::Storage(iasf_entity::StorageKind::Filesystem), iasf_entity::AssetKind::Storage(iasf_entity::StorageKind::Bucket)],
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Protectable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Protect, iasf_entity::KnownAction::Snapshot, iasf_entity::KnownAction::SnapDiff, iasf_entity::KnownAction::Pack, iasf_entity::KnownAction::Unpack],
    links: &[iasf_entity::RelationshipKind::HostedOn, iasf_entity::RelationshipKind::ConnectedTo],
}}
