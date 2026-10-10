//! # product-eks
//!
//! Vendor: AWS. **Elastic Kubernetes Service** — AWS's
//! managed Kubernetes. Distinct from upstream
//! [`product-kubernetes`] in identity (cluster-name +
//! AWS-account + region) and auth (IAM via the
//! aws-iam-authenticator pattern, mapped to Kubernetes
//! RBAC via the `aws-auth` ConfigMap).
//!
//! Notable EKS vocabulary:
//!   - **Cluster ARN** — `arn:aws:eks:<region>:<account>:
//!     cluster/<name>`.
//!   - **Node groups** — managed (AWS provisions) vs
//!     self-managed (operator provisions); plus
//!     **Fargate profiles** (serverless pods).
//!   - **EKS Add-ons** — AWS-managed installations of
//!     CoreDNS, kube-proxy, VPC CNI, EBS CSI driver, etc.
//!   - **`aws-auth` ConfigMap** — maps IAM principals
//!     to Kubernetes RBAC users/groups (legacy). EKS
//!     access entries (newer API) replace this.
//!   - **Pod Identity** — EKS-native pod-IAM mapping
//!     (newer than IRSA = IAM Roles for Service Accounts).

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Auth {
    /// IAM access key + secret + token-exchange via
    /// aws-iam-authenticator / `aws eks get-token`.
    AccessKey {
        access_key_id_env: String,
        secret_access_key_env: String,
    },
    /// IAM role assumed via STS.
    AssumeRole { role_arn: String },
    /// EC2 / ECS / Lambda instance profile.
    InstanceProfile,
    /// Plain kubeconfig — already contains the
    /// `aws eks get-token` exec credential plugin
    /// invocation.
    Kubeconfig { kubeconfig: PathBuf },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub cluster_name: String,
    pub aws_region: String,
    /// Cluster API endpoint —
    /// `https://<cluster-id>.gr7.<region>.eks.amazonaws.com`.
    pub api_endpoint: String,
    pub auth: Auth,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("AWS EKS API error: {0}")]
    AwsApi(String),
    #[error("kubectl failed ({phase}): exit={exit_code}, stderr={stderr}")]
    KubectlFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("auth error: {0}")]
    Auth(String),
    #[error("cluster `{cluster_name}` not found in `{aws_region}`")]
    ClusterNotFound {
        cluster_name: String,
        aws_region: String,
    },
    #[error("aws-auth ConfigMap entry for `{principal}` missing — check IAM-to-RBAC mapping")]
    AwsAuthMappingMissing { principal: String },
    #[error("EKS access-entry `{entry}` not found")]
    AccessEntryNotFound { entry: String },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-orc-eks",
    category: "orc",
    vendor: "eks",
    object_kinds: &[],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Schedulable, asif_entity::KnownCapability::Orchestratable, asif_entity::KnownCapability::WorkloadManageable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Schedule, asif_entity::KnownAction::Orchestrate, asif_entity::KnownAction::ManageWorkload],
    links: &[asif_entity::RelationshipKind::HostedOn],
}}
