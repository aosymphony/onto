//! # product-lnx-clt-smb-kcifs
//!
//! Vendor: Linux kernel community. The Linux **kernel
//! SMB/CIFS client** (`cifs.ko`) — the `mount -t cifs` /
//! `mount.cifs` mount-side path. In-kernel since 2.6;
//! owns nearly all production Linux SMB mounts (libsmbclient
//! is for tools like `smbclient` + Nautilus/GVfs, not for
//! mounting). Sister to [`product-lnx-clt-smb-smbc`]
//! (libsmbclient userspace) +
//! [`product-lnx-srv-smb-samba`] +
//! [`product-lnx-srv-smb-ksmbd`].
//!
//! Identity is the (server, share, mount_point) triple.
//! Auth: NTLMv2, Kerberos (krb5 / krb5i / krb5p via cifs-utils
//! cifs.upcall), legacy NTLMv1 (`sec=ntlm`, off by default
//! since modern kernels).

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// SMB server hostname / IP.
    pub server: String,
    /// Share name (e.g. `data`, `home`).
    pub share: String,
    /// Local mount point.
    pub mount_point: PathBuf,
    /// SMB dialect to negotiate. Default: SMB 3.1.1.
    #[serde(default)]
    pub dialect: SmbDialect,
    /// Auth mechanism — `ntlmv2` (default), `krb5`,
    /// `krb5i`, `krb5p`, `none` (guest).
    #[serde(default = "default_sec")]
    pub sec: String,
    /// Optional Active Directory domain for Kerberos /
    /// NTLM domain auth.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub domain: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum SmbDialect {
    /// SMB1 / CIFS — deprecated, kept for legacy.
    Smb1,
    Smb2,
    Smb21,
    Smb30,
    Smb302,
    #[default]
    Smb311,
}

fn default_sec() -> String { "ntlmv2".to_string() }

pub const ATTRIBUTES: &[iasf_entity::FsAttribute] = &[
    iasf_entity::FsAttribute::Client,
    iasf_entity::FsAttribute::Posix,
    iasf_entity::FsAttribute::NtAcls,
    iasf_entity::FsAttribute::Xattrs,
    iasf_entity::FsAttribute::Forks,
    iasf_entity::FsAttribute::Encryption,
    iasf_entity::FsAttribute::General,
    iasf_entity::FsAttribute::Lnx,
];

#[derive(Debug, Error)]
pub enum Error {
    #[error("mount.cifs failed ({phase}): exit={exit_code}, stderr={stderr}")]
    MountFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("cifs.ko kernel module not loaded")]
    KernelModuleMissing,
    #[error("cifs-utils (mount.cifs / cifs.upcall) not installed")]
    CifsUtilsMissing,
    #[error("server `{server}` unreachable on TCP/445")]
    ServerUnreachable { server: String },
    #[error("share `{share}` not granted to client / access denied")]
    AccessDenied { share: String },
    #[error("dialect negotiation failed: server max={server_max}, client min={client_min}")]
    DialectMismatch { server_max: String, client_min: String },
    #[error("Kerberos auth failed (sec={sec}): {message}")]
    KerberosAuth { sec: String, message: String },
    #[error("NTLM auth failed: {0}")]
    NtlmAuth(String),
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-fs-lnx-clt-smb-kcifs",
    category: "fs",
    vendor: "lnx-clt-smb-kcifs",
    object_kinds: &[iasf_entity::AssetKind::Storage(iasf_entity::StorageKind::Filesystem)],
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Protectable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Protect, iasf_entity::KnownAction::Pack, iasf_entity::KnownAction::Unpack],
    links: &[iasf_entity::RelationshipKind::HostedOn],
}}

#[cfg(test)]
mod default_pins {
    //! Pin the serde default values: a mutated default (0, 1, "")
    //! must fail a test, not silently change parsed configs.
    use super::*;
    #[test]
    fn defaults_hold() {
        let expect: String = "ntlmv2".to_string();
        assert_eq!(default_sec(), expect);
    }
}
