//! # product-lnx-srv-vdura-mp-directflow
//!
//! Vendor: VDURA (formerly Panasas). The PanFS **DirectFlow**
//! server surface — the cluster-side daemons (DirectorBlades
//! + StorageBlades) serving the proprietary parallel-object
//! DirectFlow protocol to clients running the
//! [`product-lnx-clt-vdura`] DirectFlow kernel module.
//!
//! Sister to [`product-lnx-srv-vdura-mp-smb`],
//! [`product-lnx-srv-vdura-mp-nfs`], and
//! [`product-lnx-srv-vdura-mp-s3`] — the same realm /
//! volume data is also reachable through SMB / NFS / S3
//! gateways for clients that don't run DirectFlow.
//!
//! DirectFlow is the *fast path*: clients open a file
//! through the DirectorBlade (metadata) then read/write
//! object stripes directly across StorageBlades in parallel
//! (network-RAID erasure coding rather than per-node RAID).
//! Bypasses NFS / SMB queue-depth limits — the basis for
//! PanFS's HPC throughput claims.
//!
//! Notable DirectFlow-server surface:
//!   - **DirectorBlade** — metadata server. Coordinates file
//!     opens, lock arbitration, namespace ops. One-or-more
//!     per realm.
//!   - **StorageBlade** — data server. Each blade exposes
//!     its locally-attached drives as DirectFlow objects.
//!   - **Network RAID** — cross-StorageBlade erasure coding;
//!     write durability does not depend on per-blade RAID.
//!   - **Realm Manager** — control plane on the
//!     DirectorBlade; exposes the management REST + CLI.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Realm director hostname / management endpoint.
    pub realm_director: String,
    /// Realm name (cluster-wide management domain).
    pub realm: String,
    /// Optional volume scope. None = realm-wide.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub volume: Option<String>,
}

pub const ATTRIBUTES: &[iasf_entity::FsAttribute] = &[
    iasf_entity::FsAttribute::Server,
    iasf_entity::FsAttribute::Distributed,
    iasf_entity::FsAttribute::Posix,
    iasf_entity::FsAttribute::Xattrs,
    iasf_entity::FsAttribute::Quotas,
    iasf_entity::FsAttribute::Hpc,
    iasf_entity::FsAttribute::Ai,
    iasf_entity::FsAttribute::Lnx,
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
    #[error("DirectorBlade `{blade}` offline — metadata path degraded")]
    DirectorBladeOffline { blade: String },
    #[error("StorageBlade `{blade}` offline — capacity reduced / degraded")]
    StorageBladeOffline { blade: String },
    #[error("network-RAID rebuild in progress on volume `{volume}` — extra IO load")]
    NetworkRaidRebuild { volume: String },
    #[error("DirectFlow protocol-version mismatch: cluster={cluster_version}, client={client_version}")]
    ProtocolVersionMismatch {
        cluster_version: String,
        client_version: String,
    },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-fs-lnx-srv-vdura-mp-directflow",
    category: "fs",
    vendor: "lnx-srv-vdura-mp-directflow",
    object_kinds: &[iasf_entity::AssetKind::Storage(iasf_entity::StorageKind::Filesystem)],
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Protectable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Protect, iasf_entity::KnownAction::Pack, iasf_entity::KnownAction::Unpack],
    links: &[iasf_entity::RelationshipKind::HostedOn],
}}
