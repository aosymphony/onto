//! # product-lnx-srv-wekafs
//!
//! Vendor: WEKA (formerly WekaIO). The **WEKA Data
//! Platform** software FS — a high-performance scale-out
//! filesystem aimed at AI training, HPC, and any workload
//! that needs sub-millisecond latency at high throughput.
//! Runs on:
//!   - bare-metal commodity NVMe servers (BYO),
//!   - WEKA hardware appliances (see
//!     [`product-weka-appliance`]),
//!   - AWS / Azure / GCP / Oracle Cloud (the cloud-native
//!     deployment).
//!
//! Notable WekaFS vocabulary:
//!   - **Cluster** — the unit of management. WMS (WEKA
//!     Management Service) runs the control plane.
//!   - **Backend hosts** — server nodes that contribute
//!     NVMe drives to the cluster.
//!   - **Client hosts** — compute nodes that mount WekaFS
//!     via the WEKA client (DPDK / RDMA / userspace stack
//!     for zero-copy performance), or via NFS / SMB / S3
//!     gateways.
//!   - **Filesystems** — named WekaFS instances within the
//!     cluster. Independently quotable.
//!   - **Snapshots** — per-FS, CoW, instantaneous.
//!   - **Object tiering** — distinctive feature: WekaFS
//!     can transparently tier cold data to S3-compatible
//!     object storage (the snapshot acts as the boundary).
//!     Rehydrate-on-access.
//!   - **Encryption** — per-FS, key-rotation supported.
//!
//! Identity is the (cluster_name, mgmt_endpoint, optional
//! filesystem) triple. Operations: REST API at
//! `https://<wms>:14000` (WMS), `weka` CLI, mount via
//! `weka mount` (driver) or NFS / SMB protocol gateways.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Cluster name (matches `weka cluster info` output).
    pub cluster_name: String,
    /// WMS endpoint — typically a backend-host FQDN or a
    /// VIP. REST base: `https://<mgmt_endpoint>:14000`.
    pub mgmt_endpoint: String,
    /// Optional filesystem name. None = cluster-wide
    /// operations.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub filesystem: Option<String>,
}


pub const ATTRIBUTES: &[iasf_entity::FsAttribute] = &[
    iasf_entity::FsAttribute::Server,
    iasf_entity::FsAttribute::Distributed,
    iasf_entity::FsAttribute::Posix,
    iasf_entity::FsAttribute::PosixAcls,
    iasf_entity::FsAttribute::Xattrs,
    iasf_entity::FsAttribute::Snapshot,
    iasf_entity::FsAttribute::Encryption,
    iasf_entity::FsAttribute::Tiering,
    iasf_entity::FsAttribute::Quotas,
    iasf_entity::FsAttribute::Hpc,
    iasf_entity::FsAttribute::Ai,
    iasf_entity::FsAttribute::Lnx,
];

#[derive(Debug, Error)]
pub enum Error {
    #[error("WMS HTTP error: {0}")]
    Http(String),
    #[error("auth error (HTTP {status}): {message}")]
    Auth { status: u16, message: String },
    #[error("WMS returned HTTP {status}: {message}")]
    Server { status: u16, message: String },
    #[error("weka CLI failed ({phase}): exit={exit_code}, stderr={stderr}")]
    WekaCliFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("filesystem `{filesystem}` not found / not authorised")]
    FilesystemNotFound { filesystem: String },
    #[error("snapshot `{snapshot}` already exists on `{filesystem}`")]
    SnapshotAlreadyExists {
        filesystem: String,
        snapshot: String,
    },
    #[error("object-tier rehydrate failed for `{path}`: {message}")]
    ObjectTierRehydrate { path: String, message: String },
    #[error("backend host `{host}` offline — capacity reduced")]
    BackendHostOffline { host: String },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-fs-lnx-srv-wekafs",
    category: "fs",
    vendor: "lnx-srv-wekafs",
    object_kinds: &[iasf_entity::AssetKind::Storage(iasf_entity::StorageKind::Filesystem)],
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Protectable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Protect, iasf_entity::KnownAction::Pack, iasf_entity::KnownAction::Unpack],
    links: &[iasf_entity::RelationshipKind::HostedOn],
}}
