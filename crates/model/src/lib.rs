//! nubiosint-model
//!
//! The shared data model for NubiOSINT: `Investigation`, `Entity`,
//! `Relationship`, `Observation`, `Source`, and their invariants.
//!
//! This crate has no knowledge of DNS, RDAP, certificates, SQLite, or
//! Tauri — it is the contract every other crate (collectors, correlation,
//! storage, CLI, desktop) is built against. Everything here is plain Rust
//! structs + Serde; there is no I/O in this crate by design.

mod confidence;
mod entity;
mod error;
mod investigation;
mod observation;
mod relationship;
mod source;

pub use confidence::Confidence;
pub use entity::{Entity, EntityType};
pub use error::{ModelError, Result};
pub use investigation::{Investigation, InvestigationStatus};
pub use observation::Observation;
pub use relationship::{Provenance, Relationship, RelationshipType};
pub use source::{Source, SourceKind};
