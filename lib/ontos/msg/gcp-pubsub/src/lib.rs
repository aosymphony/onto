//! # product-gcp-pubsub
//!
//! Vendor: Google Cloud. GCP's pub/sub service — globally distributed by design (no per-region binding for topics). **Topics** + **subscriptions** (pull or push). Sister: **Pub/Sub Lite** (zonal, lower-cost variant — Kafka-flavoured). Schema Registry for typed messages. Identity is the topic name + project + optional subscription. Auth via GCP service account.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Auth {
    /// Service-account key file (legacy).
    ServiceAccount { key_file: std::path::PathBuf },
    /// Application Default Credentials — picks up GKE
    /// workload identity, Cloud Run service identity, or
    /// `gcloud auth application-default` user creds.
    Adc,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Variant {
    /// Standard Pub/Sub — globally distributed.
    #[default]
    Standard,
    /// Pub/Sub Lite — zonal, lower-cost, Kafka-flavoured.
    Lite,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub topic: String,
    pub project: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subscription: Option<String>,
    pub variant: Variant,
    pub auth: Auth,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("Pub/Sub API error: {0}")]
    PubSub(String),
    #[error("auth error: {0}")]
    Auth(String),
    #[error("topic `{topic}` not found in project `{project}`")]
    TopicNotFound { project: String, topic: String },
    #[error("subscription `{subscription}` not found")]
    SubscriptionNotFound { subscription: String },
    #[error("schema-registry error: {0}")]
    SchemaRegistry(String),
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-msg-gcp-pubsub",
    category: "msg",
    vendor: "gcp-pubsub",
    object_kinds: &[fndn_asset::AssetKind::Data(fndn_asset::DataKind::Queue)],
    capabilities: &[fndn_asset::KnownCapability::Discoverable, fndn_asset::KnownCapability::Extractable, fndn_asset::KnownCapability::Migratable],
    actions: &[fndn_asset::KnownAction::Discover, fndn_asset::KnownAction::Extract, fndn_asset::KnownAction::Migrate],
    links: &[fndn_asset::RelationshipKind::HostedOn],
}}
