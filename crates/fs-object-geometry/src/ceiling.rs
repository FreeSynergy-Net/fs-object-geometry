//! `Ceiling`: the farthest coordinate a plane may hold.
//!
//! Pattern: Specification (a number or a box against one bound, exact) – the bound is ±1e15 by default, so sums and boxes stay far inside
//! any engine's numbers. The caller (the module's sheet data, a settings profile) may give a smaller bound, never a larger one than
//! [`CEILING_TEXT`].

use fs_object_decimal_number::Decimal;

use crate::point::number;
use crate::{Bounds, Extent, Frame, GeometryProblem, Point};

/// The default and the code ceiling of the farthest coordinate, either side of zero (exact decimal text).
pub const CEILING_TEXT: &str = "1000000000000000";

/// The farthest coordinate, either side of zero.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ceiling(Decimal);

impl Default for Ceiling {
    fn default() -> Self {
        Self(Decimal::parse(CEILING_TEXT).expect("the code ceiling is a valid decimal"))
    }
}

impl Ceiling {
    /// A ceiling from text; never above the code ceiling.
    ///
    /// # Errors
    /// [`GeometryProblem::NotANumber`], [`GeometryProblem::LimitAboveCeiling`] (also for a ceiling of zero or below).
    pub fn parse(text: &str) -> Result<Self, GeometryProblem> {
        let wanted = number(text)?;
        if wanted > *Self::default().farthest() || wanted.is_zero() || wanted.is_negative() {
            return Err(GeometryProblem::LimitAboveCeiling);
        }
        Ok(Self(wanted))
    }

    /// The farthest coordinate as a number.
    #[must_use]
    pub fn farthest(&self) -> &Decimal {
        &self.0
    }

    /// Whether `value` lies within the ceiling (either side of zero).
    ///
    /// # Errors
    /// [`GeometryProblem::CoordinateTooFar`].
    pub fn admit(&self, value: &Decimal) -> Result<(), GeometryProblem> {
        let magnitude = value.abs().map_err(|_| GeometryProblem::CoordinateTooFar)?;
        if magnitude > self.0 {
            return Err(GeometryProblem::CoordinateTooFar);
        }
        Ok(())
    }

    /// Whether both corners of `bounds` lie within the ceiling: the rule for what a shape does not list as numbers (a path keeps its numbers
    /// inside its text, so the engine reads the outline and the box is checked).
    ///
    /// # Errors
    /// [`GeometryProblem::CoordinateTooFar`].
    pub fn admit_bounds(&self, bounds: &Bounds) -> Result<(), GeometryProblem> {
        for corner in [bounds.min(), bounds.max()] {
            self.admit(corner.x())?;
            self.admit(corner.y())?;
        }
        Ok(())
    }
}

/// A value that can be held against the ceiling: the check of every kind admits against the default (code) ceiling, so a stored value is never
/// wider than the code allows; a caller may hold it against a stricter [`Ceiling`] again.
pub trait Admit {
    /// Whether every number of the value lies within `ceiling`.
    ///
    /// # Errors
    /// [`GeometryProblem::CoordinateTooFar`].
    fn admit(&self, ceiling: &Ceiling) -> Result<(), GeometryProblem>;
}

impl Admit for Point {
    fn admit(&self, ceiling: &Ceiling) -> Result<(), GeometryProblem> {
        ceiling.admit(self.x())?;
        ceiling.admit(self.y())
    }
}

impl Admit for Extent {
    fn admit(&self, ceiling: &Ceiling) -> Result<(), GeometryProblem> {
        ceiling.admit(self.width())?;
        ceiling.admit(self.height())
    }
}

impl Admit for Bounds {
    fn admit(&self, ceiling: &Ceiling) -> Result<(), GeometryProblem> {
        ceiling.admit_bounds(self)
    }
}

impl Admit for Frame {
    fn admit(&self, ceiling: &Ceiling) -> Result<(), GeometryProblem> {
        ceiling.admit(self.width())?;
        ceiling.admit(self.height())?;
        ceiling.admit_bounds(&self.bounds()?)
    }
}
