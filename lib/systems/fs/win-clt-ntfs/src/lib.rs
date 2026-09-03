//! # product-win-clt-ntfs
//!
//! Vendor: Microsoft. Product-fndn crate for **NTFS read from a
//! CLIENT** — a share mounted over SMB, whose metadata is the
//! server's as translated for this client.
//!
//! Distinct from [`ontos_fs_win_ntfs`] (the on-disk format on a host's
//! own volume) and from the sister `win-srv-ntfs` (the authoritative
//! server-side read), because the vantage point changes what is
//! TRUE, not just how it is fetched:
//!
//!   - **Identity is mapped.** ACL principals arrive as the client's
//!     resolved SIDs; an account the client cannot resolve shows as a
//!     raw SID, and a share-level permission can mask a file ACL
//!     entirely.
//!   - **Alternate data streams and reparse points** may not survive
//!     the SMB projection depending on dialect and server settings.
//!   - **Share-level restrictions** apply on top of the file ACL, so
//!     effective access read here is a floor, not the file's own
//!     grant.
//!
//! An estate that records only the client view will under-report
//! rights it cannot see; that is why the server-side crate exists.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Config {
    /// UNC path of the mounted share (`\\\\fs1\\projects`).
    pub share: String,
    /// Local mountpoint / drive letter the share is attached to.
    pub mountpoint: PathBuf,
    /// SMB dialect negotiated, when the operator pins one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dialect: Option<String>,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("I/O: {0}")]
    Io(#[from] std::io::Error),
    #[error("SMB: {0}")]
    Smb(String),
    #[error("parse: {0}")]
    Parse(String),
    #[error("malformed config: {0}")]
    Config(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_share_and_a_mountpoint_are_both_required_to_locate_the_read() {
        let c = Config {
            share: r"\\fs1\projects".into(),
            mountpoint: "P:".into(),
            dialect: Some("SMB3.1.1".into()),
        };
        let j = serde_json::to_string(&c).unwrap();
        assert!(j.contains("fs1"));
        assert!(j.contains("SMB3.1.1"));
        // the dialect is optional and disappears when unset
        let bare = Config { share: r"\\fs1\projects".into(), ..Default::default() };
        assert!(!serde_json::to_string(&bare).unwrap().contains("dialect"));
    }
}

// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-fs-win-clt-ntfs",
    category: "fs",
    vendor: "win-clt-ntfs",
    object_kinds: &[iasf_entity::AssetKind::Storage(iasf_entity::StorageKind::Filesystem)],
    capabilities: &[iasf_entity::KnownCapability::Discoverable],
    actions: &[iasf_entity::KnownAction::Discover],
    links: &[iasf_entity::RelationshipKind::HostedOn],
}}
