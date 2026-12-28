//! `Frame`: the place and size a shape is put at, and `Remap`: the map that carries a shape from the box it has to the frame it is given.
//!
//! Pattern: Value object (`Frame`) and Strategy input (`Remap`, the one affine map every kind of shape applies to its own numbers) – a
//! move is the map with the same size, a resize the map with another size; both are the same command. All numbers stay exact: a scale
//! that would have to round (one third) is refused, never rounded. Text form of a frame: `x,y WxH` (a width or height of zero is allowed).

use std::fmt;

use fs_object_decimal_number::Decimal;

use crate::point::number;
use crate::{Bounds, GeometryProblem, Point};

/// The place and size a shape is put at: upper left corner, width and height (never negative; a straight horizontal or vertical line has
/// a flat box, so zero is allowed here and a kind that needs more refuses it itself).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Frame {
    origin: Point,
    width: Decimal,
    height: Decimal,
}

impl Frame {
    /// A frame from its origin and two lengths that are exact already.
    ///
    /// # Errors
    /// [`GeometryProblem::FrameNegative`] when the width or the height is below zero.
    pub fn new(origin: Point, width: Decimal, height: Decimal) -> Result<Self, GeometryProblem> {
        if width.is_negative() || height.is_negative() {
            return Err(GeometryProblem::FrameNegative);
        }
        Ok(Self {
            origin,
            width,
            height,
        })
    }

    /// Read `x,y WxH`.
    ///
    /// # Errors
    /// [`GeometryProblem::BadForm`], [`GeometryProblem::NotANumber`], [`GeometryProblem::FrameNegative`].
    pub fn parse(text: &str) -> Result<Self, GeometryProblem> {
        let (origin, size) = text
            .trim()
            .split_once(' ')
            .ok_or(GeometryProblem::BadForm)?;
        let (width, height) = size
            .trim()
            .split_once('x')
            .ok_or(GeometryProblem::BadForm)?;
        if height.contains('x') {
            return Err(GeometryProblem::BadForm);
        }
        Self::new(Point::parse(origin)?, number(width)?, number(height)?)
    }

    /// The upper-left corner.
    #[must_use]
    pub fn origin(&self) -> &Point {
        &self.origin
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

    /// The box the frame covers.
    ///
    /// # Errors
    /// [`GeometryProblem::OutOfRange`] when the far corner does not fit the number.
    pub fn bounds(&self) -> Result<Bounds, GeometryProblem> {
        let far = Point::new(
            self.origin.x().checked_add(&self.width)?,
            self.origin.y().checked_add(&self.height)?,
        );
        Bounds::between(self.origin, far)
    }
}

impl fmt::Display for Frame {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}x{}", self.origin, self.width, self.height)
    }
}

/// One side of a map: where the old box starts and is long, where the new frame starts and is long.
#[derive(Clone, Copy, Debug)]
struct Axis {
    from: Decimal,
    to: Decimal,
    old: Decimal,
    new: Decimal,
}

impl Axis {
    fn length(&self, value: &Decimal) -> Result<Decimal, GeometryProblem> {
        if self.old == self.new {
            Ok(*value)
        } else if self.old.is_zero() {
            Err(GeometryProblem::FrameFlat)
        } else {
            Ok(value.scaled(&self.new, &self.old)?)
        }
    }

    fn place(&self, value: &Decimal) -> Result<Decimal, GeometryProblem> {
        Ok(self
            .to
            .checked_add(&self.length(&value.checked_sub(&self.from)?)?)?)
    }
}

/// The map from the box a shape lies in to the frame it is put at: every place and every length of the shape goes through it.
#[derive(Clone, Copy, Debug)]
pub struct Remap {
    across: Axis,
    down: Axis,
}

impl Remap {
    /// The map from `from` (the box the shape has) to `to`.
    ///
    /// # Errors
    /// [`GeometryProblem::OutOfRange`] when a number does not fit.
    pub fn between(from: &Bounds, to: &Frame) -> Result<Self, GeometryProblem> {
        Ok(Self {
            across: Axis {
                from: *from.min().x(),
                to: *to.origin.x(),
                old: from.max().x().checked_sub(from.min().x())?,
                new: to.width,
            },
            down: Axis {
                from: *from.min().y(),
                to: *to.origin.y(),
                old: from.max().y().checked_sub(from.min().y())?,
                new: to.height,
            },
        })
    }

    /// Where a place goes.
    ///
    /// # Errors
    /// [`GeometryProblem::NotExact`], [`GeometryProblem::FrameFlat`] or [`GeometryProblem::OutOfRange`].
    pub fn point(&self, at: &Point) -> Result<Point, GeometryProblem> {
        Ok(Point::new(self.x(at.x())?, self.y(at.y())?))
    }

    /// Where a horizontal place goes.
    ///
    /// # Errors
    /// As [`Remap::point`].
    pub fn x(&self, value: &Decimal) -> Result<Decimal, GeometryProblem> {
        self.across.place(value)
    }

    /// Where a vertical place goes.
    ///
    /// # Errors
    /// As [`Remap::point`].
    pub fn y(&self, value: &Decimal) -> Result<Decimal, GeometryProblem> {
        self.down.place(value)
    }

    /// A length along the width.
    ///
    /// # Errors
    /// As [`Remap::point`].
    pub fn across(&self, value: &Decimal) -> Result<Decimal, GeometryProblem> {
        self.across.length(value)
    }

    /// A length along the height.
    ///
    /// # Errors
    /// As [`Remap::point`].
    pub fn down(&self, value: &Decimal) -> Result<Decimal, GeometryProblem> {
        self.down.length(value)
    }

    /// Whether both sides scale the same (an arc that is turned only keeps its shape then).
    #[must_use]
    pub fn is_uniform(&self) -> bool {
        let left = self.across.old.checked_mul(&self.down.new);
        left.is_ok() && left == self.down.old.checked_mul(&self.across.new)
    }
}
