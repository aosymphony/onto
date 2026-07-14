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
/// [`fnas_asset::StorAttribute`] for the vocabulary.
pub const ATTRIBUTES: &[fnas_asset::StorAttribute] = &[
    fnas_asset::StorAttribute::File,
    fnas_asset::StorAttribute::Distributed,
    fnas_asset::StorAttribute::Appliance,
    fnas_asset::StorAttribute::Hpc,
    fnas_asset::StorAttribute::Ai,
    fnas_asset::StorAttribute::Enterprise,
];


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-stor-ibm-storage-scale",
    category: "stor",
    vendor: "ibm-storage-scale",
    object_kinds: &[fnas_asset::AssetKind::Storage(fnas_asset::StorageKind::Filesystem)],
    capabilities: &[fnas_asset::KnownCapability::Discoverable, fnas_asset::KnownCapability::Protectable],
    actions: &[fnas_asset::KnownAction::Discover, fnas_asset::KnownAction::Protect, fnas_asset::KnownAction::Snapshot, fnas_asset::KnownAction::SnapDiff, fnas_asset::KnownAction::Pack, fnas_asset::KnownAction::Unpack],
    links: &[fnas_asset::RelationshipKind::HostedOn, fnas_asset::RelationshipKind::ConnectedTo],
}}
