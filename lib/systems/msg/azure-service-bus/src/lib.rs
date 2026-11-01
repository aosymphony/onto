//! # product-azure-service-bus
//!
//! Vendor: Microsoft. Microsoft's enterprise messaging service — successor to MSMQ. Two primary primitives: **queues** (point-to-point) and **topic-subscriptions** (pub/sub with per-subscription filters). Tiers: Basic / Standard / Premium (the latter has dedicated capacity + JMS 2.0 + geo-DR). AMQP 1.0 wire protocol. Identity is the namespace + entity name. Auth via shared access signatures or Microsoft Entra ID.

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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Tier {
    Basic,
    #[default]
    Standard,
    Premium,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EntityKind {
    Queue,
    Topic,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub namespace: String,
    pub entity_name: String,
    pub entity_kind: EntityKind,
    pub tier: Tier,
    pub auth: Auth,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("Service Bus error: {0}")]
    Sb(String),
    #[error("auth error: {0}")]
    Auth(String),
    #[error("entity `{entity_name}` not found in namespace `{namespace}`")]
    EntityNotFound {
        namespace: String,
        entity_name: String,
    },
    #[error("Premium-only feature `{feature}` not available on tier `{tier:?}`")]
    TierFeatureUnsupported { tier: Tier, feature: String },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-msg-azure-service-bus",
    category: "msg",
    vendor: "azure-service-bus",
    object_kinds: &[iasf_entity::AssetKind::Data(iasf_entity::DataKind::Queue)],
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Extractable, iasf_entity::KnownCapability::Migratable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Extract, iasf_entity::KnownAction::Migrate],
    links: &[iasf_entity::RelationshipKind::HostedOn],
}}
