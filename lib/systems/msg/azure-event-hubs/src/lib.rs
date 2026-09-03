//! # product-azure-event-hubs
//!
//! Vendor: Microsoft. Big-data event ingestion at scale — millions of events/sec. **Partitions** within an event hub (Kafka-equivalent). **Capture** automatically lands events to Blob / Data Lake. **Kafka surface** — wire-compatible with Kafka producers/consumers since 2018. Identity is the namespace + event-hub name + optional consumer group. Auth via SAS or Microsoft Entra ID.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Auth {
    /// Shared Access Signature (SAS) — legacy / scoped token.
    Sas { sas_token_env: String },
    /// Microsoft Entra ID (formerly Azure AD) service
    /// principal — production standard.
    EntraId {
        client_id: String,
        client_secret_env: String,
        tenant_id: String,
    },
    /// Managed identity (system-assigned or user-assigned).
    ManagedIdentity {
        client_id: Option<String>,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub namespace: String,
    pub event_hub: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub consumer_group: Option<String>,
    pub auth: Auth,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("Event Hubs error: {0}")]
    EventHubs(String),
    #[error("auth error: {0}")]
    Auth(String),
    #[error("event hub `{event_hub}` not found in namespace `{namespace}`")]
    EventHubNotFound {
        namespace: String,
        event_hub: String,
    },
    #[error("partition `{partition}` ownership lost")]
    PartitionOwnershipLost { partition: String },
    #[error("Capture target unreachable: {0}")]
    CaptureTarget(String),
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-msg-azure-event-hubs",
    category: "msg",
    vendor: "azure-event-hubs",
    object_kinds: &[iasf_entity::AssetKind::Data(iasf_entity::DataKind::Queue)],
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Extractable, iasf_entity::KnownCapability::Migratable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Extract, iasf_entity::KnownAction::Migrate],
    links: &[iasf_entity::RelationshipKind::HostedOn],
}}
