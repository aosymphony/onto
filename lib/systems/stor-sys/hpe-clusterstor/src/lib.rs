//! # product-hpe-lustre-appliance
//!
//! Vendor: HPE. The **hardware appliance** facet —
//! Cray ClusterStor E1000 (NVMe + HDD tiers) + the
//! HPE Lustre Storage Platform appliance line. Sister
//! to [`product-hpe-srv-lustre`] (HPE Cray ClusterStor
//! software).
//!
//! Notable hardware vocabulary:
//!   - **E1000 generation** — flash + hybrid + capacity
//!     SKUs.
//!   - **HPE Cray Slingshot** — high-perf interconnect
//!     option (when paired with an HPE Cray supercomputer);
//!     otherwise IB / 200-400 GbE.
//!   - **CSSM** orchestrates firmware + lifecycle across
//!     the appliance fleet.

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
    #[error("CSSM HTTP error: {0}")]
    Http(String),
    #[error("auth error (HTTP {status}): {message}")]
    Auth { status: u16, message: String },
    #[error("OSS / MDS node `{node}` offline / unhealthy")]
    NodeUnhealthy { node: String },
    #[error("Slingshot / IB fabric degraded: {reason}")]
    FabricDegraded { reason: String },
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
];


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-stor-hpe-clusterstor",
    category: "stor",
    vendor: "hpe-clusterstor",
    object_kinds: &[fnas_asset::AssetKind::Storage(fnas_asset::StorageKind::Filesystem)],
    capabilities: &[fnas_asset::KnownCapability::Discoverable, fnas_asset::KnownCapability::Protectable],
    actions: &[fnas_asset::KnownAction::Discover, fnas_asset::KnownAction::Protect, fnas_asset::KnownAction::Snapshot, fnas_asset::KnownAction::SnapDiff, fnas_asset::KnownAction::Pack, fnas_asset::KnownAction::Unpack],
    links: &[fnas_asset::RelationshipKind::HostedOn, fnas_asset::RelationshipKind::ConnectedTo],
}}
