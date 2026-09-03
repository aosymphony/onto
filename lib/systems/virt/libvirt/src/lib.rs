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

pub use iasf_entity::RunnerKind;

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
    id: "ontos-virt-libvirt",
    category: "vm",
    vendor: "libvirt",
    object_kinds: &[iasf_entity::AssetKind::Compute(iasf_entity::ComputeKind::VirtualMachine)],
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Protectable, iasf_entity::KnownCapability::Migratable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Protect, iasf_entity::KnownAction::Migrate],
    links: &[iasf_entity::RelationshipKind::HostedOn],
}}
