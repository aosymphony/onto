//! # product-s3
//!
//! Vendor: AWS (canonical S3 API). Product-fndn crate for the
//! **generic S3 object-store protocol** — covers AWS S3, MinIO,
//! Ceph RGW, AIStore, SeaweedFS, Garage, OpenIO, Zenko, Storj,
//! Riak CS, LeoFS, Cloudian, and the long tail of S3-compatible
//! providers.
//!
//! ## What lives here
//!
//! * [`profiles`] — the per-provider [`S3Profile`] registry
//!   (addressing style, signing version, default region, feature
//!   flags). Built-in profiles for 12 providers.
//! * [`parsers`] — pure-function XML/JSON parsers for the 6 most
//!   important S3 admin operations and the [`S3Object`] /
//!   [`ListObjectsV2Result`] response types.
//!
//! ## What lives elsewhere
//!
//! * The `S3CompatibleExtractor` (the [`FilesystemExtractor`] impl)
//!   stays in `disc-intn-objstor-s3` because it depends on
//!   `disc-intn-fs-core`'s `FilesystemExtractor` trait + the
//!   `asset::ObjectFilesystemMeta` shape. Once a `s3-extractor` /
//!   `s3-runtime` crate emerges to host the wire layer, both can
//!   move.
//! * `CredentialsRef` lives in `disc-intn-fs-core` (shared
//!   with WebDAV); this crate intentionally doesn't take that dep.

#![forbid(unsafe_code)]

pub mod parsers;
pub mod profiles;

pub use parsers::{
    parse_bucket_encryption, parse_bucket_location, parse_bucket_policy,
    parse_bucket_versioning, parse_lifecycle_config, parse_list_objects_v2,
    EncryptionConfig, LifecycleSummary, ListObjectsV2Result, PolicySummary,
    S3Object, VersioningStatus,
};
pub use profiles::{AddressingStyle, S3Profile, SigningVersion};


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-objstor-s3",
    category: "objstor",
    vendor: "s3",
    object_kinds: &[iasf_entity::AssetKind::Storage(iasf_entity::StorageKind::Bucket)],
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Protectable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Protect, iasf_entity::KnownAction::Pack, iasf_entity::KnownAction::Unpack],
    links: &[iasf_entity::RelationshipKind::HostedOn],
}}
