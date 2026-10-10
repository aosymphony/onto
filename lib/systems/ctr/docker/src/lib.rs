//! # product-docker
//!
//! Vendor: Docker Inc. Product-fndn crate for **Docker** — the
//! container engine discovered via the `docker` CLI (shell)
//! through the platform `CommandExecutor`. The native Docker
//! Engine API (unix socket / TCP `:2375`/`:2376`, TLS mutual
//! auth) is what the CLI talks to under the hood; a REST-backed
//! executor can front that API directly.
//!
//! The [`Config`] mirrors how the `docker` CLI is pointed at an
//! engine: `host` maps to `DOCKER_HOST` (`-H`), and `tls_ref`
//! names — but never holds — the TLS client-cert bundle used for
//! `tcp://…:2376` mutual auth.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use asif_entity::RunnerKind;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Config {
    /// Where to run the `docker` CLI.
    #[serde(default)]
    pub executor: RunnerKind,
    /// The `DOCKER_HOST` value the CLI is pointed at, e.g.
    /// `tcp://host:2376` or `ssh://user@host`. Passed to docker
    /// as `-H <host>`. `None` = the default local socket
    /// (`unix:///var/run/docker.sock`).
    #[serde(default)]
    pub host: Option<String>,
    /// Reference (not a literal!) to the TLS client-cert bundle
    /// used for mutual-auth `tcp://…:2376` engines. Resolved
    /// out-of-band by the credential store — this crate never
    /// holds the cert material. When present the driver enables
    /// docker's `--tlsverify`. `None` = no TLS / ambient certs.
    #[serde(default)]
    pub tls_ref: Option<String>,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("I/O: {0}")]
    Io(#[from] std::io::Error),
    #[error("docker command failed ({phase}): exit={exit_code}, stderr={stderr}")]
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
    id: "ontos-ctr-docker",
    category: "ctr",
    vendor: "docker",
    object_kinds: &[asif_entity::AssetKind::Compute(asif_entity::ComputeKind::Container)],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Protectable, asif_entity::KnownCapability::Migratable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Protect, asif_entity::KnownAction::Migrate],
    links: &[asif_entity::RelationshipKind::HostedOn],
}}
