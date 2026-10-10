//! # product-vdura-appliance
//!
//! Vendor: VDURA (formerly Panasas, rebranded 2024). The
//! **hardware appliance** facet of the VDURA Data
//! Platform — director nodes + storage nodes shipped as
//! turnkey HPC / AI parallel storage. Sister product to
//! [`product-lnx-srv-vdura-mp-smb`] (PanFS software FS that runs on
//! this appliance).
//!
//! Notable hardware vocabulary:
//!   - **Director nodes** — host the realm management +
//!     metadata services. Typically deployed in pairs for
//!     HA.
//!   - **Storage nodes** — host the actual data; serve
//!     parallel object access to DirectFlow clients +
//!     proxy NFS / SMB through gateway services.
//!   - **Network RAID** — cross-storage-node erasure
//!     coding (rather than per-node RAID) — the basis for
//!     VDURA's resilience story. Configurable widths.
//!   - **PanFS version** — the running OS / FS version on
//!     the appliance.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Realm director hostname / management endpoint.
    pub realm_director: String,
    /// Realm name (cluster-wide management domain).
    pub realm: String,
    /// Optional support-contract identifier for asset /
    /// lifecycle audit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub support_contract: Option<String>,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("director CLI failed ({phase}): exit={exit_code}, stderr={stderr}")]
    DirectorCliFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("realm director `{realm_director}` unreachable")]
    DirectorUnreachable { realm_director: String },
    #[error("storage node `{node}` offline / unhealthy")]
    StorageNodeUnhealthy { node: String },
    #[error("Network RAID rebuild on `{node}` failed: {message}")]
    NetworkRaidRebuild { node: String, message: String },
    #[error("PanFS version mismatch across realm: {detail}")]
    VersionMismatch { detail: String },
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
    id: "ontos-stor-vdura",
    category: "stor",
    vendor: "vdura",
    object_kinds: &[asif_entity::AssetKind::Storage(asif_entity::StorageKind::Filesystem)],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Protectable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Protect, asif_entity::KnownAction::Snapshot, asif_entity::KnownAction::SnapDiff, asif_entity::KnownAction::Pack, asif_entity::KnownAction::Unpack],
    links: &[asif_entity::RelationshipKind::HostedOn, asif_entity::RelationshipKind::ConnectedTo],
}}
