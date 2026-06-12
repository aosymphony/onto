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
/// [`fndn_asset::StorAttribute`] for the vocabulary.
pub const ATTRIBUTES: &[fndn_asset::StorAttribute] = &[
    fndn_asset::StorAttribute::File,
    fndn_asset::StorAttribute::Distributed,
    fndn_asset::StorAttribute::Appliance,
    fndn_asset::StorAttribute::Hpc,
    fndn_asset::StorAttribute::Ai,
    fndn_asset::StorAttribute::Enterprise,
];


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-stor-ibm-storage-scale",
    category: "stor",
    vendor: "ibm-storage-scale",
    object_kinds: &[fndn_asset::AssetKind::Storage(fndn_asset::StorageKind::Filesystem)],
    capabilities: &[fndn_asset::KnownCapability::Discoverable, fndn_asset::KnownCapability::Protectable],
    actions: &[fndn_asset::KnownAction::Discover, fndn_asset::KnownAction::Protect, fndn_asset::KnownAction::Snapshot, fndn_asset::KnownAction::SnapDiff, fndn_asset::KnownAction::Pack, fndn_asset::KnownAction::Unpack],
    links: &[fndn_asset::RelationshipKind::HostedOn, fndn_asset::RelationshipKind::ConnectedTo],
}}
