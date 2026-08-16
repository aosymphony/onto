//! # product-harvester
//!
//! Vendor: SUSE. Product-fndn crate for **SUSE Harvester** —
//! a hyperconverged platform running KubeVirt VMs on an RKE2
//! (k3s-family) Kubernetes cluster, backed by Longhorn
//! distributed block storage. Discovered via `kubectl`.
//! `kubeconfig` and `context` follow standard kubectl
//! conventions; both None = kubectl defaults.
//!
//! Sister to `product-kubevirt` (the VM layer Harvester rides
//! on) and `product-kubernetes` (the substrate); all three
//! share `kubectl` as their access tool.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use fnas_asset::RunnerKind;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Config {
    /// Path to kubeconfig file. None = `$KUBECONFIG` / default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kubeconfig: Option<String>,
    /// Kubeconfig context name. None = current-context.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context: Option<String>,
    #[serde(default)]
    pub executor: RunnerKind,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("I/O: {0}")]
    Io(#[from] std::io::Error),
    #[error("kubectl command failed ({phase}): exit={exit_code}, stderr={stderr}")]
    CommandFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("parse: {0}")]
    Parse(String),
    #[error("json: {0}")]
    Json(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-virt-harvester",
    category: "vm",
    vendor: "harvester",
    object_kinds: &[fnas_asset::AssetKind::Compute(fnas_asset::ComputeKind::VirtualMachine)],
    capabilities: &[fnas_asset::KnownCapability::Discoverable, fnas_asset::KnownCapability::Protectable, fnas_asset::KnownCapability::Migratable],
    actions: &[fnas_asset::KnownAction::Discover, fnas_asset::KnownAction::Protect, fnas_asset::KnownAction::Migrate],
    links: &[fnas_asset::RelationshipKind::HostedOn],
}}
