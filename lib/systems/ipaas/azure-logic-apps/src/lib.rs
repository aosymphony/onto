//! # product-azure-logic-apps
//!
//! Vendor-fndn crate for **Microsoft Azure Logic Apps** — Azure's
//! integration-workflow service. A Logic App (Consumption) is the ARM
//! resource `Microsoft.Logic/workflows`; its body is the Workflow
//! Definition Language (WDL, schema 2016-06-01) that Power Automate
//! cloud flows share.
//!
//! REST API is Azure ARM:
//!   `https://management.azure.com/subscriptions/{sub}[/resourceGroups/{rg}]/providers/Microsoft.Logic/workflows?api-version=2019-05-01`
//! (a list carries each workflow's full `properties.definition`; paging by
//! `nextLink`). Write: `PUT …/workflows/{name}` (201 created, 200 updated).
//!
//! Auth: Azure AD OAuth2 bearer token (scope
//! `https://management.azure.com/.default`) — `HttpServiceAuth::OAuth2 {
//! access_token: Some(..), .. }` or `Bearer { token }`, as for Azure Data
//! Factory. Logic Apps Standard (single-tenant, `Microsoft.Web/sites`
//! workflows) is read from its `workflow.json` files by the lift; its
//! hostruntime API is not wired here.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use asif_entity::HttpServiceAuth as Auth;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// ARM API base. Default `https://management.azure.com` (sovereign
    /// clouds and tests override it).
    #[serde(default = "default_base_url")]
    pub base_url: String,
    /// Azure subscription id.
    pub subscription_id: String,
    /// Resource group; `None` = every Logic App of the subscription.
    #[serde(default)]
    pub resource_group: Option<String>,
    /// ARM API version of `Microsoft.Logic`.
    #[serde(default = "default_api_version")]
    pub api_version: String,
    #[serde(default = "default_timeout_secs")]
    pub timeout_secs: u64,
    pub auth: Auth,
    #[serde(default)]
    pub include_object_types: Vec<ObjectType>,
    /// `$top` of a list call.
    #[serde(default = "default_page_size")]
    pub page_size: u32,
    /// Location written on a created workflow when the record names none.
    #[serde(default)]
    pub location: Option<String>,
}

fn default_base_url() -> String { "https://management.azure.com".to_string() }
fn default_api_version() -> String { "2019-05-01".to_string() }
fn default_timeout_secs() -> u64 { 30 }
fn default_page_size() -> u32 { 100 }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ObjectType {
    /// `Microsoft.Logic/workflows` — the definition.
    Workflow,
    /// `…/workflows/{name}/triggers` — the workflow's triggers.
    Trigger,
    /// `…/workflows/{name}/runs` — run history.
    WorkflowRun,
}

impl ObjectType {
    pub const ALL: &'static [Self] = &[Self::Workflow, Self::Trigger, Self::WorkflowRun];

    /// The ARM path suffix under `…/providers/Microsoft.Logic/` (`{name}`
    /// = the workflow).
    pub fn rest_suffix(&self) -> &'static str {
        match self {
            Self::Workflow => "workflows",
            Self::Trigger => "workflows/{name}/triggers",
            Self::WorkflowRun => "workflows/{name}/runs",
        }
    }

    pub fn asset_kind(&self) -> Option<&'static str> {
        match self {
            Self::Workflow => Some("Definition"),
            Self::Trigger => Some("Event"),
            Self::WorkflowRun => Some("Run"),
        }
    }
}

impl Config {
    /// `{base}/subscriptions/{sub}[/resourceGroups/{rg}]/providers/Microsoft.Logic/workflows`.
    pub fn workflows_url(&self) -> String {
        let base = self.base_url.trim_end_matches('/');
        match self.resource_group.as_deref().filter(|g| !g.is_empty()) {
            Some(rg) => format!("{base}/subscriptions/{}/resourceGroups/{rg}/providers/Microsoft.Logic/workflows", self.subscription_id),
            None => format!("{base}/subscriptions/{}/providers/Microsoft.Logic/workflows", self.subscription_id),
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("logic-apps transport: {0}")] Transport(String),
    #[error("logic-apps http {status}: {message}")] HttpStatus { status: u16, message: String },
    #[error("logic-apps auth rejected: {0}")] AuthRejected(String),
    #[error("logic-apps response decode: {0}")] Decode(String),
}

// ── ontology registration ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-ipaas-azure-logic-apps",
    category: "ipaas",
    vendor: "azure-logic-apps",
    object_kinds: &[asif_entity::AssetKind::Application(asif_entity::ApplicationKind::Workflow(asif_entity::WorkflowKind::Definition))],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Extractable, asif_entity::KnownCapability::Migratable, asif_entity::KnownCapability::Schedulable, asif_entity::KnownCapability::Orchestratable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Extract, asif_entity::KnownAction::Migrate, asif_entity::KnownAction::Schedule, asif_entity::KnownAction::Orchestrate],
    links: &[asif_entity::RelationshipKind::HostedOn],
}}

#[cfg(test)]
mod default_pins {
    use super::*;
    #[test]
    fn defaults_hold() {
        assert_eq!(default_base_url(), "https://management.azure.com");
        assert_eq!(default_api_version(), "2019-05-01");
        assert_eq!(default_timeout_secs(), 30);
        assert_eq!(default_page_size(), 100);
    }
}

#[cfg(test)]
mod mapping_pins {
    use super::*;
    #[test]
    fn tables_are_exact() {
        assert_eq!(ObjectType::Workflow.rest_suffix(), "workflows");
        assert_eq!(ObjectType::Trigger.rest_suffix(), "workflows/{name}/triggers");
        assert_eq!(ObjectType::WorkflowRun.rest_suffix(), "workflows/{name}/runs");
        assert_eq!(ObjectType::Workflow.asset_kind(), Some("Definition"));
        assert_eq!(ObjectType::Trigger.asset_kind(), Some("Event"));
        assert_eq!(ObjectType::WorkflowRun.asset_kind(), Some("Run"));
    }
    #[test]
    fn urls_scope_by_resource_group() {
        let mut c: Config = serde_json::from_str(r#"{"subscription_id":"s1","auth":{"kind":"bearer","token":"t"}}"#).unwrap();
        assert_eq!(c.workflows_url(), "https://management.azure.com/subscriptions/s1/providers/Microsoft.Logic/workflows");
        c.resource_group = Some("rg1".into());
        assert_eq!(c.workflows_url(), "https://management.azure.com/subscriptions/s1/resourceGroups/rg1/providers/Microsoft.Logic/workflows");
    }
}
