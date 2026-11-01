//! # product-azure-cache-for-redis
//!
//! Vendor: Microsoft (managed-service for Redis Inc. OSS
//! + Redis Enterprise). **Azure Cache for Redis** —
//! Microsoft's managed-Redis offering. Distinct from
//! on-prem [`product-redis`] — control plane is the Azure
//! Resource Manager (ARM) API.
//!
//! Tiers (matter for backup/restore / feature support):
//!   - **Basic / Standard / Premium** — Redis OSS variants
//!     (Premium adds Redis cluster mode + persistence +
//!     VNet integration).
//!   - **Enterprise / Enterprise Flash** — Redis Enterprise
//!     (Redis Inc. commercial codebase running on Azure
//!     infrastructure). Active geo-replication, Redis on
//!     Flash storage tier.
//!
//! Notable Azure Cache vocabulary:
//!   - **Resource group / subscription** — standard ARM
//!     scoping.
//!   - **Cache name** — Azure-scoped identifier.
//!   - **Hostname** — `<cache-name>.redis.cache.windows.net`
//!     (OSS) or `<cache-name>.<region>.redisenterprise.cache.azure.net`
//!     (Enterprise).
//!   - **Auth** — primary/secondary access keys (legacy);
//!     Microsoft Entra ID (formerly Azure AD) for
//!     identity-based access.
//!
//! Identity is the (cache_name + resource_group +
//! subscription) triple.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Tier {
    #[default]
    Basic,
    Standard,
    Premium,
    Enterprise,
    EnterpriseFlash,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Auth {
    /// Primary / secondary access keys (legacy).
    AccessKey { key_env: String },
    /// Microsoft Entra ID (formerly Azure AD) — identity-
    /// based access via service principal or managed
    /// identity. Token-based at connect time.
    EntraId {
        client_id: String,
        client_secret_env: String,
        tenant_id: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Cache name (Azure-scoped).
    pub cache_name: String,
    /// Azure resource group.
    pub resource_group: String,
    /// Azure subscription ID.
    pub subscription: String,
    pub tier: Tier,
    /// Hostname — `.redis.cache.windows.net` (OSS) or
    /// `.redisenterprise.cache.azure.net` (Enterprise).
    pub hostname: String,
    pub auth: Auth,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("ARM API error: {0}")]
    Arm(String),
    #[error("auth error: {0}")]
    Auth(String),
    #[error("cache `{cache_name}` not found in resource group `{resource_group}`")]
    CacheNotFound {
        resource_group: String,
        cache_name: String,
    },
    #[error("Entra ID token acquisition failed: {0}")]
    EntraId(String),
    #[error("Redis Enterprise feature `{feature}` not available on tier `{tier:?}`")]
    TierFeatureUnsupported { tier: Tier, feature: String },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-cache-azure-cache-for-redis",
    category: "cache",
    vendor: "azure-cache-for-redis",
    object_kinds: &[iasf_entity::AssetKind::Data(iasf_entity::DataKind::Database)],
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Protectable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Protect],
    links: &[iasf_entity::RelationshipKind::HostedOn],
}}
