//! # product-srv-weka-appliance-fs
//!
//! Vendor: WEKA. The **WEKApod hardware appliance** native
//! WekaFS protocol server — the cluster-side daemons inside
//! the appliance that serve the proprietary DPDK / RDMA /
//! userspace WekaFS protocol to clients running the
//! [`product-lnx-clt-wekafs`] driver. Distinct from
//! [`product-lnx-srv-wekafs`] (WekaFS *software* on
//! commodity Linux) by form factor: this crate scopes
//! specifically to the WEKApod turnkey hardware deployment
//! where node identity, firmware, drive layout, and Hitachi-
//! style support contract are all part of the product
//! identity. Sister to [`product-srv-weka-appliance-smb`] +
//! [`product-srv-weka-appliance-nfs`] +
//! [`product-weka-appliance`] (hardware-classification
//! facet in stor/).
//!
//! Notable WEKApod-native-fs surface:
//!   - **Backend hosts** — appliance-fixed; capacity scales
//!     by adding WEKApod nodes (vendor-RMA flow), not by
//!     spinning up arbitrary Linux hosts.
//!   - **Front-end + back-end split** — appliance partitions
//!     CPU between protocol gateways + storage backends per
//!     WEKA's standard sizing.
//!   - **Service contract** — vendor-managed firmware +
//!     driver levels; backup tooling that makes assumptions
//!     about behavior should pin to the appliance's
//!     supported WEKA release matrix.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Cluster name (matches `weka cluster info`).
    pub cluster_name: String,
    /// WMS endpoint — REST base
    /// `https://<mgmt_endpoint>:14000`.
    pub mgmt_endpoint: String,
    /// WEKApod model line (e.g. `WEKApod Nitro`,
    /// `WEKApod Prime`). Useful for capacity-planning lookups
    /// that depend on per-model node spec.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub appliance_model: Option<String>,
}

pub const ATTRIBUTES: &[foundation_asset::FsAttribute] = &[
    foundation_asset::FsAttribute::Server,
    foundation_asset::FsAttribute::Distributed,
    foundation_asset::FsAttribute::Posix,
    foundation_asset::FsAttribute::PosixAcls,
    foundation_asset::FsAttribute::Xattrs,
    foundation_asset::FsAttribute::Quotas,
    foundation_asset::FsAttribute::Snapshot,
    foundation_asset::FsAttribute::Encryption,
    foundation_asset::FsAttribute::Tiering,
    foundation_asset::FsAttribute::Hpc,
    foundation_asset::FsAttribute::Ai,
    foundation_asset::FsAttribute::Enterprise,
    foundation_asset::FsAttribute::Lnx,
];

#[derive(Debug, Error)]
pub enum Error {
    #[error("WMS HTTP error: {0}")]
    Http(String),
    #[error("WMS auth error (HTTP {status}): {message}")]
    Auth { status: u16, message: String },
    #[error("backend node `{node}` offline — capacity reduced / degraded")]
    BackendNodeOffline { node: String },
    #[error("WEKApod firmware mismatch on node `{node}`: cluster requires `{required}`, found `{actual}`")]
    FirmwareMismatch {
        node: String,
        required: String,
        actual: String,
    },
    #[error("appliance-warranty / support-contract lookup failed: {0}")]
    SupportContract(String),
    #[error("malformed config: {0}")]
    Config(String),
}
