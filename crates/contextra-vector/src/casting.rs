//! Zero-panic checked numerical conversions for vector indices.
//!
//! Provides typed, checked bounds validation replacing unconstrained `as` casts.

use crate::error::Result;
use crate::error::VectorError;

/// Converts `usize` to `u32`, returning `VectorError::invalid_input` if out of bounds.
#[inline]
pub fn to_u32(val: usize) -> Result<u32> {
    u32::try_from(val)
        .map_err(|_| VectorError::InvalidInput("value exceeds u32 capacity limit".into()))
}

/// Converts `u32` to `usize`. On supported architectures (32-bit and 64-bit), this is infallible.
#[inline]
pub fn u32_to_usize(val: u32) -> usize {
    val as usize
}

/// Converts `u64` to `usize`, returning `VectorError::invalid_input` if out of bounds.
#[inline]
pub fn u64_to_usize(val: u64) -> Result<usize> {
    usize::try_from(val)
        .map_err(|_| VectorError::InvalidInput("u64 value exceeds pointer width".into()))
}

/// Converts `u64` to `u32`, returning `VectorError::invalid_input` if out of bounds.
#[inline]
pub fn u64_to_u32(val: u64) -> Result<u32> {
    u32::try_from(val).map_err(|_| VectorError::InvalidInput("u64 value exceeds u32 bounds".into()))
}

/// Converts `usize` to `u8`, returning `VectorError::invalid_input` if out of bounds.
#[inline]
pub fn to_u8(val: usize) -> Result<u8> {
    u8::try_from(val)
        .map_err(|_| VectorError::InvalidInput("value exceeds u8 capacity limit".into()))
}

/// Converts `usize` to `u64`. Infallible on 32-bit and 64-bit platforms.
#[inline]
pub fn to_u64(val: usize) -> u64 {
    val as u64
}

/// Converts `f32` to `usize` defensively with bounds validation.
#[inline]
pub fn f32_to_usize(val: f32) -> Result<usize> {
    if !val.is_finite() || val < 0.0 || val >= (usize::MAX as f32) {
        return Err(VectorError::InvalidInput(
            "floating point value cannot be converted to unsigned index".into(),
        ));
    }
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "Bereich oben geprüft: endlich, >= 0 und < usize::MAX; kein try_from für f32→usize in std"
    )]
    let u = val as usize;
    Ok(u)
}

/// Converts `f64` to `usize` defensively with bounds validation.
#[inline]
pub fn f64_to_usize(val: f64) -> Result<usize> {
    if !val.is_finite() || val < 0.0 || val >= (usize::MAX as f64) {
        return Err(VectorError::InvalidInput(
            "floating point value cannot be converted to unsigned index".into(),
        ));
    }
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "Bereich oben geprüft: endlich, >= 0 und < usize::MAX; kein try_from für f64→usize in std"
    )]
    let u = val as usize;
    Ok(u)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_casting_boundaries() {
        assert_eq!(to_u32(0).unwrap(), 0);
        assert_eq!(to_u32(u32::MAX as usize).unwrap(), u32::MAX);
        assert!(to_u32((u32::MAX as usize).saturating_add(1)).is_err());

        assert_eq!(u64_to_u32(0).unwrap(), 0);
        assert_eq!(u64_to_u32(u64::from(u32::MAX)).unwrap(), u32::MAX);
        assert!(u64_to_u32(u64::from(u32::MAX) + 1).is_err());

        assert_eq!(f32_to_usize(0.0).unwrap(), 0);
        assert_eq!(f32_to_usize(42.9).unwrap(), 42);
        assert!(f32_to_usize(-0.1).is_err());
        assert!(f32_to_usize(f32::NAN).is_err());
        assert!(f32_to_usize(f32::INFINITY).is_err());

        assert_eq!(f64_to_usize(0.0).unwrap(), 0);
        assert_eq!(f64_to_usize(42.9).unwrap(), 42);
        assert!(f64_to_usize(-1.0).is_err());
        assert!(f64_to_usize(f64::NAN).is_err());
        assert!(f64_to_usize(f64::NEG_INFINITY).is_err());
    }
}
