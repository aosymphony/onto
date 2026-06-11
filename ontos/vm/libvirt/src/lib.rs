//! # product-libvirt
//!
//! Vendor: libvirt project (Red Hat / community). Product-fndn
//! crate for **libvirt** — covers KVM, QEMU, Xen, LXC, and other
//! libvirt-managed hypervisors. Discovered via `virsh`. `uri` is
//! the libvirt connection URI (`qemu:///system`,
//! `qemu+ssh://host/system`, `xen:///system`, …); None = virsh
//! default.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use fndn_asset::RunnerKind;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Config {
    /// Optional libvirt connection URI. None = virsh default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub uri: Option<String>,
    #[serde(default)]
    pub executor: RunnerKind,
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


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-vm-libvirt",
    category: "vm",
    vendor: "libvirt",
    object_kinds: &[fndn_asset::AssetKind::Compute(fndn_asset::ComputeKind::VirtualMachine)],
    capabilities: &[fndn_asset::KnownCapability::Discoverable, fndn_asset::KnownCapability::Protectable, fndn_asset::KnownCapability::Migratable],
    actions: &[fndn_asset::KnownAction::Discover, fndn_asset::KnownAction::Protect, fndn_asset::KnownAction::Migrate],
    links: &[fndn_asset::RelationshipKind::HostedOn],
}}
