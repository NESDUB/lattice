//! Validated numeric tuning. Parameters can later be bound to Figma variables
//! or renderer controls without storing a second authoritative value.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParameterError {
    NonFinite,
    InvalidRange,
    OutsideRange,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScalarRange {
    min: f64,
    max: f64,
    default: f64,
}

impl ScalarRange {
    pub fn new(min: f64, max: f64, default: f64) -> Result<Self, ParameterError> {
        if ![min, max, default].iter().all(|v| v.is_finite()) {
            return Err(ParameterError::NonFinite);
        }
        if max < min {
            return Err(ParameterError::InvalidRange);
        }
        if default < min || default > max {
            return Err(ParameterError::OutsideRange);
        }
        Ok(Self { min, max, default })
    }
    pub fn min(self) -> f64 {
        self.min
    }
    pub fn max(self) -> f64 {
        self.max
    }
    pub fn default_value(self) -> f64 {
        self.default
    }
    pub fn validate(self, value: f64) -> Result<f64, ParameterError> {
        if !value.is_finite() {
            return Err(ParameterError::NonFinite);
        }
        if value < self.min || value > self.max {
            return Err(ParameterError::OutsideRange);
        }
        Ok(value)
    }
    /// Maps a valid normalized control value in [0, 1] into the range.
    pub fn from_normalized(self, fraction: f64) -> Result<f64, ParameterError> {
        if !fraction.is_finite() {
            return Err(ParameterError::NonFinite);
        }
        if !(0.0..=1.0).contains(&fraction) {
            return Err(ParameterError::OutsideRange);
        }
        self.validate((1.0 - fraction) * self.min + fraction * self.max)
    }
}
