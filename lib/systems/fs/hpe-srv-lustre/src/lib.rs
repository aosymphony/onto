//! # product-hpe-srv-lustre
//!
//! Vendor: HPE (post-2019 Cray acquisition). The HPE Cray
//! **ClusterStor** Lustre server side — Cray's branded
//! Lustre server stack + CSSM (ClusterStor System Manager)
//! orchestration overlay. Sister to
//! [`product-hpe-clt-lustre`] and to
//! [`product-hpe-lustre-appliance`] (the ClusterStor E1000 /
//! Cray storage hardware appliance).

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
    /// SSH endpoint for cluster admin operations.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub admin_endpoint: Option<String>,
}

pub const ATTRIBUTES: &[fnas_asset::FsAttribute] = &[
    fnas_asset::FsAttribute::Server,
    fnas_asset::FsAttribute::Distributed,
    fnas_asset::FsAttribute::Posix,
    fnas_asset::FsAttribute::PosixAcls,
    fnas_asset::FsAttribute::Xattrs,
    fnas_asset::FsAttribute::Quotas,
    fnas_asset::FsAttribute::Tiering,
    fnas_asset::FsAttribute::Hpc,
    fnas_asset::FsAttribute::Ai,
    fnas_asset::FsAttribute::Lnx,
];

#[derive(Debug, Error)]
pub enum Error {
    #[error("lctl failed ({phase}): exit={exit_code}, stderr={stderr}")]
    LctlFailed {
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
    #[error("OST `{ost}` offline / read-only")]
    OstOffline { ost: String },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-fs-hpe-srv-lustre",
    category: "fs",
    vendor: "hpe-srv-lustre",
    object_kinds: &[fnas_asset::AssetKind::Storage(fnas_asset::StorageKind::Filesystem)],
    capabilities: &[fnas_asset::KnownCapability::Discoverable, fnas_asset::KnownCapability::Protectable],
    actions: &[fnas_asset::KnownAction::Discover, fnas_asset::KnownAction::Protect, fnas_asset::KnownAction::Pack, fnas_asset::KnownAction::Unpack],
    links: &[fnas_asset::RelationshipKind::HostedOn],
}}
