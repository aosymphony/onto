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

pub const ATTRIBUTES: &[fnas_asset::FsAttribute] = &[
    fnas_asset::FsAttribute::Server,
    fnas_asset::FsAttribute::Posix,
    fnas_asset::FsAttribute::PosixAcls,
    fnas_asset::FsAttribute::Quotas,
    fnas_asset::FsAttribute::General,
    fnas_asset::FsAttribute::Lnx,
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
    object_kinds: &[fnas_asset::AssetKind::Storage(fnas_asset::StorageKind::Filesystem)],
    capabilities: &[fnas_asset::KnownCapability::Discoverable, fnas_asset::KnownCapability::Protectable],
    actions: &[fnas_asset::KnownAction::Discover, fnas_asset::KnownAction::Protect, fnas_asset::KnownAction::Pack, fnas_asset::KnownAction::Unpack],
    links: &[fnas_asset::RelationshipKind::HostedOn],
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
