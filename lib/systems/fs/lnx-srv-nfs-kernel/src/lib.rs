//! # product-lnx-srv-nfs-kernel
//!
//! Vendor: Linux kernel community. The Linux **kernel
//! `nfsd`** NFS server — in-kernel since 2.2; the dominant
//! NFSv3 + NFSv4.x server on Linux. Sister to
//! [`product-lnx-srv-nfs-ganesha`] (userspace) +
//! [`product-lnx-clt-nfs`] (mount-side).
//!
//! Notable kernel-`nfsd` surface:
//!   - **Exports** — defined in `/etc/exports` (or
//!     `/etc/exports.d/*.exports`); applied via
//!     `exportfs -ra`. Per-export client list, sec flavors
//!     (`sys`, `krb5`, `krb5i`, `krb5p`), root-squash,
//!     subtree-check.
//!   - **Auxiliary daemons** — `rpcbind`, `mountd`, `nlm`
//!     (lockd), `nsm` (statd), `rquotad`. Kernel `nfsd`
//!     itself runs as kernel threads (`[nfsd]`).
//!   - **Backed by any kernel filesystem** — exports an
//!     existing local FS (ext4 / xfs / btrfs / lnx-zfs /
//!     gpfs / lustre / …). Per-FS limitations propagate
//!     (e.g. xattrs).
//!   - **No FSAL plug-ins** — for object-store / cluster-
//!     FS backends, see [`product-lnx-srv-nfs-ganesha`].

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Server hostname / mgmt endpoint.
    pub server: String,
    /// Path to the exports file (default `/etc/exports`).
    pub exports_file: PathBuf,
    /// NFS dialects the server exposes. Default: v3 + v4.2.
    #[serde(default = "default_versions")]
    pub versions: Vec<NfsVersion>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NfsVersion {
    V3,
    V40,
    V41,
    V42,
}

fn default_versions() -> Vec<NfsVersion> {
    vec![NfsVersion::V3, NfsVersion::V42]
}

pub const ATTRIBUTES: &[asif_entity::FsAttribute] = &[
    asif_entity::FsAttribute::Server,
    asif_entity::FsAttribute::Posix,
    asif_entity::FsAttribute::PosixAcls,
    asif_entity::FsAttribute::Quotas,
    asif_entity::FsAttribute::General,
    asif_entity::FsAttribute::Lnx,
];

#[derive(Debug, Error)]
pub enum Error {
    #[error("exportfs failed ({phase}): exit={exit_code}, stderr={stderr}")]
    ExportfsFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("nfsd kernel threads not running on `{server}`")]
    NfsdNotRunning { server: String },
    #[error("rpcbind / mountd / nlm not running on `{server}`")]
    AuxRpcDown { server: String },
    #[error("exports file `{path}` parse error: {message}")]
    ExportsParse { path: PathBuf, message: String },
    #[error("Kerberos KDC unreachable for sec=krb5 exports")]
    KerberosKdcUnreachable,
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-fs-lnx-srv-nfs-kernel",
    category: "fs",
    vendor: "lnx-srv-nfs-kernel",
    object_kinds: &[asif_entity::AssetKind::Storage(asif_entity::StorageKind::Filesystem)],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Protectable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Protect, asif_entity::KnownAction::Pack, asif_entity::KnownAction::Unpack],
    links: &[asif_entity::RelationshipKind::HostedOn],
}}

#[cfg(test)]
mod default_pins {
    //! Pin the serde default values: a mutated default (0, 1, "")
    //! must fail a test, not silently change parsed configs.
    use super::*;
    #[test]
    fn defaults_hold() {
        let expect: Vec<NfsVersion> = vec![NfsVersion::V3, NfsVersion::V42];
        assert_eq!(default_versions(), expect);
    }
}
