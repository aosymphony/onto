//! # product-azure-blob
//!
//! Vendor: Microsoft. Product-fndn crate for **Azure Blob
//! Storage**. The discoverer shells out to `az storage container
//! list`; SAS tokens are scoped to the storage account (`account`).
//!
//! Note on auth: we keep `sas_token: Option<String>` as a vendor-
//! native field rather than mapping onto `HttpServiceAuth` because
//! Azure SAS tokens are URL query strings, not HTTP Authorization
//! headers — the `HttpServiceAuth::Bearer` shape would mislead.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub account: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sas_token: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub container: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Container {
    pub name: String,
    pub access_level: String,
    pub lease_state: String,
    pub blob_count: usize,
    pub total_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscoveryResult {
    pub account: String,
    pub containers: Vec<Container>,
    pub errors: Vec<String>,
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-objstor-azure-blob",
    category: "objstor",
    vendor: "azure-blob",
    object_kinds: &[asif_entity::AssetKind::Storage(asif_entity::StorageKind::Bucket)],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Protectable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Protect, asif_entity::KnownAction::Pack, asif_entity::KnownAction::Unpack],
    links: &[asif_entity::RelationshipKind::HostedOn],
}}
