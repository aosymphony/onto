//! # product-gpfs-appliance
//!
//! Vendor: IBM. The **hardware appliance** facet — the
//! **IBM Storage Scale System** (formerly **Elastic
//! Storage Server / ESS**) line: pre-integrated POWER9 +
//! NVMe / NL-SAS chassis running IBM Storage Scale
//! (formerly GPFS / Spectrum Scale). Sister to
//! [`product-lnx-srv-gpfs`] (the software FS).
//!
//! Notable hardware vocabulary:
//!   - **ESS / SSS model** — 3500 / 5000 / 6000 series
//!     (NVMe-flash + hybrid-tier mixes per generation).
//!   - **POWER9 control nodes** — IBM-specific hardware
//!     hosting the GPFS NSD server processes; matters
//!     for firmware / OS updates.
//!   - **GUI / xCAT** — IBM-specific orchestration tools
//!     for deployment + lifecycle.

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
    #[error("ESS GUI HTTP error: {0}")]
    Http(String),
    #[error("auth error (HTTP {status}): {message}")]
    Auth { status: u16, message: String },
    #[error("control node `{node}` offline / unhealthy")]
    NodeUnhealthy { node: String },
    #[error("NSD server failover on `{nsd}`: {reason}")]
    NsdFailover { nsd: String, reason: String },
    #[error("firmware update on `{component}` failed: {message}")]
    FirmwareUpdate { component: String, message: String },
    #[error("support-contract `{contract}` expired or invalid")]
    SupportContractInvalid { contract: String },
    #[error("malformed config: {0}")]
    Config(String),
}

/// Storage-product characteristics — see
/// [`asif_entity::StorAttribute`] for the vocabulary.
pub const ATTRIBUTES: &[asif_entity::StorAttribute] = &[
    asif_entity::StorAttribute::File,
    asif_entity::StorAttribute::Distributed,
    asif_entity::StorAttribute::Appliance,
    asif_entity::StorAttribute::Hpc,
    asif_entity::StorAttribute::Ai,
    asif_entity::StorAttribute::Enterprise,
];


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-stor-ibm-storage-scale",
    category: "stor",
    vendor: "ibm-storage-scale",
    object_kinds: &[asif_entity::AssetKind::Storage(asif_entity::StorageKind::Filesystem)],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Protectable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Protect, asif_entity::KnownAction::Snapshot, asif_entity::KnownAction::SnapDiff, asif_entity::KnownAction::Pack, asif_entity::KnownAction::Unpack],
    links: &[asif_entity::RelationshipKind::HostedOn, asif_entity::RelationshipKind::ConnectedTo],
}}
