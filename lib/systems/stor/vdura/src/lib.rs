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
    id: "ontos-stor-vdura",
    category: "stor",
    vendor: "vdura",
    object_kinds: &[fnas_asset::AssetKind::Storage(fnas_asset::StorageKind::Filesystem)],
    capabilities: &[fnas_asset::KnownCapability::Discoverable, fnas_asset::KnownCapability::Protectable],
    actions: &[fnas_asset::KnownAction::Discover, fnas_asset::KnownAction::Protect, fnas_asset::KnownAction::Snapshot, fnas_asset::KnownAction::SnapDiff, fnas_asset::KnownAction::Pack, fnas_asset::KnownAction::Unpack],
    links: &[fnas_asset::RelationshipKind::HostedOn, fnas_asset::RelationshipKind::ConnectedTo],
}}
