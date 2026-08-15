use uuid::Uuid;

/// Errors returned when building or mutating model types.
///
/// These encode the invariants of the data model itself (confidence bounds,
/// non-empty values, no self-referential relationships, ...). They are not
/// about I/O, network, or storage — those live in their own crates.
#[derive(Debug, thiserror::Error, PartialEq)]
pub enum ModelError {
    #[error("entity value must not be empty")]
    EmptyEntityValue,

    #[error("investigation name must not be empty")]
    EmptyInvestigationName,

    #[error("investigation target must not be empty")]
    EmptyInvestigationTarget,

    #[error("source name must not be empty")]
    EmptySourceName,

    #[error("collector name must not be empty")]
    EmptyCollectorName,

    #[error("confidence must be between 0.0 and 1.0, got {0}")]
    InvalidConfidence(f64),

    #[error("a relationship cannot have the same entity ({0}) as source and target")]
    SelfReferentialRelationship(Uuid),

    #[error("an OBSERVED relationship must reference an observation_id")]
    MissingObservationForObservedRelationship,

    #[error("an INFERRED relationship must not reference an observation_id directly")]
    ObservationIdOnInferredRelationship,

    #[error("entity {0} is not part of this investigation")]
    UnknownEntity(Uuid),

    #[error("observation {0} is not part of this investigation")]
    UnknownObservation(Uuid),
}

pub type Result<T> = std::result::Result<T, ModelError>;
