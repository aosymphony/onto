//! # product-lnx-srv-ssh
//!
//! Product-fndn crate for reading **POSIX file metadata on the server
//! over SSH** — the vendor-neutral server-side vantage point for any
//! Linux/UNIX export.
//!
//! Not to be confused with `lnx-clt-sshfs`, which is a MOUNT TYPE: a
//! client attaching a remote tree over SFTP. This is the opposite
//! direction — a session on the server reading the filesystem
//! directly, so uid/gid/mode/xattrs are the server's own truth rather
//! than identities mapped through NFS or SMB.
//!
//! It applies wherever the export protocol hides or remaps identity,
//! which is most of them: NFSv3 with mismatched uid ranges, NFSv4
//! idmapping, SMB with its own principal model. Where the server can
//! be reached, this is the record worth keeping.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Config {
    /// Server hostname.
    pub server: String,
    /// Paths to inspect. Empty = the exported roots the server
    /// reports.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub roots: Vec<PathBuf>,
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
    #[error("SSH failed ({phase}): exit={exit_code}, stderr={stderr}")]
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
    fn no_roots_means_ask_the_server_what_it_exports() {
        let c = Config { server: "nfs1".into(), ..Default::default() };
        let j = serde_json::to_string(&c).unwrap();
        assert!(!j.contains("roots"), "an empty list is absent, not []: {j}");
    }

    #[test]
    fn config_never_serializes_the_password() {
        let c = Config {
            server: "nfs1".into(),
            password: Some("hunter2".into()),
            ..Default::default()
        };
        assert!(!serde_json::to_string(&c).unwrap().contains("hunter2"));
    }
}

// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-fs-lnx-srv-ssh",
    category: "fs",
    vendor: "lnx-srv-ssh",
    object_kinds: &[asif_entity::AssetKind::Storage(asif_entity::StorageKind::Filesystem)],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Protectable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Protect, asif_entity::KnownAction::Pack, asif_entity::KnownAction::Unpack],
    links: &[asif_entity::RelationshipKind::HostedOn],
}}
