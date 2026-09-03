//! # product-lnx-vxcfs
//!
//! Vendor: Veritas (now Cohesity, post-2024 acquisition).
//! **Veritas Cluster File System** (VxCFS / CFS) — the
//! shared-disk cluster extension of [`product-lnx-vxfs`]
//! shipped as part of the **Veritas InfoScale** stack.
//! Peer-cluster: every node mounts the same VxFS on the
//! same shared disk group simultaneously, with cluster-wide
//! coherent locking. There is no client/server split — each
//! node runs the same `vxfs` kernel module + GAB (Group
//! Atomic Broadcast) + LLT (Low Latency Transport) cluster
//! transports.
//!
//! Notable VxCFS vocabulary on top of plain VxFS:
//!   - **CVM (Cluster Volume Manager)** — the shared-disk
//!     equivalent of VxVM; presents a cluster-shared disk
//!     group rather than per-node-imported.
//!   - **Primary node** — the cluster member currently
//!     coordinating metadata for a given filesystem; can
//!     fail over to a secondary on node failure (`fsclustadm`
//!     reports + reconfigures).
//!   - **GAB / LLT** — the cluster's atomic-broadcast +
//!     transport layers, configured via `gabconfig` /
//!     `lltconfig`.
//!   - **VCS (Veritas Cluster Server)** — the orchestration
//!     layer that brings CFS up; backup tooling that wants to
//!     pause / resume IO needs to coordinate with the VCS
//!     service group, not just the kernel module.
//!
//! Identity is the (cluster_name, vxvm_diskgroup, vxvm_volume,
//! mountpoint) quadruple — same as VxFS plus the cluster
//! scope. Operations: `fsclustadm`, `cfsmntadm`, `cfsdgadm`
//! plus the shared VxFS / CVM commands.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// VCS / CFS cluster name (matches `lltstat -nvv` head).
    pub cluster_name: String,
    /// Shared CVM disk group (matches `vxprint -g <dg>`).
    pub vxvm_diskgroup: String,
    /// CVM volume within the shared disk group.
    pub vxvm_volume: String,
    /// Where VxCFS is mounted on every cluster member.
    pub mountpoint: PathBuf,
}

pub const ATTRIBUTES: &[iasf_entity::FsAttribute] = &[
    iasf_entity::FsAttribute::Clustered,
    iasf_entity::FsAttribute::Posix,
    iasf_entity::FsAttribute::PosixAcls,
    iasf_entity::FsAttribute::NtAcls,
    iasf_entity::FsAttribute::Xattrs,
    iasf_entity::FsAttribute::Snapshot,
    iasf_entity::FsAttribute::Compression,
    iasf_entity::FsAttribute::Quotas,
    iasf_entity::FsAttribute::Enterprise,
    iasf_entity::FsAttribute::Lnx,
];

#[derive(Debug, Error)]
pub enum Error {
    #[error("fsclustadm failed ({phase}): exit={exit_code}, stderr={stderr}")]
    FsclustadmFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("cfsmntadm failed ({phase}): exit={exit_code}, stderr={stderr}")]
    CfsmntadmFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("cluster `{cluster_name}` not formed (LLT / GAB down)")]
    ClusterNotFormed { cluster_name: String },
    #[error("CVM disk group `{diskgroup}` not shared / not imported on all members")]
    DiskgroupNotShared { diskgroup: String },
    #[error("primary node failover in progress on `{mountpoint}` — IO temporarily paused")]
    PrimaryFailover { mountpoint: PathBuf },
    #[error("VCS service group for CFS mount unavailable: {0}")]
    VcsServiceGroup(String),
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-fs-lnx-vxcfs",
    category: "fs",
    vendor: "lnx-vxcfs",
    object_kinds: &[iasf_entity::AssetKind::Storage(iasf_entity::StorageKind::Filesystem)],
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Protectable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Protect, iasf_entity::KnownAction::Pack, iasf_entity::KnownAction::Unpack],
    links: &[iasf_entity::RelationshipKind::HostedOn],
}}
