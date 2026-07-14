//! # product-hpe-clt-lustre
//!
//! Vendor: HPE (post-2019 Cray acquisition). HPE's
//! commercial Lustre distribution — the **HPE Cray
//! ClusterStor** software stack (Cray's branded Lustre
//! plus HPE's enterprise support + monitoring overlay).
//! Distinct from upstream community [`product-lnx-srv-lustre`]
//! and from DDN's [`product-ddn-srv-lustre`] (EXAScaler).
//! Sister to [`product-hpe-lustre-appliance`] (the
//! ClusterStor E1000 / Cray storage hardware).
//!
//! Notable HPE Cray ClusterStor vocabulary:
//!   - **CSSM** (ClusterStor System Manager) — HPE-
//!     specific orchestrator + monitoring layer atop
//!     Lustre.
//!   - **HSM agent** — HPE-supported HSM with S3 / tape
//!     backends (Cray-shaped HSM rather than upstream's).
//!   - **Slingshot interconnect** — HPE Cray's high-perf
//!     network fabric (when present); Lustre tunes
//!     differently on Slingshot vs IB / Ethernet.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub fsname: String,
    pub mgs_nid: String,
    /// ClusterStor System Manager (CSSM) endpoint.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cssm_endpoint: Option<String>,
}


pub const ATTRIBUTES: &[fnas_asset::FsAttribute] = &[
    fnas_asset::FsAttribute::Client,
    fnas_asset::FsAttribute::Distributed,
    fnas_asset::FsAttribute::Posix,
    fnas_asset::FsAttribute::PosixAcls,
    fnas_asset::FsAttribute::Xattrs,
    fnas_asset::FsAttribute::Quotas,
    fnas_asset::FsAttribute::Hpc,
    fnas_asset::FsAttribute::Ai,
    fnas_asset::FsAttribute::Lnx,
];

#[derive(Debug, Error)]
pub enum Error {
    #[error("lfs failed ({phase}): exit={exit_code}, stderr={stderr}")]
    LfsFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("MGS unreachable at `{mgs_nid}`")]
    MgsUnreachable { mgs_nid: String },
    #[error("CSSM endpoint unreachable: {0}")]
    CssmUnreachable(String),
    #[error("HSM agent failed: {message}")]
    HsmAgent { message: String },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-fs-hpe-clt-lustre",
    category: "fs",
    vendor: "hpe-clt-lustre",
    object_kinds: &[fnas_asset::AssetKind::Storage(fnas_asset::StorageKind::Filesystem)],
    capabilities: &[fnas_asset::KnownCapability::Discoverable, fnas_asset::KnownCapability::Protectable],
    actions: &[fnas_asset::KnownAction::Discover, fnas_asset::KnownAction::Protect, fnas_asset::KnownAction::Pack, fnas_asset::KnownAction::Unpack],
    links: &[fnas_asset::RelationshipKind::HostedOn],
}}
