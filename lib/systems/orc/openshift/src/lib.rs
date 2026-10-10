//! # product-openshift
//!
//! Vendor: Red Hat (IBM-owned). **OpenShift Container
//! Platform (OCP)** — enterprise Kubernetes distribution
//! with vendor-shaped extensions on top of upstream
//! [`product-kubernetes`]:
//!
//!   - **Projects** instead of plain Namespaces (Project
//!     extends Namespace with multi-tenancy + quota
//!     defaults).
//!   - **Routes** instead of Ingress (Route is a Red Hat
//!     CRD; Ingress also works).
//!   - **OperatorHub** — Red Hat's curated Operator
//!     marketplace (Operators are CRD + controller pairs
//!     for stateful apps).
//!   - **OpenShift Pipelines / GitOps** — Tekton +
//!     ArgoCD productised.
//!   - **Image Streams + BuildConfigs** — OpenShift-
//!     native image tracking + S2I (Source-to-Image)
//!     builds.
//!   - **`oc` CLI** — superset of `kubectl` with the OCP-
//!     specific verbs (`oc new-app`, `oc rollout`,
//!     `oc adm`, `oc debug`).
//!
//! Editions matter for backup / migration tooling:
//!   - **OCP** — self-managed on customer infrastructure.
//!   - **ROSA** — Red Hat OpenShift Service on AWS
//!     (managed; AWS billing).
//!   - **ARO** — Azure Red Hat OpenShift (managed;
//!     Microsoft billing).
//!   - **OpenShift Dedicated** — Red Hat-managed on
//!     AWS / GCP (Red Hat billing).
//!   - **OKD** — community upstream (CentOS Stream-based).
//!
//! Identity: cluster name + API endpoint + edition.
//! Auth via `oc login` token, kubeconfig with OAuth, or
//! service-account token.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Edition {
    /// Self-managed OCP on customer infrastructure.
    #[default]
    Ocp,
    /// Red Hat OpenShift Service on AWS (managed).
    Rosa,
    /// Azure Red Hat OpenShift (managed).
    Aro,
    /// OpenShift Dedicated (Red Hat-managed on AWS / GCP).
    Dedicated,
    /// OKD — community upstream (CentOS Stream-based).
    Okd,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Auth {
    /// Kubeconfig file — handles OAuth tokens, certs,
    /// AWS IAM, etc. depending on the cluster's auth
    /// providers.
    Kubeconfig { kubeconfig: PathBuf },
    /// `oc login` bearer token — short-lived; refresh
    /// via `oc login` re-run or OAuth refresh-token flow.
    BearerToken { token_env: String },
    /// Service-account token (mounted at
    /// `/var/run/secrets/kubernetes.io/serviceaccount/token`
    /// inside pods).
    ServiceAccount {
        token_path: PathBuf,
        namespace: String,
        ca_cert: Option<PathBuf>,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub cluster_name: String,
    /// API endpoint — `https://api.<cluster>.<base-domain>:6443`.
    pub api_endpoint: String,
    pub edition: Edition,
    pub auth: Auth,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("oc CLI failed ({phase}): exit={exit_code}, stderr={stderr}")]
    OcCliFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("kubectl failed ({phase}): exit={exit_code}, stderr={stderr}")]
    KubectlFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("API HTTP error: {0}")]
    Api(String),
    #[error("auth error (HTTP {status}): {message}")]
    Auth { status: u16, message: String },
    #[error("project `{project}` not found / not authorised")]
    ProjectNotFound { project: String },
    #[error("OperatorHub subscription `{subscription}` failed: {message}")]
    OperatorSubscription {
        subscription: String,
        message: String,
    },
    #[error("Image Stream `{image_stream}` resolution failed: {message}")]
    ImageStream {
        image_stream: String,
        message: String,
    },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-orc-openshift",
    category: "orc",
    vendor: "openshift",
    object_kinds: &[],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Schedulable, asif_entity::KnownCapability::Orchestratable, asif_entity::KnownCapability::WorkloadManageable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Schedule, asif_entity::KnownAction::Orchestrate, asif_entity::KnownAction::ManageWorkload],
    links: &[asif_entity::RelationshipKind::HostedOn],
}}
