//! # product-srv-onefs-mp-smb
//!
//! Vendor: Dell Technologies (originally Isilon Systems
//! 2001 → EMC 2010 → Dell EMC 2016 → Dell Technologies
//! 2021). The hardware appliance line was rebranded
//! **Dell PowerScale** in 2020; the OS keeps its original
//! name **OneFS**. This crate scopes specifically to OneFS's
//! **SMB server** surface — sister to
//! [`product-srv-onefs-mp-nfs`] (NFS surface). Future siblings
//! may include `onefs-srv-s3`, `onefs-srv-hdfs`,
//! `onefs-srv-ftp`.
//!
//! Scale-out NAS that presents a single namespace across
//! 3+ nodes (current min 3 for clustered redundancy).
//! Default access via SMB / NFS / S3 / HDFS / FTP — OneFS
//! is the multi-protocol arbitrator.
//!
//! Notable SMB-server surface on OneFS:
//!   - **SMB shares** — defined per access zone, with
//!     per-share permissions (Run-as-Root, Continuous
//!     Availability, Allow Variable Expansion, …).
//!   - **SMB protocol versions** — OneFS supports SMB1
//!     (deprecated; off by default in current releases),
//!     SMB2, SMB3 + SMB3.1.1 (encryption, multichannel).
//!   - **NTFS-style ACL surface** — OneFS stores ACLs in a
//!     unified format and presents NT-ACLs to SMB clients +
//!     POSIX ACLs to NFS clients, with vendor-specific
//!     translation rules.
//!   - **Auth providers** — Active Directory, LDAP, NIS,
//!     File Provider; the access-zone-scoped auth provider
//!     stack drives the visible UID/GID mapping for SMB.
//!
//! Notable OneFS vocabulary:
//!   - **Cluster** — the unit of management (one OneFS
//!     install spans all nodes). Identified by cluster name
//!     + cluster GUID.
//!   - **Access zones** — multi-tenant namespace partitions
//!     within a single cluster.
//!   - **SmartPools** — node-pool tiering (F-series flash,
//!     H-series hybrid, A-series archive).
//!   - **SnapshotIQ** — CoW snapshots with sched + retention
//!     policy. Per-directory granularity.
//!   - **SyncIQ** — async block-diff replication to a peer
//!     OneFS cluster.
//!   - **CloudPools** — tier-out to S3 / Azure Blob / GCS.
//!
//! Identity is the (cluster_name, mgmt_endpoint, optional
//! access_zone) triple. Operations use the PAPI REST API at
//! `https://<cluster>:8080/platform/...` (preferred for
//! automation) or `isi` SSH-CLI (legacy / interactive).

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum AccessPath {
    /// PAPI REST at `https://<cluster>:8080/platform/...`.
    /// Preferred for automation; full feature coverage.
    #[default]
    Papi,
    /// `isi` SSH-CLI on a cluster node. Legacy / interactive
    /// usage; backup tooling can fall back to this when PAPI
    /// access isn't available.
    IsiCli,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Cluster name (matches `isi cluster identity view`).
    pub cluster_name: String,
    /// Management endpoint — typically a SmartConnect VIP or
    /// a node FQDN. For PAPI: `https://<host>:8080`.
    pub mgmt_endpoint: String,
    /// Optional access zone scope. None = the System zone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub access_zone: Option<String>,
    /// SMB share names within the access zone. Empty = all
    /// SMB shares visible in the zone.
    #[serde(default)]
    pub smb_shares: Vec<String>,
    /// Wire access path for the OneFS *control* plane (PAPI
    /// vs `isi` SSH-CLI). Independent of the SMB data path.
    #[serde(default)]
    pub access: AccessPath,
}


pub const ATTRIBUTES: &[asif_entity::FsAttribute] = &[
    asif_entity::FsAttribute::Server,
    asif_entity::FsAttribute::Distributed,
    asif_entity::FsAttribute::Posix,
    asif_entity::FsAttribute::NtAcls,
    asif_entity::FsAttribute::Xattrs,
    asif_entity::FsAttribute::Snapshot,
    asif_entity::FsAttribute::Replication,
    asif_entity::FsAttribute::Compression,
    asif_entity::FsAttribute::Deduplication,
    asif_entity::FsAttribute::Encryption,
    asif_entity::FsAttribute::Quotas,
    asif_entity::FsAttribute::Enterprise,
    asif_entity::FsAttribute::Lnx,
];

#[derive(Debug, Error)]
pub enum Error {
    #[error("PAPI HTTP error: {0}")]
    Http(String),
    #[error("PAPI auth error (HTTP {status}): {message}")]
    Auth { status: u16, message: String },
    #[error("OneFS PAPI returned HTTP {status}: {message}")]
    Server { status: u16, message: String },
    #[error("isi CLI failed ({phase}): exit={exit_code}, stderr={stderr}")]
    IsiCliFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("SnapshotIQ snapshot `{snapshot}` already exists on `{path}`")]
    SnapshotAlreadyExists { path: String, snapshot: String },
    #[error("SyncIQ policy `{policy}` not found")]
    SyncIqPolicyNotFound { policy: String },
    #[error("access zone `{zone}` does not exist on `{cluster_name}`")]
    AccessZoneNotFound { cluster_name: String, zone: String },
    #[error("SMB share `{share}` does not exist in access zone `{zone}`")]
    SmbShareNotFound { zone: String, share: String },
    #[error("SMB dialect negotiation failed for share `{share}`: {message}")]
    SmbDialect { share: String, message: String },
    #[error("AD / LDAP auth provider unavailable for zone `{zone}`: {message}")]
    AuthProviderDown { zone: String, message: String },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-fs-srv-onefs-mp-smb",
    category: "fs",
    vendor: "srv-onefs-mp-smb",
    object_kinds: &[asif_entity::AssetKind::Storage(asif_entity::StorageKind::Filesystem)],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Protectable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Protect, asif_entity::KnownAction::Pack, asif_entity::KnownAction::Unpack],
    links: &[asif_entity::RelationshipKind::HostedOn],
}}
