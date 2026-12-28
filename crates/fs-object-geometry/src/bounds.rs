//! `Bounds`: the smallest upright box around something, and `Reach`: how far a click may miss.
//!
//! Pattern: Value object – a box is two corners (exact decimals, the second never before the first; a flat box is allowed, a line has
//! no height); a reach is a distance that is never negative. Text form of a box: `x1,y1..x2,y2`.

use std::fmt;

use fs_object_decimal_number::Decimal;

use crate::point::number;
use crate::{GeometryProblem, Point};

/// The smallest upright box around something.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bounds {
    min: Point,
    max: Point,
}

impl Bounds {
    /// A box from its upper-left and lower-right corner.
    ///
    /// # Errors
    /// [`GeometryProblem::BoundsInverted`] when `max` lies before `min` on either side.
    pub fn between(min: Point, max: Point) -> Result<Self, GeometryProblem> {
        if max.x() < min.x() || max.y() < min.y() {
            return Err(GeometryProblem::BoundsInverted);
        }
        Ok(Self { min, max })
    }

    /// Read `x1,y1..x2,y2`.
    ///
    /// # Errors
    /// [`GeometryProblem::BadForm`], [`GeometryProblem::NotANumber`], [`GeometryProblem::BoundsInverted`].
    pub fn parse(text: &str) -> Result<Self, GeometryProblem> {
        let (min, max) = text.split_once("..").ok_or(GeometryProblem::BadForm)?;
        Self::between(Point::parse(min)?, Point::parse(max)?)
    }

    /// The upper-left corner.
    #[must_use]
    pub fn min(&self) -> &Point {
        &self.min
    }

    /// The lower-right corner.
    #[must_use]
    pub fn max(&self) -> &Point {
        &self.max
    }

    /// The smallest box holding both.
    #[must_use]
    pub fn union(&self, other: &Self) -> Self {
        let low = |a: &Decimal, b: &Decimal| *a.min(b);
        let high = |a: &Decimal, b: &Decimal| *a.max(b);
        Self {
            min: Point::new(
                low(self.min.x(), other.min.x()),
                low(self.min.y(), other.min.y()),
            ),
            max: Point::new(
                high(self.max.x(), other.max.x()),
                high(self.max.y(), other.max.y()),
            ),
        }
    }

    /// Whether the two boxes share at least a point (touching counts).
    #[must_use]
    pub fn touches(&self, other: &Self) -> bool {
        self.min.x() <= other.max.x()
            && other.min.x() <= self.max.x()
            && self.min.y() <= other.max.y()
            && other.min.y() <= self.max.y()
    }

    /// Whether `at` lies in the box (the edge counts).
    #[must_use]
    pub fn holds(&self, at: &Point) -> bool {
        self.min.x() <= at.x()
            && at.x() <= self.max.x()
            && self.min.y() <= at.y()
            && at.y() <= self.max.y()
    }

    /// Whether `other` lies completely in this box (the edge counts).
    #[must_use]
    pub fn contains(&self, other: &Self) -> bool {
        self.holds(&other.min) && self.holds(&other.max)
    }

    /// The box made `by` larger on every side (a click that may miss by that much still lies in it).
    ///
    /// # Errors
    /// [`GeometryProblem::OutOfRange`] when a corner does not fit the number.
    pub fn grown(&self, by: &Reach) -> Result<Self, GeometryProblem> {
        let d = by.distance();
        Ok(Self {
            min: Point::new(self.min.x().checked_sub(d)?, self.min.y().checked_sub(d)?),
            max: Point::new(self.max.x().checked_add(d)?, self.max.y().checked_add(d)?),
        })
    }
}

impl fmt::Display for Bounds {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}..{}", self.min, self.max)
    }
}

/// How far from a shape a point may lie and still hit it (units of the plane, never negative).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reach(Decimal);

impl Reach {
    /// A reach read from text.
    ///
    /// # Errors
    /// [`GeometryProblem::NotANumber`], or [`GeometryProblem::ExtentNotPositive`] when it is negative.
    pub fn parse(text: &str) -> Result<Self, GeometryProblem> {
        let value = number(text)?;
        if value.is_negative() {
            return Err(GeometryProblem::ExtentNotPositive);
        }
        Ok(Self(value))
    }

    /// The distance.
    #[must_use]
    pub fn distance(&self) -> &Decimal {
        &self.0
    }
}
