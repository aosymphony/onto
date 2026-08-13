//! # product-lnx-srv-nfs-ganesha
//!
//! Vendor: NFS-Ganesha project (CEA + IBM + Red Hat upstream
//! stewardship). The **userspace NFS server** with pluggable
//! FSAL (File-System Abstraction Layer) backends — the
//! standard NFS gateway in front of object + cluster
//! filesystems. Sister to [`product-lnx-srv-nfs-kernel`]
//! (in-kernel) + [`product-lnx-clt-nfs`] (mount-side).
//!
//! Notable Ganesha surface:
//!   - **`ganesha.conf`** — declarative export definitions;
//!     `EXPORT { ... }` blocks specify `Path`, `Pseudo`,
//!     `FSAL { Name = ... }`, `Access_Type`, `Squash`,
//!     sec flavors.
//!   - **FSAL plug-ins** — common backends:
//!       FSAL_VFS    → any local POSIX FS via syscalls
//!       FSAL_CEPH   → CephFS native
//!       FSAL_GLUSTER → GlusterFS native (libgfapi)
//!       FSAL_GPFS   → IBM Spectrum Scale (vendor headers)
//!       FSAL_LUSTRE → Lustre
//!       FSAL_RGW    → Ceph RADOS Gateway (S3-as-NFS)
//!       FSAL_PROXY_V4 → re-export an upstream NFSv4 mount
//!       FSAL_MEM    → in-memory test FSAL
//!   - **Auth** — same krb5 / krb5i / krb5p stack as kernel
//!     `nfsd`, but managed via `gssproxy` rather than kernel
//!     keyrings.
//!   - **Active-active clustering** — Ganesha can run on
//!     multiple nodes against shared backend storage; the
//!     Ceph + Gluster integrations rely on this for HA.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Server hostname / mgmt endpoint.
    pub server: String,
    /// Path to ganesha.conf (default
    /// `/etc/ganesha/ganesha.conf`).
    pub ganesha_conf: PathBuf,
    /// FSAL plug-ins this Ganesha instance loads. Empty =
    /// autodiscover from `ganesha.conf`.
    #[serde(default)]
    pub fsals: Vec<Fsal>,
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Fsal {
    Vfs,
    Ceph,
    Gluster,
    Gpfs,
    Lustre,
    Rgw,
    ProxyV4,
    Mem,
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
    #[error("ganesha.nfsd not running on `{server}`")]
    GaneshaNotRunning { server: String },
    #[error("ganesha.conf `{path}` parse error: {message}")]
    GaneshaConfParse { path: PathBuf, message: String },
    #[error("FSAL `{fsal:?}` not loaded — check libganesha-{fsal:?}.so install")]
    FsalNotLoaded { fsal: Fsal },
    #[error("FSAL `{fsal:?}` backend unreachable: {message}")]
    FsalBackendDown { fsal: Fsal, message: String },
    #[error("Kerberos KDC unreachable for sec=krb5 exports")]
    KerberosKdcUnreachable,
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-fs-lnx-srv-nfs-ganesha",
    category: "fs",
    vendor: "lnx-srv-nfs-ganesha",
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
