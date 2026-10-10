//! # product-lnx-srv-nss-ncp
//!
//! Vendor: OpenText (via Micro Focus, via Novell). Product-fndn crate
//! for the **NCP server side of NSS** on Open Enterprise Server.
//!
//! The vocabulary already carried `lnx-clt-nss-ncp` (a client mounting
//! NCP) and `lnx-srv-nss` (the NSS volume itself). This is the third
//! situation and the one that matters for rights: reading trustee
//! assignments and Inherited Rights Filters through NCP ON the server,
//! where they resolve against eDirectory.
//!
//! A client-side read cannot substitute. NCP's trustee model has no
//! POSIX equivalent, so whatever a client sees has already been
//! flattened into something POSIX can express — losing exactly the
//! metadata the estate needs to record.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Config {
    /// OES server hosting the NSS volumes.
    pub oes_server: String,
    /// NSS volume names to inspect. Empty = all visible volumes.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub volumes: Vec<String>,
    /// eDirectory context used to resolve trustees.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub edirectory_context: Option<String>,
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
    #[error("NCP failed ({phase}): exit={exit_code}, stderr={stderr}")]
    CommandFailed { phase: String, exit_code: i32, stderr: String },
    #[error("eDirectory: {0}")]
    Directory(String),
    #[error("parse: {0}")]
    Parse(String),
    #[error("malformed config: {0}")]
    Config(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trustees_need_a_directory_context_to_resolve() {
        let c = Config {
            oes_server: "oes1".into(),
            volumes: vec!["VOL1".into()],
            edirectory_context: Some("ou=users,o=acme".into()),
            ..Default::default()
        };
        let j = serde_json::to_string(&c).unwrap();
        assert!(j.contains("ou=users"));
    }

    #[test]
    fn config_never_serializes_the_password() {
        let c = Config {
            oes_server: "oes1".into(),
            password: Some("hunter2".into()),
            ..Default::default()
        };
        assert!(!serde_json::to_string(&c).unwrap().contains("hunter2"));
    }
}

// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-fs-lnx-srv-nss-ncp",
    category: "fs",
    vendor: "lnx-srv-nss-ncp",
    object_kinds: &[asif_entity::AssetKind::Storage(asif_entity::StorageKind::Filesystem)],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Protectable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Protect, asif_entity::KnownAction::Pack, asif_entity::KnownAction::Unpack],
    links: &[asif_entity::RelationshipKind::HostedOn],
}}
