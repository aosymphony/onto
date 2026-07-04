//! Configuration profiles for S3-compatible object stores.
//!
//! Each profile records the quirks of a specific provider's S3
//! implementation: addressing style (path-style vs virtual-host-style),
//! signing version (SigV4 vs SigV2), default region, default port,
//! and TLS expectations. The generic [`crate::S3CompatibleExtractor`]
//! consults the profile to know how to talk to a given endpoint.
//!
//! ## Built-in profiles
//!
//! | Profile | Provider |
//! |---|---|
//! | `aws_s3` | Amazon S3 |
//! | `minio` | MinIO |
//! | `ceph_rgw` | Ceph RADOS Gateway |
//! | `aistore` | NVIDIA AIStore S3 endpoint |
//! | `seaweedfs` | SeaweedFS |
//! | `garage` | Deuxfleurs Garage |
//! | `openio` | OpenIO SDS |
//! | `zenko` | Scality Zenko CloudServer |
//! | `storj` | Storj DCS S3 Gateway |
//! | `riak_cs` | Riak CS |
//! | `leofs` | LeoFS |
//! | `cloudian` | Cloudian HyperStore |

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AddressingStyle {
    /// `https://endpoint/bucket/key` — works for any DNS name
    Path,
    /// `https://bucket.endpoint/key` — requires bucket-as-subdomain DNS
    VirtualHost,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SigningVersion {
    /// AWS Signature Version 4 — modern default for AWS, MinIO, Ceph RGW, AIStore.
    V4,
    /// AWS Signature Version 2 — legacy, used by older Riak CS / LeoFS.
    V2,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct S3Profile {
    /// Stable identifier — `"aws_s3"`, `"minio"`, etc.
    pub provider: String,
    /// Human-readable name.
    pub display_name: String,
    /// Default region if the user doesn't specify one.
    pub default_region: String,
    /// Path-style or virtual-host addressing.
    pub addressing_style: AddressingStyle,
    /// SigV4 or SigV2.
    pub signing_version: SigningVersion,
    /// Whether the provider supports `GetBucketEncryption` (some
    /// older S3-compatible stores don't).
    pub supports_get_bucket_encryption: bool,
    /// Whether the provider supports `GetBucketLifecycleConfiguration`.
    pub supports_lifecycle: bool,
    /// Whether the provider supports `GetBucketVersioning`.
    pub supports_versioning: bool,
    /// Notes for human readers.
    pub notes: String,
}

impl S3Profile {
    pub fn aws_s3() -> Self {
        Self {
            provider: "aws_s3".into(),
            display_name: "Amazon S3".into(),
            default_region: "us-east-1".into(),
            addressing_style: AddressingStyle::VirtualHost,
            signing_version: SigningVersion::V4,
            supports_get_bucket_encryption: true,
            supports_lifecycle: true,
            supports_versioning: true,
            notes: "Canonical S3. Region is required for SigV4.".into(),
        }
    }

    pub fn minio() -> Self {
        Self {
            provider: "minio".into(),
            display_name: "MinIO".into(),
            default_region: "us-east-1".into(),
            addressing_style: AddressingStyle::Path,
            signing_version: SigningVersion::V4,
            supports_get_bucket_encryption: true,
            supports_lifecycle: true,
            supports_versioning: true,
            notes: "MinIO uses path-style by default. Bucket-level encryption \
                    works but tier config is via the admin API, not S3."
                .into(),
        }
    }

    pub fn ceph_rgw() -> Self {
        Self {
            provider: "ceph_rgw".into(),
            display_name: "Ceph RADOS Gateway".into(),
            default_region: "default".into(),
            addressing_style: AddressingStyle::Path,
            signing_version: SigningVersion::V4,
            supports_get_bucket_encryption: true,
            supports_lifecycle: true,
            supports_versioning: true,
            notes: "Ceph RGW exposes bucket-to-pool mapping via radosgw-admin, \
                    not the S3 API. Use ao-discover-fs-ceph-rgw for full coverage."
                .into(),
        }
    }

    pub fn aistore() -> Self {
        Self {
            provider: "aistore".into(),
            display_name: "NVIDIA AIStore (S3 endpoint)".into(),
            default_region: "us-east-1".into(),
            addressing_style: AddressingStyle::Path,
            signing_version: SigningVersion::V4,
            supports_get_bucket_encryption: false,
            supports_lifecycle: false,
            supports_versioning: false,
            notes: "AIStore's S3 endpoint covers basic operations only. Use \
                    ao-discover-fs-object-aistore for cluster topology, target \
                    nodes, mountpaths, EC config, and dataset metadata."
                .into(),
        }
    }

    pub fn seaweedfs() -> Self {
        Self {
            provider: "seaweedfs".into(),
            display_name: "SeaweedFS".into(),
            default_region: "us-east-1".into(),
            addressing_style: AddressingStyle::Path,
            signing_version: SigningVersion::V4,
            supports_get_bucket_encryption: false,
            supports_lifecycle: false,
            supports_versioning: false,
            notes: "SeaweedFS S3 gateway covers core operations. Filer-specific \
                    metadata (replication strategy, volume placement) is via \
                    the Filer HTTP API."
                .into(),
        }
    }

    pub fn garage() -> Self {
        Self {
            provider: "garage".into(),
            display_name: "Deuxfleurs Garage".into(),
            default_region: "garage".into(),
            addressing_style: AddressingStyle::Path,
            signing_version: SigningVersion::V4,
            supports_get_bucket_encryption: false,
            supports_lifecycle: true,
            supports_versioning: false,
            notes: "Garage is geo-distributed by design. Region typically \
                    matches the Garage cluster name."
                .into(),
        }
    }

    pub fn openio() -> Self {
        Self {
            provider: "openio".into(),
            display_name: "OpenIO SDS".into(),
            default_region: "us-east-1".into(),
            addressing_style: AddressingStyle::Path,
            signing_version: SigningVersion::V4,
            supports_get_bucket_encryption: false,
            supports_lifecycle: false,
            supports_versioning: true,
            notes: "OpenIO SDS supports basic versioning. Lifecycle requires \
                    a separate openio-events service."
                .into(),
        }
    }

    pub fn zenko() -> Self {
        Self {
            provider: "zenko".into(),
            display_name: "Scality Zenko CloudServer".into(),
            default_region: "us-east-1".into(),
            addressing_style: AddressingStyle::VirtualHost,
            signing_version: SigningVersion::V4,
            supports_get_bucket_encryption: true,
            supports_lifecycle: true,
            supports_versioning: true,
            notes: "Zenko aims to be a strict superset of AWS S3. Multi-cloud \
                    replication is via the Zenko CloudData layer (separate API)."
                .into(),
        }
    }

    pub fn storj() -> Self {
        Self {
            provider: "storj".into(),
            display_name: "Storj DCS S3 Gateway".into(),
            default_region: "global".into(),
            addressing_style: AddressingStyle::Path,
            signing_version: SigningVersion::V4,
            supports_get_bucket_encryption: false,
            supports_lifecycle: false,
            supports_versioning: false,
            notes: "Storj is decentralized — encryption is client-side, \
                    region is meaningless (global object placement). \
                    Lifecycle/versioning not yet supported by the gateway."
                .into(),
        }
    }

    pub fn riak_cs() -> Self {
        Self {
            provider: "riak_cs".into(),
            display_name: "Riak CS".into(),
            default_region: "us-east-1".into(),
            addressing_style: AddressingStyle::Path,
            signing_version: SigningVersion::V2,
            supports_get_bucket_encryption: false,
            supports_lifecycle: false,
            supports_versioning: false,
            notes: "Riak CS is end-of-life but still in production at some \
                    sites. Uses SigV2 signing, no encryption / lifecycle / \
                    versioning support."
                .into(),
        }
    }

    pub fn leofs() -> Self {
        Self {
            provider: "leofs".into(),
            display_name: "LeoFS".into(),
            default_region: "us-east-1".into(),
            addressing_style: AddressingStyle::Path,
            signing_version: SigningVersion::V2,
            supports_get_bucket_encryption: false,
            supports_lifecycle: false,
            supports_versioning: false,
            notes: "LeoFS is uncommon outside Japanese deployments. SigV2 only, \
                    minimal S3 surface area."
                .into(),
        }
    }

    pub fn cloudian() -> Self {
        Self {
            provider: "cloudian".into(),
            display_name: "Cloudian HyperStore".into(),
            default_region: "us-east-1".into(),
            addressing_style: AddressingStyle::Path,
            signing_version: SigningVersion::V4,
            supports_get_bucket_encryption: true,
            supports_lifecycle: true,
            supports_versioning: true,
            notes: "Cloudian is proprietary but widely deployed in service-provider \
                    environments. Full S3 surface area + a separate admin API."
                .into(),
        }
    }

    /// Look up a profile by provider identifier. Returns `None` if
    /// the provider name is unknown.
    pub fn lookup(provider: &str) -> Option<Self> {
        match provider {
            "aws_s3" | "aws" | "s3" => Some(Self::aws_s3()),
            "minio" => Some(Self::minio()),
            "ceph_rgw" | "ceph" | "rgw" => Some(Self::ceph_rgw()),
            "aistore" | "ais" => Some(Self::aistore()),
            "seaweedfs" | "seaweed" => Some(Self::seaweedfs()),
            "garage" => Some(Self::garage()),
            "openio" | "openio_sds" => Some(Self::openio()),
            "zenko" | "scality_zenko" => Some(Self::zenko()),
            "storj" | "storj_dcs" => Some(Self::storj()),
            "riak_cs" | "riak" => Some(Self::riak_cs()),
            "leofs" => Some(Self::leofs()),
            "cloudian" | "cloudian_hyperstore" => Some(Self::cloudian()),
            _ => None,
        }
    }

    /// Return all built-in profiles.
    pub fn all_builtin() -> Vec<Self> {
        vec![
            Self::aws_s3(),
            Self::minio(),
            Self::ceph_rgw(),
            Self::aistore(),
            Self::seaweedfs(),
            Self::garage(),
            Self::openio(),
            Self::zenko(),
            Self::storj(),
            Self::riak_cs(),
            Self::leofs(),
            Self::cloudian(),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lookup_aws_s3() {
        let p = S3Profile::lookup("aws_s3").unwrap();
        assert_eq!(p.signing_version, SigningVersion::V4);
        assert_eq!(p.addressing_style, AddressingStyle::VirtualHost);
    }

    #[test]
    fn lookup_minio() {
        let p = S3Profile::lookup("minio").unwrap();
        assert_eq!(p.addressing_style, AddressingStyle::Path);
    }

    #[test]
    fn lookup_riak_uses_sigv2() {
        let p = S3Profile::lookup("riak_cs").unwrap();
        assert_eq!(p.signing_version, SigningVersion::V2);
    }

    #[test]
    fn lookup_leofs_uses_sigv2() {
        let p = S3Profile::lookup("leofs").unwrap();
        assert_eq!(p.signing_version, SigningVersion::V2);
    }

    #[test]
    fn lookup_unknown_returns_none() {
        assert!(S3Profile::lookup("nonexistent").is_none());
    }

    #[test]
    fn lookup_aliases_resolve() {
        // "aws" should map to aws_s3
        assert_eq!(
            S3Profile::lookup("aws").unwrap().provider,
            S3Profile::lookup("aws_s3").unwrap().provider
        );
        // "rgw" should map to ceph_rgw
        assert_eq!(
            S3Profile::lookup("rgw").unwrap().provider,
            S3Profile::lookup("ceph_rgw").unwrap().provider
        );
        // "ais" should map to aistore
        assert_eq!(
            S3Profile::lookup("ais").unwrap().provider,
            S3Profile::lookup("aistore").unwrap().provider
        );
    }

    #[test]
    fn all_builtin_count() {
        assert_eq!(S3Profile::all_builtin().len(), 12);
    }

    #[test]
    fn aistore_does_not_support_encryption() {
        let p = S3Profile::aistore();
        assert!(!p.supports_get_bucket_encryption);
        assert!(!p.supports_lifecycle);
    }

    #[test]
    fn cloudian_supports_full_feature_set() {
        let p = S3Profile::cloudian();
        assert!(p.supports_get_bucket_encryption);
        assert!(p.supports_lifecycle);
        assert!(p.supports_versioning);
    }

    #[test]
    fn serde_roundtrip() {
        let p = S3Profile::minio();
        let json = serde_json::to_string(&p).unwrap();
        let back: S3Profile = serde_json::from_str(&json).unwrap();
        assert_eq!(p, back);
    }
}
