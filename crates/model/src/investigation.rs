use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::entity::Entity;
use crate::error::{ModelError, Result};
use crate::observation::Observation;
use crate::relationship::Relationship;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum InvestigationStatus {
    Active,
    Completed,
    Archived,
}

/// An investigation: everything discovered about one target, kept
/// together so it can be inspected, exported, or persisted as a whole.
///
/// This is intentionally an in-memory aggregate for now (no SQLite yet).
/// The point of this stage is to prove the model can hold a full,
/// internally-consistent investigation before `storage` has to persist it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Investigation {
    pub id: Uuid,
    pub name: String,
    pub target: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub status: InvestigationStatus,
    #[serde(default)]
    pub entities: Vec<Entity>,
    #[serde(default)]
    pub relationships: Vec<Relationship>,
    #[serde(default)]
    pub observations: Vec<Observation>,
}

impl Investigation {
    pub fn new(name: impl Into<String>, target: impl Into<String>) -> Result<Self> {
        let name = name.into();
        let target = target.into();
        if name.trim().is_empty() {
            return Err(ModelError::EmptyInvestigationName);
        }
        if target.trim().is_empty() {
            return Err(ModelError::EmptyInvestigationTarget);
        }
        let now = Utc::now();
        Ok(Investigation {
            id: Uuid::new_v4(),
            name,
            target,
            created_at: now,
            updated_at: now,
            status: InvestigationStatus::Active,
            entities: Vec::new(),
            relationships: Vec::new(),
            observations: Vec::new(),
        })
    }

    pub fn add_observation(&mut self, observation: Observation) -> &Observation {
        self.observations.push(observation);
        self.touch();
        self.observations.last().expect("just pushed")
    }

    pub fn add_entity(&mut self, entity: Entity) -> &Entity {
        self.entities.push(entity);
        self.touch();
        self.entities.last().expect("just pushed")
    }

    /// Add a relationship, verifying that its `source` and `target` entities
    /// (and, if `Observed`, its `observation_id`) already belong to this
    /// investigation. This is what stops a relationship from silently
    /// pointing at nothing.
    pub fn add_relationship(&mut self, relationship: Relationship) -> Result<&Relationship> {
        if !self.entities.iter().any(|e| e.id == relationship.source) {
            return Err(ModelError::UnknownEntity(relationship.source));
        }
        if !self.entities.iter().any(|e| e.id == relationship.target) {
            return Err(ModelError::UnknownEntity(relationship.target));
        }
        if let Some(observation_id) = relationship.observation_id {
            if !self.observations.iter().any(|o| o.id == observation_id) {
                return Err(ModelError::UnknownObservation(observation_id));
            }
        }
        self.relationships.push(relationship);
        self.touch();
        Ok(self.relationships.last().expect("just pushed"))
    }

    fn touch(&mut self) {
        self.updated_at = Utc::now();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::confidence::Confidence;
    use crate::entity::EntityType;
    use crate::relationship::RelationshipType;
    use crate::source::{Source, SourceKind};
    use serde_json::json;

    #[test]
    fn rejects_empty_name_or_target() {
        assert_eq!(
            Investigation::new("", "example.com").unwrap_err(),
            ModelError::EmptyInvestigationName
        );
        assert_eq!(
            Investigation::new("Example", "  ").unwrap_err(),
            ModelError::EmptyInvestigationTarget
        );
    }

    #[test]
    fn add_relationship_rejects_unknown_entities() {
        let mut inv = Investigation::new("Example infra", "example.com").unwrap();
        let a = Uuid::new_v4();
        let b = Uuid::new_v4();
        let rel = Relationship::inferred(a, b, RelationshipType::RelatedTo, Confidence::INFERENCE)
            .unwrap();
        let err = inv.add_relationship(rel).unwrap_err();
        assert_eq!(err, ModelError::UnknownEntity(a));
    }

    #[test]
    fn add_relationship_rejects_unknown_observation() {
        let mut inv = Investigation::new("Example infra", "example.com").unwrap();
        let domain = inv
            .add_entity(Entity::new(EntityType::Domain, "example.com").unwrap())
            .clone();
        let ip = inv
            .add_entity(Entity::new(EntityType::IpAddress, "192.0.2.10").unwrap())
            .clone();

        let dangling_observation_id = Uuid::new_v4();
        let rel = Relationship::observed(
            domain.id,
            ip.id,
            RelationshipType::ResolvesTo,
            Confidence::DNS_DIRECT,
            dangling_observation_id,
        )
        .unwrap();

        let err = inv.add_relationship(rel).unwrap_err();
        assert_eq!(err, ModelError::UnknownObservation(dangling_observation_id));
    }

    #[test]
    fn builds_a_small_consistent_investigation() {
        let mut inv = Investigation::new("Example infra", "example.com").unwrap();

        let source = Source::new("DNS resolver", SourceKind::Dns, "1.1.1.1").unwrap();
        let observation = inv
            .add_observation(
                Observation::new(
                    source,
                    "dns",
                    json!({"record": "A"}),
                    json!("example.com. 300 IN A 192.0.2.10"),
                )
                .unwrap(),
            )
            .clone();

        let domain = inv
            .add_entity(Entity::new(EntityType::Domain, "example.com").unwrap())
            .clone();
        let ip = inv
            .add_entity(Entity::new(EntityType::IpAddress, "192.0.2.10").unwrap())
            .clone();

        let rel = Relationship::observed(
            domain.id,
            ip.id,
            RelationshipType::ResolvesTo,
            Confidence::DNS_DIRECT,
            observation.id,
        )
        .unwrap();
        inv.add_relationship(rel).unwrap();

        assert_eq!(inv.entities.len(), 2);
        assert_eq!(inv.relationships.len(), 1);
        assert_eq!(inv.observations.len(), 1);
    }

    #[test]
    fn json_roundtrip_preserves_investigation() {
        let mut inv = Investigation::new("Example infra", "example.com").unwrap();
        inv.add_entity(Entity::new(EntityType::Domain, "example.com").unwrap());

        let json = serde_json::to_string_pretty(&inv).unwrap();
        let restored: Investigation = serde_json::from_str(&json).unwrap();
        assert_eq!(inv, restored);
    }
}
