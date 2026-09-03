//! # product-openshift-virt
//!
//! Vendor: IBM / Red Hat. Product-fndn crate for **IBM OVE**
//! (OpenShift Virtualization Engine) — OpenShift Virtualization /
//! KubeVirt VMs running on an OpenShift (k8s-family) cluster,
//! orchestrated by the HyperConverged Operator, with CDI for
//! disk import and the Migration Toolkit for Virtualization
//! (MTV / Forklift).
//!
//! Discovered via `oc` (which is kubectl-compatible). `kubeconfig`
//! and `context` follow standard kubectl conventions; both None =
//! kubectl defaults (KUBECONFIG env, then `~/.kube/config`,
//! current-context).
//!
//! Sister to `product-kubevirt` (the bare VM layer) and
//! `product-kubernetes` (the substrate); all three share
//! `kubectl` / `oc` as their access tool.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use iasf_entity::RunnerKind;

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
    #[error("oc/kubectl command failed ({phase}): exit={exit_code}, stderr={stderr}")]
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
    id: "ontos-virt-openshift-virt",
    category: "vm",
    vendor: "openshift-virt",
    object_kinds: &[iasf_entity::AssetKind::Compute(iasf_entity::ComputeKind::VirtualMachine)],
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Protectable, iasf_entity::KnownCapability::Migratable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Protect, iasf_entity::KnownAction::Migrate],
    links: &[iasf_entity::RelationshipKind::HostedOn],
}}
