//! # product-datadog
//!
//! Product-fndn crate for **Datadog**. REST at
//! `https://api.<site>/api/` where `<site>` is one of
//! `datadoghq.com` / `datadoghq.eu` / `us3.datadoghq.com` /
//! `us5.datadoghq.com` / `ddog-gov.com`.
//!
//! Auth uses two paired headers (`DD-API-KEY` + `DD-APPLICATION-KEY`).
//! Represented as `HttpServiceAuth::Custom { kind_id: "datadog_dual_keys" }`.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use fndn_asset::HttpServiceAuth as Auth;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Datadog site (`datadoghq.com`, `datadoghq.eu`, etc.) — the
    /// crate builds the full API host from this.
    pub site: String,
    #[serde(default = "default_timeout_secs")]
    pub timeout_secs: u64,
    pub auth: Auth,
    #[serde(default)]
    pub include_object_types: Vec<ObjectType>,
}

fn default_timeout_secs() -> u64 { 30 }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ObjectType {
    Dashboard, Monitor, Slo, Notebook, Synthetic,
    Metric, Event, ServiceLevelObjective, Pipeline,
}

impl ObjectType {
    pub const ALL: &'static [Self] = &[
        Self::Dashboard, Self::Monitor, Self::Slo, Self::Notebook,
        Self::Synthetic, Self::Metric, Self::Event,
        Self::ServiceLevelObjective, Self::Pipeline,
    ];

    pub fn rest_path(&self) -> &'static str {
        match self {
            Self::Dashboard              => "api/v1/dashboard",
            Self::Monitor                => "api/v1/monitor",
            Self::Slo                    => "api/v1/slo",
            Self::Notebook               => "api/v1/notebooks",
            Self::Synthetic              => "api/v1/synthetics/tests",
            Self::Metric                 => "api/v2/metrics",
            Self::Event                  => "api/v1/events",
            Self::ServiceLevelObjective  => "api/v2/slo",
            Self::Pipeline               => "api/v1/logs/config/pipelines",
        }
    }

    pub fn asset_kind(&self) -> Option<&'static str> {
        match self {
            Self::Dashboard              => Some("Dashboard"),
            Self::Monitor                => Some("Alert"),
            Self::Slo                    => Some("SLO"),
            Self::Notebook               => Some("Notebook"),
            Self::Synthetic              => Some("Synthetic"),
            Self::Metric                 => Some("Metric"),
            Self::Event                  => Some("Event"),
            Self::ServiceLevelObjective  => Some("SLO"),
            Self::Pipeline               => Some("Pipeline"),
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("datadog transport: {0}")]
    Transport(String),
    #[error("datadog http {status}: {message}")]
    HttpStatus { status: u16, message: String },
    #[error("datadog auth rejected: {0}")]
    AuthRejected(String),
    #[error("datadog rate-limited (retry after {retry_after_secs}s)")]
    RateLimited { retry_after_secs: u32 },
    #[error("datadog payload decode: {0}")]
    DecodeFailed(String),
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn all_covers_9() { assert_eq!(ObjectType::ALL.len(), 9); }
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-obsy-datadog",
    category: "obsy",
    vendor: "datadog",
    object_kinds: &[],
    capabilities: &[fndn_asset::KnownCapability::Discoverable],
    actions: &[fndn_asset::KnownAction::Discover],
    links: &[],
}}
