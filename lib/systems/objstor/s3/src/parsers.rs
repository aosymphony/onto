//! XML response parsers for S3 admin operations.
//!
//! Each parser takes an XML body (as `&str`) and produces a typed
//! struct. The parsers use `quick-xml` in serde mode for the
//! straightforward cases and a hand-written walker for cases where
//! the XML namespace prefixes get in the way.
//!
//! All parsers are pure functions over strings, so the test suite
//! exercises them against captured fixture XML without needing any
//! HTTP machinery.
//!
//! ## Operations covered
//!
//! | Operation | Function | Returns |
//! |---|---|---|
//! | `GetBucketLocation` | [`parse_bucket_location`] | region string |
//! | `GetBucketVersioning` | [`parse_bucket_versioning`] | enabled / suspended / unset |
//! | `GetBucketEncryption` | [`parse_bucket_encryption`] | SSE algorithm + KMS key id |
//! | `GetBucketLifecycleConfiguration` | [`parse_lifecycle_config`] | rule count + summary |
//! | `GetBucketPolicy` | [`parse_bucket_policy`] | policy JSON (S3 returns JSON, not XML, despite being a "GetXxx" op) |
//! | `ListObjectsV2` | [`parse_list_objects_v2`] | object list + continuation token |

use serde::Deserialize;

// ─────────────────────────────────────────────────────────────────
// GetBucketLocation
// ─────────────────────────────────────────────────────────────────

/// Parse a `GetBucketLocation` response.
///
/// Format (S3 reference):
/// ```xml
/// <?xml version="1.0" encoding="UTF-8"?>
/// <LocationConstraint xmlns="http://s3.amazonaws.com/docs/2006-03-01/">eu-central-1</LocationConstraint>
/// ```
///
/// Special cases:
/// - Empty body or `<LocationConstraint/>` means `us-east-1` (S3
///   historical quirk — `us-east-1` is the only region that responds
///   with no constraint string).
/// - MinIO and Ceph RGW typically return their configured region as a
///   plain string regardless of the value of the AWS region tag.
pub fn parse_bucket_location(xml: &str) -> String {
    // Find the <LocationConstraint open tag (with or without attrs)
    let open_tag_start = match xml.find("<LocationConstraint") {
        Some(p) => p,
        None => return "us-east-1".to_string(),
    };
    let after_open_marker = &xml[open_tag_start..];
    let open_tag_end = match after_open_marker.find('>') {
        Some(p) => p,
        None => return "us-east-1".to_string(),
    };
    let after_open = &after_open_marker[open_tag_end + 1..];
    let close_pos = match after_open.find("</LocationConstraint>") {
        Some(p) => p,
        None => return "us-east-1".to_string(),
    };
    let inner = after_open[..close_pos].trim();
    if inner.is_empty() {
        "us-east-1".to_string()
    } else {
        inner.to_string()
    }
}

// ─────────────────────────────────────────────────────────────────
// GetBucketVersioning
// ─────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VersioningStatus {
    Unset,
    Enabled,
    Suspended,
}

/// Parse a `GetBucketVersioning` response.
///
/// Format:
/// ```xml
/// <VersioningConfiguration xmlns="...">
///   <Status>Enabled</Status>
///   <MfaDelete>Disabled</MfaDelete>
/// </VersioningConfiguration>
/// ```
///
/// If `<Status>` is absent, versioning has never been configured →
/// `Unset`. Otherwise it's `Enabled` or `Suspended` per the spec.
pub fn parse_bucket_versioning(xml: &str) -> VersioningStatus {
    if let Some(start) = xml.find("<Status>") {
        let after = &xml[start + 8..];
        if let Some(end) = after.find("</Status>") {
            let value = after[..end].trim();
            match value {
                "Enabled" => return VersioningStatus::Enabled,
                "Suspended" => return VersioningStatus::Suspended,
                _ => return VersioningStatus::Unset,
            }
        }
    }
    VersioningStatus::Unset
}

// ─────────────────────────────────────────────────────────────────
// GetBucketEncryption
// ─────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq)]
pub struct EncryptionConfig {
    /// `"AES256"`, `"aws:kms"`, `"aws:kms:dsse"`, or other future
    /// algorithm name.
    pub sse_algorithm: String,
    /// KMS key ARN if encryption is `aws:kms`. None otherwise.
    pub kms_key_id: Option<String>,
    /// Whether bucket-level encryption is enabled (true if the
    /// configuration document contains any rule with an SSE algorithm).
    pub enabled: bool,
}

/// Parse a `GetBucketEncryption` response.
///
/// Format:
/// ```xml
/// <ServerSideEncryptionConfiguration>
///   <Rule>
///     <ApplyServerSideEncryptionByDefault>
///       <SSEAlgorithm>aws:kms</SSEAlgorithm>
///       <KMSMasterKeyID>arn:aws:kms:...</KMSMasterKeyID>
///     </ApplyServerSideEncryptionByDefault>
///     <BucketKeyEnabled>true</BucketKeyEnabled>
///   </Rule>
/// </ServerSideEncryptionConfiguration>
/// ```
pub fn parse_bucket_encryption(xml: &str) -> EncryptionConfig {
    let sse_algorithm = extract_inner_text(xml, "SSEAlgorithm").unwrap_or_default();
    let kms_key_id = extract_inner_text(xml, "KMSMasterKeyID");
    EncryptionConfig {
        enabled: !sse_algorithm.is_empty(),
        sse_algorithm,
        kms_key_id,
    }
}

// ─────────────────────────────────────────────────────────────────
// GetBucketLifecycleConfiguration
// ─────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq)]
pub struct LifecycleSummary {
    /// Number of `<Rule>` elements in the configuration.
    pub rule_count: u32,
    /// Whether any rule has `<Expiration>` set.
    pub has_expiration: bool,
    /// Whether any rule has `<Transition>` (storage class transitions).
    pub has_transition: bool,
    /// Whether any rule has `<NoncurrentVersionExpiration>`.
    pub has_noncurrent_expiration: bool,
}

/// Parse a `GetBucketLifecycleConfiguration` response — produces a
/// summary rather than the full rule structure (the full structure
/// is too complex to be useful in a discoverer's per-bucket inventory).
pub fn parse_lifecycle_config(xml: &str) -> LifecycleSummary {
    let rule_count = xml.matches("<Rule>").count() as u32;
    let has_expiration = xml.contains("<Expiration>") || xml.contains("<Expiration ");
    let has_transition = xml.contains("<Transition>") || xml.contains("<Transition ");
    let has_noncurrent_expiration = xml.contains("<NoncurrentVersionExpiration>")
        || xml.contains("<NoncurrentVersionExpiration ");
    LifecycleSummary {
        rule_count,
        has_expiration,
        has_transition,
        has_noncurrent_expiration,
    }
}

// ─────────────────────────────────────────────────────────────────
// GetBucketPolicy (returns JSON, not XML)
// ─────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq)]
pub struct PolicySummary {
    /// Number of statements in the policy.
    pub statement_count: u32,
    /// Whether any statement has `Effect: "Allow"` and a wildcard
    /// principal (`"*"` or `{"AWS": "*"}`).
    pub has_public_allow: bool,
    /// Whether any statement has `Effect: "Deny"`.
    pub has_explicit_deny: bool,
    /// The complete policy JSON, parsed and re-serialized for
    /// canonical comparison.
    pub policy_json: serde_json::Value,
}

/// Parse a bucket policy JSON document.
///
/// Bucket policies are AWS IAM policy documents:
/// ```json
/// {
///   "Version": "2012-10-17",
///   "Statement": [
///     { "Effect": "Allow", "Principal": "*", "Action": "s3:GetObject", "Resource": "..." }
///   ]
/// }
/// ```
pub fn parse_bucket_policy(json_str: &str) -> Result<PolicySummary, serde_json::Error> {
    let value: serde_json::Value = serde_json::from_str(json_str)?;
    let statements = value
        .get("Statement")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    let statement_count = statements.len() as u32;

    let mut has_public_allow = false;
    let mut has_explicit_deny = false;
    for stmt in &statements {
        let effect = stmt.get("Effect").and_then(|v| v.as_str()).unwrap_or("");
        if effect == "Deny" {
            has_explicit_deny = true;
        }
        if effect == "Allow" {
            let principal = stmt.get("Principal");
            let is_wildcard = match principal {
                Some(serde_json::Value::String(s)) => s == "*",
                Some(serde_json::Value::Object(obj)) => obj.values().any(|v| match v {
                    serde_json::Value::String(s) => s == "*",
                    serde_json::Value::Array(arr) => {
                        arr.iter().any(|x| x.as_str() == Some("*"))
                    }
                    _ => false,
                }),
                _ => false,
            };
            if is_wildcard {
                has_public_allow = true;
            }
        }
    }

    Ok(PolicySummary {
        statement_count,
        has_public_allow,
        has_explicit_deny,
        policy_json: value,
    })
}

// ─────────────────────────────────────────────────────────────────
// ListObjectsV2
// ─────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq)]
pub struct ListObjectsV2Result {
    pub bucket: String,
    pub key_count: u32,
    pub max_keys: u32,
    pub is_truncated: bool,
    pub continuation_token: Option<String>,
    pub next_continuation_token: Option<String>,
    pub prefix: Option<String>,
    pub objects: Vec<S3Object>,
    pub common_prefixes: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct S3Object {
    pub key: String,
    pub size: u64,
    pub etag: String,
    pub last_modified: String,
    pub storage_class: Option<String>,
}

#[derive(Debug, Deserialize)]
struct RawListBucketResult {
    #[serde(rename = "Name", default)]
    name: String,
    #[serde(rename = "Prefix", default)]
    prefix: Option<String>,
    #[serde(rename = "KeyCount", default)]
    key_count: u32,
    #[serde(rename = "MaxKeys", default)]
    max_keys: u32,
    #[serde(rename = "IsTruncated", default)]
    is_truncated: bool,
    #[serde(rename = "ContinuationToken", default)]
    continuation_token: Option<String>,
    #[serde(rename = "NextContinuationToken", default)]
    next_continuation_token: Option<String>,
    #[serde(rename = "Contents", default)]
    contents: Vec<RawContent>,
    #[serde(rename = "CommonPrefixes", default)]
    common_prefixes: Vec<RawCommonPrefix>,
}

#[derive(Debug, Deserialize)]
struct RawContent {
    #[serde(rename = "Key", default)]
    key: String,
    #[serde(rename = "Size", default)]
    size: u64,
    #[serde(rename = "ETag", default)]
    etag: String,
    #[serde(rename = "LastModified", default)]
    last_modified: String,
    #[serde(rename = "StorageClass", default)]
    storage_class: Option<String>,
}

#[derive(Debug, Deserialize)]
struct RawCommonPrefix {
    #[serde(rename = "Prefix", default)]
    prefix: String,
}

/// Parse a `ListObjectsV2` response.
///
/// Format:
/// ```xml
/// <?xml version="1.0" encoding="UTF-8"?>
/// <ListBucketResult xmlns="http://s3.amazonaws.com/docs/2006-03-01/">
///   <Name>my-bucket</Name>
///   <Prefix></Prefix>
///   <KeyCount>2</KeyCount>
///   <MaxKeys>1000</MaxKeys>
///   <IsTruncated>false</IsTruncated>
///   <Contents>
///     <Key>logs/2026-04-07.log</Key>
///     <LastModified>2026-04-07T12:00:00.000Z</LastModified>
///     <ETag>"abc123"</ETag>
///     <Size>1024</Size>
///     <StorageClass>STANDARD</StorageClass>
///   </Contents>
///   ...
/// </ListBucketResult>
/// ```
pub fn parse_list_objects_v2(xml: &str) -> Result<ListObjectsV2Result, String> {
    let raw: RawListBucketResult = quick_xml::de::from_str(xml)
        .map_err(|e| format!("ListObjectsV2 XML parse failed: {}", e))?;
    Ok(ListObjectsV2Result {
        bucket: raw.name,
        key_count: raw.key_count,
        max_keys: raw.max_keys,
        is_truncated: raw.is_truncated,
        continuation_token: raw.continuation_token,
        next_continuation_token: raw.next_continuation_token,
        prefix: raw.prefix,
        objects: raw
            .contents
            .into_iter()
            .map(|c| S3Object {
                key: c.key,
                size: c.size,
                etag: c.etag,
                last_modified: c.last_modified,
                storage_class: c.storage_class,
            })
            .collect(),
        common_prefixes: raw
            .common_prefixes
            .into_iter()
            .map(|cp| cp.prefix)
            .collect(),
    })
}

// ─────────────────────────────────────────────────────────────────
// Internal helper
// ─────────────────────────────────────────────────────────────────

/// Extract the text content of the first occurrence of `<tag>...</tag>`
/// in `xml`. Returns `None` if not found. Hand-rolled because the
/// callers want the simplest-possible behaviour without dragging in a
/// full DOM.
fn extract_inner_text(xml: &str, tag: &str) -> Option<String> {
    let open = format!("<{}>", tag);
    let close = format!("</{}>", tag);
    let start = xml.find(&open)?;
    let after = &xml[start + open.len()..];
    let end = after.find(&close)?;
    let value = after[..end].trim();
    if value.is_empty() {
        None
    } else {
        Some(value.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // ── parse_bucket_location ──────────────────────────────────

    #[test]
    fn location_eu_central_1() {
        let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<LocationConstraint xmlns="http://s3.amazonaws.com/docs/2006-03-01/">eu-central-1</LocationConstraint>"#;
        assert_eq!(parse_bucket_location(xml), "eu-central-1");
    }

    #[test]
    fn location_us_east_1_empty_response() {
        let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<LocationConstraint xmlns="http://s3.amazonaws.com/docs/2006-03-01/"></LocationConstraint>"#;
        assert_eq!(parse_bucket_location(xml), "us-east-1");
    }

    #[test]
    fn location_minio_us_east_1() {
        // MinIO returns the configured region literally
        let xml = r#"<LocationConstraint>us-east-1</LocationConstraint>"#;
        assert_eq!(parse_bucket_location(xml), "us-east-1");
    }

    // ── parse_bucket_versioning ────────────────────────────────

    #[test]
    fn versioning_enabled() {
        let xml = r#"<VersioningConfiguration xmlns="http://s3.amazonaws.com/docs/2006-03-01/">
  <Status>Enabled</Status>
</VersioningConfiguration>"#;
        assert_eq!(parse_bucket_versioning(xml), VersioningStatus::Enabled);
    }

    #[test]
    fn versioning_suspended() {
        let xml = r#"<VersioningConfiguration><Status>Suspended</Status></VersioningConfiguration>"#;
        assert_eq!(parse_bucket_versioning(xml), VersioningStatus::Suspended);
    }

    #[test]
    fn versioning_unset() {
        let xml = r#"<VersioningConfiguration></VersioningConfiguration>"#;
        assert_eq!(parse_bucket_versioning(xml), VersioningStatus::Unset);
    }

    // ── parse_bucket_encryption ────────────────────────────────

    #[test]
    fn encryption_aes256() {
        let xml = r#"<ServerSideEncryptionConfiguration>
  <Rule>
    <ApplyServerSideEncryptionByDefault>
      <SSEAlgorithm>AES256</SSEAlgorithm>
    </ApplyServerSideEncryptionByDefault>
  </Rule>
</ServerSideEncryptionConfiguration>"#;
        let cfg = parse_bucket_encryption(xml);
        assert_eq!(cfg.sse_algorithm, "AES256");
        assert_eq!(cfg.kms_key_id, None);
        assert!(cfg.enabled);
    }

    #[test]
    fn encryption_kms() {
        let xml = r#"<ServerSideEncryptionConfiguration>
  <Rule>
    <ApplyServerSideEncryptionByDefault>
      <SSEAlgorithm>aws:kms</SSEAlgorithm>
      <KMSMasterKeyID>arn:aws:kms:eu-central-1:123456789012:key/abc-def</KMSMasterKeyID>
    </ApplyServerSideEncryptionByDefault>
    <BucketKeyEnabled>true</BucketKeyEnabled>
  </Rule>
</ServerSideEncryptionConfiguration>"#;
        let cfg = parse_bucket_encryption(xml);
        assert_eq!(cfg.sse_algorithm, "aws:kms");
        assert_eq!(
            cfg.kms_key_id,
            Some("arn:aws:kms:eu-central-1:123456789012:key/abc-def".to_string())
        );
        assert!(cfg.enabled);
    }

    #[test]
    fn encryption_disabled_when_no_rule() {
        let xml = r#"<ServerSideEncryptionConfiguration></ServerSideEncryptionConfiguration>"#;
        let cfg = parse_bucket_encryption(xml);
        assert_eq!(cfg.sse_algorithm, "");
        assert!(!cfg.enabled);
    }

    // ── parse_lifecycle_config ─────────────────────────────────

    #[test]
    fn lifecycle_two_rules_with_expiration_and_transition() {
        let xml = r#"<LifecycleConfiguration>
  <Rule>
    <ID>archive-old-logs</ID>
    <Status>Enabled</Status>
    <Filter><Prefix>logs/</Prefix></Filter>
    <Transition>
      <Days>30</Days>
      <StorageClass>GLACIER</StorageClass>
    </Transition>
    <Expiration>
      <Days>365</Days>
    </Expiration>
  </Rule>
  <Rule>
    <ID>cleanup-incomplete-uploads</ID>
    <Status>Enabled</Status>
    <NoncurrentVersionExpiration>
      <NoncurrentDays>90</NoncurrentDays>
    </NoncurrentVersionExpiration>
  </Rule>
</LifecycleConfiguration>"#;
        let summary = parse_lifecycle_config(xml);
        assert_eq!(summary.rule_count, 2);
        assert!(summary.has_expiration);
        assert!(summary.has_transition);
        assert!(summary.has_noncurrent_expiration);
    }

    #[test]
    fn lifecycle_no_rules() {
        let xml = r#"<LifecycleConfiguration></LifecycleConfiguration>"#;
        let summary = parse_lifecycle_config(xml);
        assert_eq!(summary.rule_count, 0);
        assert!(!summary.has_expiration);
    }

    // ── parse_bucket_policy ────────────────────────────────────

    #[test]
    fn policy_public_read() {
        let json = r#"{
  "Version": "2012-10-17",
  "Statement": [
    {
      "Sid": "PublicReadGetObject",
      "Effect": "Allow",
      "Principal": "*",
      "Action": "s3:GetObject",
      "Resource": "arn:aws:s3:::my-public-bucket/*"
    }
  ]
}"#;
        let summary = parse_bucket_policy(json).unwrap();
        assert_eq!(summary.statement_count, 1);
        assert!(summary.has_public_allow);
        assert!(!summary.has_explicit_deny);
    }

    #[test]
    fn policy_with_aws_principal_wildcard() {
        let json = r#"{
  "Version": "2012-10-17",
  "Statement": [
    {
      "Effect": "Allow",
      "Principal": { "AWS": "*" },
      "Action": "s3:GetObject",
      "Resource": "arn:aws:s3:::bucket/*"
    }
  ]
}"#;
        let summary = parse_bucket_policy(json).unwrap();
        assert!(summary.has_public_allow);
    }

    #[test]
    fn policy_with_explicit_deny() {
        let json = r#"{
  "Version": "2012-10-17",
  "Statement": [
    {
      "Effect": "Allow",
      "Principal": { "AWS": "arn:aws:iam::123456789012:root" },
      "Action": "*",
      "Resource": "*"
    },
    {
      "Effect": "Deny",
      "Principal": "*",
      "Action": "s3:DeleteBucket",
      "Resource": "*"
    }
  ]
}"#;
        let summary = parse_bucket_policy(json).unwrap();
        assert_eq!(summary.statement_count, 2);
        assert!(!summary.has_public_allow);
        assert!(summary.has_explicit_deny);
    }

    #[test]
    fn policy_invalid_json_returns_error() {
        let json = "not valid json";
        assert!(parse_bucket_policy(json).is_err());
    }

    // ── parse_list_objects_v2 ──────────────────────────────────

    #[test]
    fn list_objects_v2_basic() {
        let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<ListBucketResult xmlns="http://s3.amazonaws.com/docs/2006-03-01/">
  <Name>my-bucket</Name>
  <Prefix></Prefix>
  <KeyCount>2</KeyCount>
  <MaxKeys>1000</MaxKeys>
  <IsTruncated>false</IsTruncated>
  <Contents>
    <Key>logs/2026-04-07.log</Key>
    <LastModified>2026-04-07T12:00:00.000Z</LastModified>
    <ETag>"abc123"</ETag>
    <Size>1024</Size>
    <StorageClass>STANDARD</StorageClass>
  </Contents>
  <Contents>
    <Key>logs/2026-04-08.log</Key>
    <LastModified>2026-04-08T12:00:00.000Z</LastModified>
    <ETag>"def456"</ETag>
    <Size>2048</Size>
    <StorageClass>STANDARD</StorageClass>
  </Contents>
</ListBucketResult>"#;
        let result = parse_list_objects_v2(xml).unwrap();
        assert_eq!(result.bucket, "my-bucket");
        assert_eq!(result.key_count, 2);
        assert_eq!(result.max_keys, 1000);
        assert!(!result.is_truncated);
        assert_eq!(result.objects.len(), 2);
        assert_eq!(result.objects[0].key, "logs/2026-04-07.log");
        assert_eq!(result.objects[0].size, 1024);
        assert_eq!(result.objects[1].size, 2048);
    }

    #[test]
    fn list_objects_v2_truncated_with_continuation() {
        let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<ListBucketResult xmlns="http://s3.amazonaws.com/docs/2006-03-01/">
  <Name>big-bucket</Name>
  <KeyCount>1000</KeyCount>
  <MaxKeys>1000</MaxKeys>
  <IsTruncated>true</IsTruncated>
  <NextContinuationToken>1ueGcxLPRx1Tr/XYExHnhbYLgveDs2J/wm36Hy4vbOwM=</NextContinuationToken>
  <Contents>
    <Key>page-1/object-1</Key>
    <LastModified>2026-01-01T00:00:00.000Z</LastModified>
    <ETag>"a"</ETag>
    <Size>100</Size>
    <StorageClass>STANDARD</StorageClass>
  </Contents>
</ListBucketResult>"#;
        let result = parse_list_objects_v2(xml).unwrap();
        assert!(result.is_truncated);
        assert_eq!(
            result.next_continuation_token,
            Some("1ueGcxLPRx1Tr/XYExHnhbYLgveDs2J/wm36Hy4vbOwM=".to_string())
        );
    }

    #[test]
    fn list_objects_v2_with_common_prefixes() {
        let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<ListBucketResult xmlns="http://s3.amazonaws.com/docs/2006-03-01/">
  <Name>prefixed-bucket</Name>
  <Prefix></Prefix>
  <Delimiter>/</Delimiter>
  <KeyCount>3</KeyCount>
  <MaxKeys>1000</MaxKeys>
  <IsTruncated>false</IsTruncated>
  <CommonPrefixes>
    <Prefix>data/</Prefix>
  </CommonPrefixes>
  <CommonPrefixes>
    <Prefix>logs/</Prefix>
  </CommonPrefixes>
  <CommonPrefixes>
    <Prefix>tmp/</Prefix>
  </CommonPrefixes>
</ListBucketResult>"#;
        let result = parse_list_objects_v2(xml).unwrap();
        assert_eq!(result.common_prefixes.len(), 3);
        assert_eq!(result.common_prefixes[0], "data/");
        assert_eq!(result.common_prefixes[2], "tmp/");
    }

    #[test]
    fn list_objects_v2_invalid_xml_returns_error() {
        assert!(parse_list_objects_v2("not xml").is_err());
    }

    // ── extract_inner_text ────────────────────────────────────

    #[test]
    fn extract_simple() {
        assert_eq!(
            extract_inner_text("<a>hello</a>", "a"),
            Some("hello".to_string())
        );
    }

    #[test]
    fn extract_missing() {
        assert_eq!(extract_inner_text("<a>hi</a>", "b"), None);
    }

    #[test]
    fn extract_empty_returns_none() {
        assert_eq!(extract_inner_text("<a></a>", "a"), None);
    }
}
