//! # product-win-srv-ntfs
//!
//! Vendor: Microsoft. Product-fndn crate for **NTFS read on the
//! SERVER** — the authoritative metadata, obtained by running
//! PowerShell on the Windows file server (OpenSSH for Windows)
//! rather than through an SMB projection.
//!
//! Sister to `win-clt-ntfs`. The distinction is not transport
//! convenience: on the server the ACL is the file's own, principals
//! resolve against the server's domain context, and alternate data
//! streams, reparse points and NTFS attributes are all readable.
//! That is the record an estate should keep; the client crate exists
//! for hosts the server cannot be reached on.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Config {
    /// Windows file server hostname.
    pub server: String,
    /// Volume or path on the server to inspect (`D:\shares`).
    pub root: PathBuf,
    /// SSH user for the PowerShell session.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    /// Never serialized back out.
    #[serde(default, skip_serializing)]
    pub password: Option<String>,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("I/O: {0}")]
    Io(#[from] std::io::Error),
    #[error("PowerShell over SSH failed ({phase}): exit={exit_code}, stderr={stderr}")]
    CommandFailed { phase: String, exit_code: i32, stderr: String },
    #[error("parse: {0}")]
    Parse(String),
    #[error("malformed config: {0}")]
    Config(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_never_serializes_the_password() {
        let c = Config {
            server: "fs1.corp".into(),
            root: r"D:\shares".into(),
            username: Some("svc-ao".into()),
            password: Some("hunter2".into()),
        };
        let j = serde_json::to_string(&c).unwrap();
        assert!(!j.contains("hunter2"), "{j}");
        assert!(j.contains("svc-ao"));
    }
}

// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-fs-win-srv-ntfs",
    category: "fs",
    vendor: "win-srv-ntfs",
    object_kinds: &[asif_entity::AssetKind::Storage(asif_entity::StorageKind::Filesystem)],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Protectable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Protect, asif_entity::KnownAction::Pack, asif_entity::KnownAction::Unpack],
    links: &[asif_entity::RelationshipKind::HostedOn],
}}
