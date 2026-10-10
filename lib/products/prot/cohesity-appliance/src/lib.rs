//! # product-cohesity-appliance
//!
//! Cohesity DataPlatform appliance — node-based scale-out backup target chassis. Cohesity's historic primary form factor (DataPlatform / DataProtect appliances). Sister to product-cohesity (the software).
//!
//! Notable hardware vocabulary:
//!   - **Appliance model** — vendor-specific SKU (capacity
//!     class + node generation).
//!   - **Cluster size** — number of nodes when scale-out.
//!   - **Firmware** — running version of the appliance OS
//!     + backup software stack.
//!   - **Support contract** — gates entitlement to
//!     firmware updates + RMA service.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub cluster_name: String,
    pub mgmt_endpoint: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub support_contract: Option<String>,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("management HTTP error: {0}")]
    Http(String),
    #[error("auth error (HTTP {status}): {message}")]
    Auth { status: u16, message: String },
    #[error("appliance returned HTTP {status}: {message}")]
    Server { status: u16, message: String },
    #[error("node `{node}` offline / unhealthy")]
    NodeUnhealthy { node: String },
    #[error("firmware update on `{component}` failed: {message}")]
    FirmwareUpdate { component: String, message: String },
    #[error("support-contract `{contract}` expired or invalid")]
    SupportContractInvalid { contract: String },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-prot-cohesity-appliance",
    category: "prot",
    vendor: "cohesity-appliance",
    object_kinds: &[asif_entity::AssetKind::Application(asif_entity::ApplicationKind::BackupSystem)],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Protectable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Protect],
    links: &[asif_entity::RelationshipKind::HostedOn],
}}
