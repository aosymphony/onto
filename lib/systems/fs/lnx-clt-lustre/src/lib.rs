//! # product-lnx-clt-lustre
//!
//! Vendor: open-source community (originated at Carnegie
//! Mellon 1999; commercialised through Cluster File Systems
//! → Sun → Oracle → various; OpenSFS / EOFS now steward the
//! upstream). The dominant HPC parallel filesystem on the
//! TOP500 — many of the world's largest supercomputers run
//! Lustre across their scratch tiers.
//!
//! Architectural primitives that backup / discovery tooling
//! must address:
//!   - **MGS** (Management Server) — cluster-wide config.
//!   - **MDS** (Metadata Server) hosting **MDTs** — directory
//!     hierarchy + file metadata; striped across multiple MDTs
//!     in DNE (Distributed Namespace) deployments.
//!   - **OSS** (Object Storage Servers) hosting **OSTs**
//!     (Object Storage Targets) — actual file data, striped
//!     across many OSTs per file.
//!   - **Stripe count + stripe size** — per-file or per-
//!     directory layout policy; backup tools that read at
//!     wrong stripe alignment hit wild perf.
//!   - **HSM (Hierarchical Storage Management)** —
//!     `lhsmtool_*` agents migrate cold files to a tape /
//!     S3 archive tier.
//!
//! Filesystem identity is the (`fsname`, optional MGS NID)
//! pair — `fsname` is the user-facing name (e.g. `scratch`,
//! `home`, `archive`), MGS NID is the network address of
//! the management server (e.g. `192.168.1.1@tcp0`,
//! `10.0.0.1@o2ib`).
//!
//! Operations: `lctl` (LNet + cluster control), `lfs`
//! (per-FS user/admin), `lustre_rmmod` / `mkfs.lustre`
//! / `mount -t lustre`, `lhsmtool_*` (HSM agents).

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// User-facing filesystem name (e.g. `scratch`, `home`).
    /// Used in MGS-side config (`<fsname>-MDT0000`,
    /// `<fsname>-OST0001`, …) and as the mount-source.
    pub fsname: String,
    /// MGS network identifier in Lustre LNet syntax — e.g.
    /// `192.168.1.1@tcp0`, `10.0.0.1@o2ib0`. Multi-NID setups
    /// pass a comma-separated list.
    pub mgs_nid: String,
}


pub const ATTRIBUTES: &[asif_entity::FsAttribute] = &[
    asif_entity::FsAttribute::Client,
    asif_entity::FsAttribute::Distributed,
    asif_entity::FsAttribute::Posix,
    asif_entity::FsAttribute::PosixAcls,
    asif_entity::FsAttribute::Xattrs,
    asif_entity::FsAttribute::Quotas,
    asif_entity::FsAttribute::Hpc,
    asif_entity::FsAttribute::Ai,
    asif_entity::FsAttribute::Lnx,
];

#[derive(Debug, Error)]
pub enum Error {
    #[error("lfs failed ({phase}): exit={exit_code}, stderr={stderr}")]
    LfsFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("lctl failed ({phase}): exit={exit_code}, stderr={stderr}")]
    LctlFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("mount.lustre failed ({phase}): exit={exit_code}, stderr={stderr}")]
    MountLustreFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("MGS unreachable at `{mgs_nid}`")]
    MgsUnreachable { mgs_nid: String },
    #[error("HSM agent `{agent}` failed: {message}")]
    HsmAgent { agent: String, message: String },
    #[error("OST `{ost}` offline / read-only — backup may be incomplete")]
    OstOffline { ost: String },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-fs-lnx-clt-lustre",
    category: "fs",
    vendor: "lnx-clt-lustre",
    object_kinds: &[asif_entity::AssetKind::Storage(asif_entity::StorageKind::Filesystem)],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Protectable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Protect, asif_entity::KnownAction::Pack, asif_entity::KnownAction::Unpack],
    links: &[asif_entity::RelationshipKind::HostedOn],
}}
