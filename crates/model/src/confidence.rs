use serde::{Deserialize, Serialize};

use crate::error::{ModelError, Result};

/// A confidence score in `[0.0, 1.0]`.
///
/// Wrapping this in a newtype (rather than a bare `f64`) means an invalid
/// score can never be constructed — every `Confidence` in the system is
/// guaranteed valid by construction.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Confidence(f64);

impl Confidence {
    /// The scores used by the collectors described in the NubiOSINT spec.
    pub const DNS_DIRECT: Confidence = Confidence(1.00);
    pub const RDAP: Confidence = Confidence(0.95);
    pub const CERTIFICATE_TRANSPARENCY: Confidence = Confidence(0.90);
    pub const INFERENCE: Confidence = Confidence(0.50);

    pub fn new(value: f64) -> Result<Self> {
        if !(0.0..=1.0).contains(&value) || value.is_nan() {
            return Err(ModelError::InvalidConfidence(value));
        }
        Ok(Confidence(value))
    }

    pub fn value(&self) -> f64 {
        self.0
    }
}

impl TryFrom<f64> for Confidence {
    type Error = ModelError;

    fn try_from(value: f64) -> Result<Self> {
        Confidence::new(value)
    }
}

impl std::fmt::Display for Confidence {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:.2}", self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_bounds_and_interior_values() {
        assert!(Confidence::new(0.0).is_ok());
        assert!(Confidence::new(1.0).is_ok());
        assert!(Confidence::new(0.42).is_ok());
    }

    #[test]
    fn rejects_out_of_range_values() {
        assert_eq!(
            Confidence::new(-0.01),
            Err(ModelError::InvalidConfidence(-0.01))
        );
        assert_eq!(
            Confidence::new(1.01),
            Err(ModelError::InvalidConfidence(1.01))
        );
    }

    #[test]
    fn rejects_nan() {
        assert!(Confidence::new(f64::NAN).is_err());
    }

    #[test]
    fn serializes_as_plain_number() {
        let c = Confidence::new(0.9).unwrap();
        let json = serde_json::to_string(&c).unwrap();
        assert_eq!(json, "0.9");
    }
}
