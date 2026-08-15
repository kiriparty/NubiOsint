use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

use crate::error::{ModelError, Result};
use crate::source::Source;

/// A single piece of raw evidence collected by a collector, e.g.
/// "DNS resolver observed example.com → 192.0.2.10 at 10:32:17 UTC".
///
/// Observations are the atomic unit of evidence: every [`Relationship`]
/// that is `Provenance::Observed` must point back to one of these, so any
/// fact the correlation engine derives can be traced to where it came from.
///
/// [`Relationship`]: crate::Relationship
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Observation {
    pub id: Uuid,
    pub source: Source,
    pub collector: String,
    pub observed_at: DateTime<Utc>,
    /// Normalized/structured view of what was observed.
    pub data: Value,
    /// The untouched response from the collector, kept for auditing.
    pub raw_data: Value,
}

impl Observation {
    pub fn new(
        source: Source,
        collector: impl Into<String>,
        data: Value,
        raw_data: Value,
    ) -> Result<Self> {
        let collector = collector.into();
        if collector.trim().is_empty() {
            return Err(ModelError::EmptyCollectorName);
        }
        Ok(Observation {
            id: Uuid::new_v4(),
            source,
            collector,
            observed_at: Utc::now(),
            data,
            raw_data,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::source::SourceKind;
    use serde_json::json;

    fn sample_source() -> Source {
        Source::new("DNS resolver", SourceKind::Dns, "1.1.1.1").unwrap()
    }

    #[test]
    fn creates_observation() {
        let obs = Observation::new(
            sample_source(),
            "dns",
            json!({"record": "A", "value": "192.0.2.10"}),
            json!("192.0.2.10"),
        )
        .unwrap();
        assert_eq!(obs.collector, "dns");
        assert_ne!(obs.id, Uuid::nil());
    }

    #[test]
    fn rejects_empty_collector_name() {
        let err = Observation::new(sample_source(), "  ", json!({}), json!({})).unwrap_err();
        assert_eq!(err, ModelError::EmptyCollectorName);
    }
}
