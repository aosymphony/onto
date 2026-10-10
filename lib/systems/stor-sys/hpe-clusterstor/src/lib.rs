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
/// [`asif_entity::StorAttribute`] for the vocabulary.
pub const ATTRIBUTES: &[asif_entity::StorAttribute] = &[
    asif_entity::StorAttribute::File,
    asif_entity::StorAttribute::Distributed,
    asif_entity::StorAttribute::Appliance,
    asif_entity::StorAttribute::Hpc,
    asif_entity::StorAttribute::Ai,
];


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-stor-hpe-clusterstor",
    category: "stor",
    vendor: "hpe-clusterstor",
    object_kinds: &[asif_entity::AssetKind::Storage(asif_entity::StorageKind::Filesystem)],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Protectable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Protect, asif_entity::KnownAction::Snapshot, asif_entity::KnownAction::SnapDiff, asif_entity::KnownAction::Pack, asif_entity::KnownAction::Unpack],
    links: &[asif_entity::RelationshipKind::HostedOn, asif_entity::RelationshipKind::ConnectedTo],
}}
