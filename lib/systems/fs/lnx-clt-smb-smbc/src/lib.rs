//! # product-lnx-clt-smb-smbc
//!
//! Vendor: Samba Team (open-source). **libsmbclient** —
//! the userspace SMB-client library (and the `smbclient(1)`
//! interactive CLI that wraps it). Powers GVfs / KIO
//! `smb://` browsing, Nautilus "Network", scriptable
//! `smbclient -c …` shell loops, and any third-party tool
//! that links libsmbclient. **Does not mount** — for that
//! see [`product-lnx-clt-smb-kcifs`].
//!
//! Sister to [`product-lnx-clt-smb-kcifs`] (kernel mount-side)
//! + [`product-lnx-srv-smb-samba`] +
//! [`product-lnx-srv-smb-ksmbd`].
//!
//! Identity is the (server, share) pair (no mount_point —
//! libsmbclient operates on `smb://server/share/path` URIs
//! rather than POSIX paths).

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// SMB server hostname / IP.
    pub server: String,
    /// Share name (e.g. `data`, `home`).
    pub share: String,
    /// SMB dialect to negotiate. Default: SMB 3.1.1.
    #[serde(default)]
    pub dialect: SmbDialect,
    /// Auth mechanism — `ntlmv2` (default), `krb5`,
    /// `none` (guest).
    #[serde(default = "default_sec")]
    pub sec: String,
    /// Optional Active Directory domain.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub domain: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum SmbDialect {
    Smb1,
    Smb2,
    Smb21,
    Smb30,
    Smb302,
    #[default]
    Smb311,
}

fn default_sec() -> String { "ntlmv2".to_string() }

pub const ATTRIBUTES: &[asif_entity::FsAttribute] = &[
    asif_entity::FsAttribute::Client,
    asif_entity::FsAttribute::NonPosix,
    asif_entity::FsAttribute::NtAcls,
    asif_entity::FsAttribute::General,
    asif_entity::FsAttribute::Lnx,
];

#[derive(Debug, Error)]
pub enum Error {
    #[error("smbclient failed ({phase}): exit={exit_code}, stderr={stderr}")]
    SmbclientFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("libsmbclient.so not installed (samba-client / smbclient package missing)")]
    LibsmbclientMissing,
    #[error("server `{server}` unreachable on TCP/445")]
    ServerUnreachable { server: String },
    #[error("share `{share}` not granted to client / access denied")]
    AccessDenied { share: String },
    #[error("Kerberos auth failed (sec={sec}): {message}")]
    KerberosAuth { sec: String, message: String },
    #[error("NTLM auth failed: {0}")]
    NtlmAuth(String),
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-fs-lnx-clt-smb-smbc",
    category: "fs",
    vendor: "lnx-clt-smb-smbc",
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
        let expect: String = "ntlmv2".to_string();
        assert_eq!(default_sec(), expect);
    }
}
