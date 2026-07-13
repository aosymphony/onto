//! # product-lnx-srv-lustre
//!
//! Vendor: open-source community (OpenSFS / EOFS upstream
//! steward). The Lustre **server** side — the cluster
//! roles that hold the data + metadata, distinct from the
//! mount-side [`product-lnx-clt-lustre`]:
//!
//!   - **MGS** (Management Server) — cluster-wide config
//!     registry; resolved by clients via the MGS NID.
//!   - **MDS** (Metadata Server) hosting **MDTs** —
//!     directory hierarchy + per-file metadata; striped
//!     across multiple MDTs in DNE deployments.
//!   - **OSS** (Object Storage Servers) hosting **OSTs**
//!     (Object Storage Targets) — actual file data,
//!     striped across many OSTs per file via the
//!     per-file/-dir layout policy.
//!   - **HSM agents** (`lhsmtool_*`) — copytool processes
//!     migrating cold files to a tape / S3 archive tier.
//!
//! Identity is the (`fsname`, MGS NID) pair — the same
//! handle used by the client, but here scoped to admin
//! operations rather than mount.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// User-facing filesystem name (e.g. `scratch`, `home`).
    pub fsname: String,
    /// MGS NID in Lustre LNet syntax (e.g.
    /// `192.168.1.1@tcp0`, `10.0.0.1@o2ib0`).
    pub mgs_nid: String,
    /// SSH endpoint for admin operations (`lctl set_param`,
    /// `lhsmtool_*`, `mkfs.lustre`, etc.) on the MGS /
    /// MDS / OSS hosts. None = run admin commands locally.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub admin_endpoint: Option<String>,
}

pub const ATTRIBUTES: &[fnas_asset::FsAttribute] = &[
    fnas_asset::FsAttribute::Server,
    fnas_asset::FsAttribute::Distributed,
    fnas_asset::FsAttribute::Posix,
    fnas_asset::FsAttribute::PosixAcls,
    fnas_asset::FsAttribute::Xattrs,
    fnas_asset::FsAttribute::Quotas,
    fnas_asset::FsAttribute::Tiering,
    fnas_asset::FsAttribute::Hpc,
    fnas_asset::FsAttribute::Ai,
    fnas_asset::FsAttribute::Lnx,
];

#[derive(Debug, Error)]
pub enum Error {
    #[error("lctl failed ({phase}): exit={exit_code}, stderr={stderr}")]
    LctlFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("mkfs.lustre failed ({phase}): exit={exit_code}, stderr={stderr}")]
    MkfsLustreFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("MGS unreachable at `{mgs_nid}`")]
    MgsUnreachable { mgs_nid: String },
    #[error("MDT `{mdt}` offline / read-only")]
    MdtOffline { mdt: String },
    #[error("OST `{ost}` offline / read-only — capacity reduced")]
    OstOffline { ost: String },
    #[error("HSM agent `{agent}` failed: {message}")]
    HsmAgent { agent: String, message: String },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-fs-lnx-srv-lustre",
    category: "fs",
    vendor: "lnx-srv-lustre",
    object_kinds: &[fnas_asset::AssetKind::Storage(fnas_asset::StorageKind::Filesystem)],
    capabilities: &[fnas_asset::KnownCapability::Discoverable, fnas_asset::KnownCapability::Protectable],
    actions: &[fnas_asset::KnownAction::Discover, fnas_asset::KnownAction::Protect, fnas_asset::KnownAction::Pack, fnas_asset::KnownAction::Unpack],
    links: &[fnas_asset::RelationshipKind::HostedOn],
}}
