//! # product-lnx-srv-beegfs
//!
//! Vendor: ThinkParQ (commercial sponsor, since the 2014
//! spin-out from Fraunhofer ITWM where BeeGFS was originally
//! developed as FhGFS in 2005). Licensed dual: open-source
//! community edition + commercial enterprise edition with
//! support, on-call, and additional features (mirroring
//! buddy groups, quotas, Hadoop integration).
//!
//! Sister to [`product-lnx-srv-lustre`] in role (HPC parallel
//! filesystem) but architecturally simpler — designed for
//! easier deployment and operation than Lustre with
//! comparable performance for many workloads. Common in
//! mid-size HPC clusters and AI training rigs.
//!
//! Architectural primitives:
//!   - **Management service** (`beegfs-mgmtd`) — cluster
//!     config + service registry.
//!   - **Metadata service** (`beegfs-meta`) hosting metadata
//!     targets — directory hierarchy + per-file metadata,
//!     distributed across many MDS nodes.
//!   - **Storage service** (`beegfs-storage`) hosting
//!     storage targets (chunk files on local FS, typically
//!     XFS or ext4).
//!   - **Client** — kernel module + userspace helper.
//!   - **Mirror buddy groups** (enterprise) — synchronous
//!     pair-wise replication for HA.
//!
//! Identity is the (mgmtd_host, optional cluster_id) pair —
//! BeeGFS clusters are typically single-namespace, so the
//! mgmtd_host suffices for most operations. Ops use
//! `beegfs-ctl` (control), `beegfs-net` (network status),
//! `beegfs-df` (capacity), `beegfs-fsck` (consistency).

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// `beegfs-mgmtd` host (cluster's management daemon).
    /// Required for `beegfs-ctl` to attach.
    pub mgmtd_host: String,
    /// Optional cluster id when one mgmtd serves multiple
    /// logical clusters. None = the default cluster.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cluster_id: Option<String>,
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
    #[error("beegfs-ctl failed ({phase}): exit={exit_code}, stderr={stderr}")]
    BeegfsCtlFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("beegfs-fsck failed ({phase}): exit={exit_code}, stderr={stderr}")]
    BeegfsFsckFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("mgmtd `{mgmtd_host}` unreachable")]
    MgmtdUnreachable { mgmtd_host: String },
    #[error("storage target `{target}` offline — backup may be incomplete")]
    StorageTargetOffline { target: String },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-fs-lnx-srv-beegfs",
    category: "fs",
    vendor: "lnx-srv-beegfs",
    object_kinds: &[asif_entity::AssetKind::Storage(asif_entity::StorageKind::Filesystem)],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Protectable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Protect, asif_entity::KnownAction::Pack, asif_entity::KnownAction::Unpack],
    links: &[asif_entity::RelationshipKind::HostedOn],
}}
