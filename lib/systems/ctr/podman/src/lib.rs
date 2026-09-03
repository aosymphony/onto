//! # product-podman
//!
//! Vendor: Podman (Red Hat / containers.dev). Product-fndn crate
//! for **Podman** — the daemonless container engine — discovered
//! via the `podman` CLI (shell) through the platform
//! `CommandExecutor`.
//!
//! Podman speaks a Docker-compatible REST API over a local UNIX
//! socket (`/run/podman/podman.sock`) and can drive a remote
//! engine over `ssh://` or `tcp://`. This crate models only the
//! connection surface the CLI needs: an optional remote `url`
//! (None = local socket) plus an `identity_ref` naming the SSH
//! key / credential the remote connection authenticates with.
//! The literal key material is resolved out-of-band by the
//! credential store — this crate never holds a secret.
//!
//! The new **`ctr`** (container) category's first member; mirrors
//! the CLI-based VM discoverers (OpenNebula / Proxmox).

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use iasf_entity::RunnerKind;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Config {
    /// Where to run the `podman` CLI.
    #[serde(default)]
    pub executor: RunnerKind,
    /// Remote Podman endpoint the CLI connects to, e.g.
    /// `ssh://core@host/run/user/1000/podman/podman.sock` or
    /// `tcp://host:8080`. `None` = the local Podman socket
    /// (the CLI's default). Passed to `podman` as `--url`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// Reference (not a literal!) to the SSH key / credential
    /// the remote `url` authenticates with. Resolved out-of-band
    /// by the credential store — this crate never holds the key
    /// material. Passed to `podman` as `--identity`. Empty =
    /// ambient CLI auth (or local socket, which needs none).
    #[serde(default)]
    pub identity_ref: String,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("I/O: {0}")]
    Io(#[from] std::io::Error),
    #[error("podman command failed ({phase}): exit={exit_code}, stderr={stderr}")]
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
    id: "ontos-ctr-podman",
    category: "ctr",
    vendor: "podman",
    object_kinds: &[iasf_entity::AssetKind::Compute(iasf_entity::ComputeKind::Container)],
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Protectable, iasf_entity::KnownCapability::Migratable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Protect, iasf_entity::KnownAction::Migrate],
    links: &[iasf_entity::RelationshipKind::HostedOn],
}}
