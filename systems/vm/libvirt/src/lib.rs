//! # product-libvirt
//!
//! Vendor: libvirt project (Red Hat / community). Product-foundation
//! crate for **libvirt** — covers KVM, QEMU, Xen, LXC, and other
//! libvirt-managed hypervisors. Discovered via `virsh`. `uri` is
//! the libvirt connection URI (`qemu:///system`,
//! `qemu+ssh://host/system`, `xen:///system`, …); None = virsh
//! default.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use foundation_asset::ExecutorKind;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Config {
    /// Optional libvirt connection URI. None = virsh default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub uri: Option<String>,
    #[serde(default)]
    pub executor: ExecutorKind,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("I/O: {0}")]
    Io(#[from] std::io::Error),
    #[error("virsh command failed ({phase}): exit={exit_code}, stderr={stderr}")]
    CommandFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("parse: {0}")]
    Parse(String),
    #[error("json ({0}): {1}")]
    Json(String, String),
}
