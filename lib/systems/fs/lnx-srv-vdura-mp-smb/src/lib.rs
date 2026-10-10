//! # product-lnx-srv-vdura-mp-smb
//!
//! Vendor: VDURA (formerly **Panasas**, rebranded 2024).
//! HPC + AI parallel storage with PanFS — the proprietary
//! filesystem behind their ActiveStor / VDURA Data Platform
//! appliances. Common in academic / national-lab HPC and
//! enterprise AI training rigs.
//!
//! Notable VDURA / PanFS vocabulary:
//!   - **Realm** — cluster-wide management domain (each
//!     realm has a director, storage nodes, optional
//!     metadata-services nodes).
//!   - **Volumes** — namespace partitions within a realm;
//!     analogous to GPFS filesets / Lustre fsnames.
//!   - **DirectFlow client** — kernel module on the compute
//!     side that talks the proprietary PanFS protocol
//!     (parallel object access, bypasses NFS/SMB for
//!     performance).
//!   - **NFS / SMB gateways** — also exposed as standard
//!     POSIX shares via the appliance-hosted gateways.
//!   - **Network RAID** — cross-node erasure coding (rather
//!     than per-node RAID); the basis for VDURA's resilience
//!     story.
//!
//! Identity is the (realm, optional volume) pair.
//! Operations use the realm director's CLI (`pan_*`
//! commands on the appliance) or the management REST /
//! GUI surface.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Realm director hostname / management endpoint.
    pub realm_director: String,
    /// Realm name (cluster-wide management domain).
    pub realm: String,
    /// Optional volume name. None = realm-wide operations.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub volume: Option<String>,
}


pub const ATTRIBUTES: &[asif_entity::FsAttribute] = &[
    asif_entity::FsAttribute::Server,
    asif_entity::FsAttribute::Distributed,
    asif_entity::FsAttribute::Posix,
    asif_entity::FsAttribute::Xattrs,
    asif_entity::FsAttribute::Quotas,
    asif_entity::FsAttribute::Hpc,
    asif_entity::FsAttribute::Ai,
    asif_entity::FsAttribute::Lnx,
];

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
    #[error("realm `{realm}` not found / not authorised")]
    RealmNotFound { realm: String },
    #[error("volume `{volume}` not found in realm `{realm}`")]
    VolumeNotFound { realm: String, volume: String },
    #[error("storage node `{node}` offline — backup may be incomplete")]
    StorageNodeOffline { node: String },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-fs-lnx-srv-vdura-mp-smb",
    category: "fs",
    vendor: "lnx-srv-vdura-mp-smb",
    object_kinds: &[asif_entity::AssetKind::Storage(asif_entity::StorageKind::Filesystem)],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Protectable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Protect, asif_entity::KnownAction::Pack, asif_entity::KnownAction::Unpack],
    links: &[asif_entity::RelationshipKind::HostedOn],
}}
