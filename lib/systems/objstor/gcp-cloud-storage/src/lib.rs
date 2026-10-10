//! # product-gcp-cloud-storage
//!
//! Vendor: Google. Product-fndn crate for **Google Cloud
//! Storage (GCS)**. The discoverer shells out to `gcloud storage
//! buckets list`; auth comes from the active gcloud profile or
//! `GOOGLE_APPLICATION_CREDENTIALS`.
//!
//! Note on auth: GCS auth is a service-account JSON file path or
//! ambient gcloud config — neither maps cleanly onto
//! `HttpServiceAuth`. We keep `project` as the canonical Config
//! field; credential resolution is the caller's responsibility.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub project: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bucket: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Bucket {
    pub name: String,
    pub location: String,
    pub storage_class: String,
    pub versioning: bool,
    pub lifecycle_rules: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscoveryResult {
    pub project: String,
    pub buckets: Vec<Bucket>,
    pub errors: Vec<String>,
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-objstor-gcp-cloud-storage",
    category: "objstor",
    vendor: "gcp-cloud-storage",
    object_kinds: &[asif_entity::AssetKind::Storage(asif_entity::StorageKind::Bucket)],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Protectable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Protect, asif_entity::KnownAction::Pack, asif_entity::KnownAction::Unpack],
    links: &[asif_entity::RelationshipKind::HostedOn],
}}
