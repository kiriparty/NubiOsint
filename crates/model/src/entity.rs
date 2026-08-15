use std::collections::HashMap;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::{ModelError, Result};

/// The kind of thing an [`Entity`] represents.
///
/// This mirrors the entity types listed in the NubiOSINT V1 spec. The V1
/// collectors only ever produce a subset of these (domains, subdomains, IPs,
/// ASNs, certificates) — the rest exist so later collectors have a home to
/// land in without reshaping the model.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum EntityType {
    Domain,
    Subdomain,
    IpAddress,
    Asn,
    DnsRecord,
    Certificate,
    Url,
    Organization,
    Username,
    Email,
    Repository,
}

/// A discovered entity: a domain, IP, ASN, certificate, etc.
///
/// `value` is what was actually observed; `normalized_value` is the
/// canonical form used for deduplication and correlation (e.g. lowercased,
/// no trailing dot). The two are kept separate so evidence can always show
/// the person exactly what was seen, while the correlation engine works off
/// a stable key.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Entity {
    pub id: Uuid,
    pub entity_type: EntityType,
    pub value: String,
    pub normalized_value: String,
    pub first_seen: DateTime<Utc>,
    pub last_seen: DateTime<Utc>,
    #[serde(default)]
    pub metadata: HashMap<String, String>,
}

impl Entity {
    /// Create a new entity, normalizing `value` according to its type.
    pub fn new(entity_type: EntityType, value: impl Into<String>) -> Result<Self> {
        let value = value.into();
        if value.trim().is_empty() {
            return Err(ModelError::EmptyEntityValue);
        }
        let normalized_value = normalize(entity_type, &value);
        let now = Utc::now();
        Ok(Entity {
            id: Uuid::new_v4(),
            entity_type,
            value,
            normalized_value,
            first_seen: now,
            last_seen: now,
            metadata: HashMap::new(),
        })
    }

    /// Record that this entity was seen again, bumping `last_seen`.
    pub fn touch(&mut self) {
        self.last_seen = Utc::now();
    }

    pub fn with_metadata(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.metadata.insert(key.into(), value.into());
        self
    }
}

/// Normalize a raw value for a given [`EntityType`] into its canonical
/// (deduplication) form.
fn normalize(entity_type: EntityType, value: &str) -> String {
    let trimmed = value.trim();
    match entity_type {
        EntityType::Domain | EntityType::Subdomain => trimmed.trim_end_matches('.').to_lowercase(),
        EntityType::Email | EntityType::Url | EntityType::Username => trimmed.to_lowercase(),
        EntityType::IpAddress | EntityType::Asn | EntityType::DnsRecord => trimmed.to_uppercase(),
        EntityType::Certificate | EntityType::Organization | EntityType::Repository => {
            trimmed.to_string()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_entity_with_generated_id_and_timestamps() {
        let entity = Entity::new(EntityType::Domain, "example.com").unwrap();
        assert_ne!(entity.id, Uuid::nil());
        assert_eq!(entity.first_seen, entity.last_seen);
        assert_eq!(entity.value, "example.com");
    }

    #[test]
    fn rejects_empty_value() {
        let err = Entity::new(EntityType::Domain, "   ").unwrap_err();
        assert_eq!(err, ModelError::EmptyEntityValue);
    }

    #[test]
    fn normalizes_domain_case_and_trailing_dot() {
        let entity = Entity::new(EntityType::Domain, "Example.COM.").unwrap();
        assert_eq!(entity.value, "Example.COM.");
        assert_eq!(entity.normalized_value, "example.com");
    }

    #[test]
    fn normalizes_subdomain_like_domain() {
        let entity = Entity::new(EntityType::Subdomain, "API.Example.com").unwrap();
        assert_eq!(entity.normalized_value, "api.example.com");
    }

    #[test]
    fn touch_updates_last_seen_without_changing_first_seen() {
        let mut entity = Entity::new(EntityType::Domain, "example.com").unwrap();
        let first_seen = entity.first_seen;
        entity.touch();
        assert_eq!(entity.first_seen, first_seen);
        assert!(entity.last_seen >= first_seen);
    }
}
