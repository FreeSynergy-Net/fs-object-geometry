//! `Point` and `Extent`: a place on the plane and a width and height, as exact decimals.
//!
//! Pattern: Value object – valid on construction; a coordinate is a `Decimal` (never a float); an extent is above zero where it is made.
//! Text forms: a point `x,y`, an extent `WxH`; the number text is the one of `xsd:decimal` (`-12.50`, `.5`).

use std::fmt;

use fs_object_decimal_number::Decimal;

use crate::GeometryProblem;

pub(crate) fn number(text: &str) -> Result<Decimal, GeometryProblem> {
    Decimal::parse(text).map_err(|_| GeometryProblem::NotANumber)
}

/// A place on the plane (any sign).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Point {
    x: Decimal,
    y: Decimal,
}

impl Point {
    /// A point from two numbers that are exact already.
    #[must_use]
    pub fn new(x: Decimal, y: Decimal) -> Self {
        Self { x, y }
    }

    /// Read `x,y`.
    ///
    /// # Errors
    /// [`GeometryProblem::BadForm`] without exactly one comma, [`GeometryProblem::NotANumber`].
    pub fn parse(text: &str) -> Result<Self, GeometryProblem> {
        let (x, y) = text.split_once(',').ok_or(GeometryProblem::BadForm)?;
        if y.contains(',') {
            return Err(GeometryProblem::BadForm);
        }
        Ok(Self::new(number(x)?, number(y)?))
    }

    /// A point of an engine that works in floating point numbers (the edge: the exact text of the shortest digits).
    ///
    /// # Errors
    /// [`GeometryProblem::OutOfRange`] for NaN, infinity and a number the decimal cannot hold.
    pub fn from_floats(x: f64, y: f64) -> Result<Self, GeometryProblem> {
        Ok(Self::new(Decimal::from_f64(x)?, Decimal::from_f64(y)?))
    }

    /// The point as the two floating point numbers an engine takes (the edge).
    ///
    /// # Errors
    /// [`GeometryProblem::OutOfRange`] when a number is not finite as a float (never a silent zero).
    pub fn to_floats(&self) -> Result<(f64, f64), GeometryProblem> {
        Ok((self.x.to_f64()?, self.y.to_f64()?))
    }

    /// The horizontal place.
    #[must_use]
    pub fn x(&self) -> &Decimal {
        &self.x
    }

    /// The vertical place.
    #[must_use]
    pub fn y(&self) -> &Decimal {
        &self.y
    }
}

impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{},{}", self.x, self.y)
    }
}

/// A width and a height, both above zero.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Extent {
    width: Decimal,
    height: Decimal,
}

impl Extent {
    /// An extent from two numbers that are exact already.
    ///
    /// # Errors
    /// [`GeometryProblem::ExtentNotPositive`] when one is zero or negative.
    pub fn new(width: Decimal, height: Decimal) -> Result<Self, GeometryProblem> {
        if width.is_zero() || width.is_negative() || height.is_zero() || height.is_negative() {
            return Err(GeometryProblem::ExtentNotPositive);
        }
        Ok(Self { width, height })
    }

    /// Read `WxH`.
    ///
    /// # Errors
    /// [`GeometryProblem::BadForm`] without exactly one `x`, [`GeometryProblem::NotANumber`], [`GeometryProblem::ExtentNotPositive`].
    pub fn parse(text: &str) -> Result<Self, GeometryProblem> {
        let (width, height) = text.split_once('x').ok_or(GeometryProblem::BadForm)?;
        if height.contains('x') {
            return Err(GeometryProblem::BadForm);
        }
        Self::new(number(width)?, number(height)?)
    }

    /// The width.
    #[must_use]
    pub fn width(&self) -> &Decimal {
        &self.width
    }

    /// The height.
    #[must_use]
    pub fn height(&self) -> &Decimal {
        &self.height
    }
}

impl fmt::Display for Extent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}x{}", self.width, self.height)
    }
}
