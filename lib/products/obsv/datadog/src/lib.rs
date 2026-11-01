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

pub use iasf_entity::HttpServiceAuth as Auth;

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
    id: "ontos-obsv-datadog",
    category: "obsv",
    vendor: "datadog",
    object_kinds: &[],
    capabilities: &[iasf_entity::KnownCapability::Discoverable],
    actions: &[iasf_entity::KnownAction::Discover],
    links: &[],
}}

#[cfg(test)]
mod default_pins {
    //! Pin the serde default values: a mutated default (0, 1, "")
    //! must fail a test, not silently change parsed configs.
    use super::*;
    #[test]
    fn defaults_hold() {
        let expect: u64 = 30;
        assert_eq!(default_timeout_secs(), expect);
    }
}

#[cfg(test)]
mod mapping_pins {
    //! Pin the per-variant mappings: a deleted match arm or a
    //! blanked return must fail here, not surface as a wrong
    //! REST call or a missing asset kind downstream.
    use super::*;
    #[test]
    fn tables_are_exact() {
        assert_eq!(ObjectType::Dashboard.rest_path(), "api/v1/dashboard");
        assert_eq!(ObjectType::Monitor.rest_path(), "api/v1/monitor");
        assert_eq!(ObjectType::Slo.rest_path(), "api/v1/slo");
        assert_eq!(ObjectType::Notebook.rest_path(), "api/v1/notebooks");
        assert_eq!(ObjectType::Synthetic.rest_path(), "api/v1/synthetics/tests");
        assert_eq!(ObjectType::Metric.rest_path(), "api/v2/metrics");
        assert_eq!(ObjectType::Event.rest_path(), "api/v1/events");
        assert_eq!(ObjectType::ServiceLevelObjective.rest_path(), "api/v2/slo");
        assert_eq!(ObjectType::Pipeline.rest_path(), "api/v1/logs/config/pipelines");
        assert_eq!(ObjectType::Dashboard.asset_kind(), Some("Dashboard"));
        assert_eq!(ObjectType::Monitor.asset_kind(), Some("Alert"));
        assert_eq!(ObjectType::Slo.asset_kind(), Some("SLO"));
        assert_eq!(ObjectType::Notebook.asset_kind(), Some("Notebook"));
        assert_eq!(ObjectType::Synthetic.asset_kind(), Some("Synthetic"));
        assert_eq!(ObjectType::Metric.asset_kind(), Some("Metric"));
        assert_eq!(ObjectType::Event.asset_kind(), Some("Event"));
        assert_eq!(ObjectType::ServiceLevelObjective.asset_kind(), Some("SLO"));
        assert_eq!(ObjectType::Pipeline.asset_kind(), Some("Pipeline"));
    }
}
