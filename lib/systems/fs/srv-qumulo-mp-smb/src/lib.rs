//! # product-srv-qumulo-mp-smb
//!
//! Vendor: Qumulo Inc. **Qumulo Core** scale-out NAS — this
//! crate scopes specifically to Qumulo's **SMB-server**
//! surface. Sister to [`product-srv-qumulo-mp-nfs`] +
//! [`product-srv-qumulo-mp-s3`] (NFS + S3 surfaces against
//! the *same data*, arbitrated by Qumulo's unified ACL
//! engine).
//!
//! ## The `-mp-` infix
//!
//! `mp` = **multiprotocol**. Distinguishes Qumulo's SMB
//! surface (which serves the same files NFS + S3 also see,
//! with cross-protocol ACL semantics) from a single-protocol
//! SMB server (e.g. standalone Samba / `lnx-srv-smb`). The
//! infix matters to backup tooling that needs to coordinate
//! snapshots / quiesce across all three protocols
//! simultaneously.
//!
//! Notable Qumulo vocabulary:
//!   - **Cluster** — the unit of management; multi-node
//!     scale-out with a single namespace.
//!   - **Real-time analytics** — Qumulo's distinctive
//!     feature: instantaneous capacity / utilisation /
//!     IOPS analytics across the cluster (`qq capacity`,
//!     `qq fs read_dir_aggregates`).
//!   - **Snapshots** — per-directory, scheduled or on-
//!     demand. Read-only by design.
//!   - **Replication (Continuous Replication)** — async
//!     directory-level replication to a peer cluster.
//!   - **Quotas** — per-directory soft / hard limits.
//!   - **NFS / SMB / S3 / FTP** — multi-protocol; Qumulo
//!     enforces a unified ACL model across them.
//!
//! Notable SMB-server surface on Qumulo:
//!   - **SMB shares** — defined cluster-wide (no
//!     access-zone partitioning like OneFS), each with
//!     read-only / change-notify / persistent-handle options.
//!   - **SMB protocol versions** — SMB2 + SMB3 + SMB3.1.1
//!     (encryption, multichannel, leases). SMB1 not
//!     supported.
//!   - **NTFS-style ACL surface** — Qumulo presents NT-ACLs
//!     to SMB clients + POSIX ACLs to NFS clients; translation
//!     is automatic via the unified ACL arbitrator.
//!   - **Identity sources** — Active Directory, LDAP, local
//!     users; SID ↔ UID/GID mapping is cluster-scoped.
//!
//! Identity is the (cluster_name, mgmt_endpoint) pair.
//! Operations: REST API at `https://<host>:8000/v1/...`
//! (the canonical automation surface), or `qq` CLI
//! (a wrapper around the same REST).

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Hosting {
    /// On-prem hardware appliance.
    #[default]
    OnPrem,
    /// Cloud Q on AWS.
    CloudAws,
    /// Cloud Q on Azure.
    CloudAzure,
    /// Cloud Q on GCP.
    CloudGcp,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Cluster name (matches `qq node_state get` output).
    pub cluster_name: String,
    /// Management endpoint — typically a node FQDN or a
    /// load-balancer VIP. REST base:
    /// `https://<mgmt_endpoint>:8000`.
    pub mgmt_endpoint: String,
    /// Hosting model.
    #[serde(default)]
    pub hosting: Hosting,
    /// SMB share names. Empty = all SMB shares visible on
    /// the cluster.
    #[serde(default)]
    pub smb_shares: Vec<String>,
}


pub const ATTRIBUTES: &[iasf_entity::FsAttribute] = &[
    iasf_entity::FsAttribute::Server,
    iasf_entity::FsAttribute::Distributed,
    iasf_entity::FsAttribute::Posix,
    iasf_entity::FsAttribute::NtAcls,
    iasf_entity::FsAttribute::Xattrs,
    iasf_entity::FsAttribute::Snapshot,
    iasf_entity::FsAttribute::Replication,
    iasf_entity::FsAttribute::Encryption,
    iasf_entity::FsAttribute::Quotas,
    iasf_entity::FsAttribute::Enterprise,
    iasf_entity::FsAttribute::Lnx,
];

#[derive(Debug, Error)]
pub enum Error {
    #[error("REST HTTP error: {0}")]
    Http(String),
    #[error("auth error (HTTP {status}): {message}")]
    Auth { status: u16, message: String },
    #[error("Qumulo REST returned HTTP {status}: {message}")]
    Server { status: u16, message: String },
    #[error("qq CLI failed ({phase}): exit={exit_code}, stderr={stderr}")]
    QqCliFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("snapshot `{snapshot_id}` already exists on `{path}`")]
    SnapshotAlreadyExists { path: String, snapshot_id: String },
    #[error("replication policy `{policy}` not found")]
    ReplicationPolicyNotFound { policy: String },
    #[error("SMB share `{share}` not found on cluster")]
    SmbShareNotFound { share: String },
    #[error("SMB dialect negotiation failed for share `{share}`: {message}")]
    SmbDialect { share: String, message: String },
    #[error("AD / LDAP identity source unavailable: {0}")]
    IdentitySourceDown(String),
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-fs-srv-qumulo-mp-smb",
    category: "fs",
    vendor: "srv-qumulo-mp-smb",
    object_kinds: &[iasf_entity::AssetKind::Storage(iasf_entity::StorageKind::Filesystem)],
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Protectable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Protect, iasf_entity::KnownAction::Pack, iasf_entity::KnownAction::Unpack],
    links: &[iasf_entity::RelationshipKind::HostedOn],
}}
