//! What an ontos says about itself beyond its capabilities: the product
//! versions it is written for, how stable the vocabulary entry is, and the
//! attributes that identify one instance of the product (for de-duplication
//! by discovery and the asset register).
//!
//! An ontos declares it with [`register_ontos_meta!`] beside its
//! [`crate::register_ontos!`]; an ontos without a declaration is
//! [`Stability::Experimental`], supports no declared version range, and is
//! identified by its category's default keys ([`default_identity`]).

/// How stable a vocabulary entry is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stability {
    /// May change without notice; no recorded run against the product.
    Experimental,
    /// Changes only additively; a removal goes through `Deprecated` first.
    Stable,
    /// Kept for one release more; `use_instead` names the successor.
    Deprecated { since: &'static str, use_instead: Option<&'static str> },
}

impl Stability {
    pub fn as_str(&self) -> &'static str {
        match self {
            Stability::Experimental => "experimental",
            Stability::Stable => "stable",
            Stability::Deprecated { .. } => "deprecated",
        }
    }
}

/// A range of product versions, inclusive at both ends; `to: None` = open.
/// Versions are dotted numbers (`13`, `8.0`, `24.0.7`); a non-numeric part
/// compares as text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VersionRange {
    pub from: &'static str,
    pub to: Option<&'static str>,
}

/// The self-description of one ontos.
#[derive(Debug, Clone)]
pub struct OntosMeta {
    /// The ontos id (`ontos-db-pg`), as registered by `register_ontos!`.
    pub id: &'static str,
    pub stability: Stability,
    /// Product versions the vocabulary is written for.
    pub versions: &'static [VersionRange],
    /// The attributes that identify one instance (`host`, `port`,
    /// `system_identifier`); empty = the category default.
    pub identity: &'static [&'static str],
}

inventory::collect!(OntosMeta);

/// Register an [`OntosMeta`].
#[macro_export]
macro_rules! register_ontos_meta {
    ($t:expr) => {
        $crate::inventory::submit! { $t }
    };
}

/// Every declared meta.
pub fn metas() -> impl Iterator<Item = &'static OntosMeta> {
    inventory::iter::<OntosMeta>()
}

/// The meta of an ontos, when declared.
pub fn meta(id: &str) -> Option<&'static OntosMeta> {
    metas().find(|m| m.id == id)
}

/// The stability of an ontos (undeclared = experimental).
pub fn stability(id: &str) -> Stability {
    meta(id).map(|m| m.stability).unwrap_or(Stability::Experimental)
}

/// The default identity keys of a category — what identifies one instance
/// when the ontos declares none.
pub fn default_identity(category: &str) -> &'static [&'static str] {
    match category {
        "db" => &["host", "port", "database"],
        "fs" => &["host", "mount_point"],
        "stor" | "stor-net" | "fabric" | "fc" => &["vendor", "serial_number"],
        "objstor" => &["endpoint", "bucket"],
        "vm" => &["platform", "instance_uuid"],
        "ctr" => &["host", "container_id"],
        "cloud" => &["provider", "account_id"],
        "idp" | "saas" | "ipaas" | "obsv" | "bpms" | "rpa" | "orc" | "erp" => &["base_url", "tenant"],
        "wf" | "wl" | "mftr" | "prot" | "cm" | "iac" | "msg" | "cache" | "net" => &["base_url"],
        _ => &["id"],
    }
}

/// The identity keys of an ontos: declared, else its category's default.
pub fn identity_keys(id: &str) -> Option<&'static [&'static str]> {
    if let Some(m) = meta(id).filter(|m| !m.identity.is_empty()) {
        return Some(m.identity);
    }
    crate::get(id).map(|o| default_identity(o.category))
}

fn cmp_versions(a: &str, b: &str) -> std::cmp::Ordering {
    let pa: Vec<&str> = a.split(['.', '-']).collect();
    let pb: Vec<&str> = b.split(['.', '-']).collect();
    for i in 0..pa.len().max(pb.len()) {
        let (x, y) = (pa.get(i).copied().unwrap_or("0"), pb.get(i).copied().unwrap_or("0"));
        let o = match (x.parse::<u64>(), y.parse::<u64>()) {
            (Ok(m), Ok(n)) => m.cmp(&n),
            _ => x.cmp(y),
        };
        if o != std::cmp::Ordering::Equal {
            return o;
        }
    }
    std::cmp::Ordering::Equal
}

impl VersionRange {
    /// Whether `v` lies in the range; a range end given with fewer parts
    /// covers every version below it (`to: "17"` covers `17.4`).
    pub fn contains(&self, v: &str) -> bool {
        let lower = cmp_versions(v, self.from) != std::cmp::Ordering::Less;
        let upper = match self.to {
            None => true,
            Some(to) => {
                let depth = to.split(['.', '-']).count();
                let vt: Vec<&str> = v.split(['.', '-']).take(depth).collect();
                cmp_versions(&vt.join("."), to) != std::cmp::Ordering::Greater
            }
        };
        lower && upper
    }
}

/// Whether a product version is one an ontos is written for: `None` when
/// the ontos declares no range (unknown), else whether a range holds it.
pub fn version_supported(id: &str, version: &str) -> Option<bool> {
    let m = meta(id)?;
    if m.versions.is_empty() {
        return None;
    }
    Some(m.versions.iter().any(|r| r.contains(version)))
}

#[cfg(test)]
mod tests {
    use super::*;

    crate::register_ontos_meta! { OntosMeta {
        id: "ontos-test-fixture",
        stability: Stability::Stable,
        versions: &[VersionRange { from: "13", to: Some("17") }],
        identity: &["host", "port", "system_identifier"],
    }}

    #[test]
    fn meta_is_collected_and_read() {
        assert_eq!(stability("ontos-test-fixture"), Stability::Stable);
        assert_eq!(stability("ontos-unknown"), Stability::Experimental);
        assert_eq!(identity_keys("ontos-test-fixture").unwrap(), &["host", "port", "system_identifier"]);
        assert_eq!(identity_keys("ontos-unknown"), None);
    }

    #[test]
    fn version_ranges() {
        let r = VersionRange { from: "13", to: Some("17") };
        assert!(r.contains("13") && r.contains("16.4") && r.contains("17.2"));
        assert!(!r.contains("12.9") && !r.contains("18"));
        let open = VersionRange { from: "8.0", to: None };
        assert!(open.contains("8.4.1") && open.contains("9") && !open.contains("5.7"));
        assert_eq!(version_supported("ontos-test-fixture", "15"), Some(true));
        assert_eq!(version_supported("ontos-test-fixture", "11"), Some(false));
        assert_eq!(version_supported("ontos-unknown", "1"), None);
    }

    #[test]
    fn every_meta_names_a_registered_ontos_and_is_unique() {
        let mut ids: Vec<&str> = metas().map(|m| m.id).collect();
        for id in &ids {
            assert!(crate::get(id).is_some(), "meta for unregistered ontos {id}");
        }
        let n = ids.len();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), n, "duplicate meta");
    }

    #[test]
    fn every_category_has_identity_keys() {
        for o in crate::all() {
            assert!(!identity_keys(o.id).unwrap().is_empty(), "{}", o.id);
        }
    }
}
