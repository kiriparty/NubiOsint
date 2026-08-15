use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::confidence::Confidence;
use crate::error::{ModelError, Result};

/// The kind of relationship between two entities.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum RelationshipType {
    ResolvesTo,
    HasSubdomain,
    HasCertificate,
    CertificateReferences,
    BelongsToAsn,
    Hosts,
    RelatedTo,
}

/// Whether a relationship comes directly from evidence, or was derived by
/// the correlation engine from other facts.
///
/// The spec is explicit that these must never be presented the same way:
/// `Observed` facts are what a collector actually saw; `Inferred` facts are
/// the engine's own conclusions and carry lower certainty.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Provenance {
    Observed,
    Inferred,
}

/// A directed edge between two entities (by id), e.g.
/// `example.com --RESOLVES_TO--> 192.0.2.10`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Relationship {
    pub id: Uuid,
    pub source: Uuid,
    pub target: Uuid,
    pub relationship_type: RelationshipType,
    pub confidence: Confidence,
    pub provenance: Provenance,
    /// The observation this relationship is backed by. Required when
    /// `provenance` is `Observed`; must be absent when `Inferred` — an
    /// inference is a conclusion about observations, not an observation
    /// itself.
    pub observation_id: Option<Uuid>,
}

impl Relationship {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        source: Uuid,
        target: Uuid,
        relationship_type: RelationshipType,
        confidence: Confidence,
        provenance: Provenance,
        observation_id: Option<Uuid>,
    ) -> Result<Self> {
        if source == target {
            return Err(ModelError::SelfReferentialRelationship(source));
        }
        match (provenance, observation_id) {
            (Provenance::Observed, None) => {
                return Err(ModelError::MissingObservationForObservedRelationship);
            }
            (Provenance::Inferred, Some(_)) => {
                return Err(ModelError::ObservationIdOnInferredRelationship);
            }
            _ => {}
        }
        Ok(Relationship {
            id: Uuid::new_v4(),
            source,
            target,
            relationship_type,
            confidence,
            provenance,
            observation_id,
        })
    }

    pub fn observed(
        source: Uuid,
        target: Uuid,
        relationship_type: RelationshipType,
        confidence: Confidence,
        observation_id: Uuid,
    ) -> Result<Self> {
        Self::new(
            source,
            target,
            relationship_type,
            confidence,
            Provenance::Observed,
            Some(observation_id),
        )
    }

    pub fn inferred(
        source: Uuid,
        target: Uuid,
        relationship_type: RelationshipType,
        confidence: Confidence,
    ) -> Result<Self> {
        Self::new(
            source,
            target,
            relationship_type,
            confidence,
            Provenance::Inferred,
            None,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_observed_relationship() {
        let a = Uuid::new_v4();
        let b = Uuid::new_v4();
        let obs = Uuid::new_v4();
        let rel = Relationship::observed(
            a,
            b,
            RelationshipType::ResolvesTo,
            Confidence::DNS_DIRECT,
            obs,
        )
        .unwrap();
        assert_eq!(rel.provenance, Provenance::Observed);
        assert_eq!(rel.observation_id, Some(obs));
    }

    #[test]
    fn creates_inferred_relationship() {
        let a = Uuid::new_v4();
        let b = Uuid::new_v4();
        let rel =
            Relationship::inferred(a, b, RelationshipType::BelongsToAsn, Confidence::INFERENCE)
                .unwrap();
        assert_eq!(rel.provenance, Provenance::Inferred);
        assert_eq!(rel.observation_id, None);
    }

    #[test]
    fn rejects_self_referential_relationship() {
        let a = Uuid::new_v4();
        let err = Relationship::inferred(a, a, RelationshipType::RelatedTo, Confidence::INFERENCE)
            .unwrap_err();
        assert_eq!(err, ModelError::SelfReferentialRelationship(a));
    }

    #[test]
    fn observed_relationship_requires_observation_id() {
        let a = Uuid::new_v4();
        let b = Uuid::new_v4();
        let err = Relationship::new(
            a,
            b,
            RelationshipType::ResolvesTo,
            Confidence::DNS_DIRECT,
            Provenance::Observed,
            None,
        )
        .unwrap_err();
        assert_eq!(err, ModelError::MissingObservationForObservedRelationship);
    }

    #[test]
    fn inferred_relationship_rejects_observation_id() {
        let a = Uuid::new_v4();
        let b = Uuid::new_v4();
        let err = Relationship::new(
            a,
            b,
            RelationshipType::BelongsToAsn,
            Confidence::INFERENCE,
            Provenance::Inferred,
            Some(Uuid::new_v4()),
        )
        .unwrap_err();
        assert_eq!(err, ModelError::ObservationIdOnInferredRelationship);
    }
}
