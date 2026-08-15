use serde::{Deserialize, Serialize};

use crate::error::{ModelError, Result};

/// The kind of source an [`Observation`](crate::Observation) came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SourceKind {
    Dns,
    Rdap,
    CertificateTransparency,
    Other,
}

/// Where a piece of data came from: a human-readable name, its kind, and a
/// locator (e.g. the resolver used, or the CT log URL) so it can be looked
/// up again later.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Source {
    pub name: String,
    pub kind: SourceKind,
    pub locator: String,
}

impl Source {
    pub fn new(
        name: impl Into<String>,
        kind: SourceKind,
        locator: impl Into<String>,
    ) -> Result<Self> {
        let name = name.into();
        if name.trim().is_empty() {
            return Err(ModelError::EmptySourceName);
        }
        Ok(Source {
            name,
            kind,
            locator: locator.into(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_source() {
        let source = Source::new("DNS resolver", SourceKind::Dns, "1.1.1.1").unwrap();
        assert_eq!(source.name, "DNS resolver");
    }

    #[test]
    fn rejects_empty_name() {
        let err = Source::new("  ", SourceKind::Dns, "1.1.1.1").unwrap_err();
        assert_eq!(err, ModelError::EmptySourceName);
    }
}
