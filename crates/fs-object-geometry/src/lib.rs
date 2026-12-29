//! Pattern: Value kinds of the object contract – points, extents, boxes and frames on a plane (a canvas), as exact decimals.
//!
//! One value set for every module that draws, lays out or hit-tests: a drawing, a board, a map overlay. The numbers are exact
//! (`fs-object-decimal-number`), never floats; a float appears only at the edge of an engine ([`Point::to_floats`], [`Point::from_floats`]).
//! The exact math of boxes and frames is here as plain pure functions on the values ([`Bounds::union`], [`Bounds::touches`],
//! [`Bounds::contains`], [`Remap`], [`Ceiling`]): a result is exact or a refusal, never a rounded number.
//!
//! The plane has no unit: the unit belongs to the layer or the frame a value is used in. The canonical text has ONE rule: the numbers in their
//! decimal canonical form (no `+`, no spaces, the written scale kept), the separators `,` `x` `..` and one space in a frame; a text with
//! spaces around a number is read, the stored text never has them.
//!
//! Not here: shapes, path text (the format packages), drag meaning, engines. Earth coordinates are another value (`fs-object-geo-point`):
//! a canvas point is no latitude.
//!
//! The crate depends on `fs-core-objects` and `fs-object-decimal-number` among the FreeSynergy crates.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod bounds;
mod ceiling;
mod frame;
mod kinds;
mod point;
mod problem;

pub use bounds::{Bounds, Reach};
pub use ceiling::{Admit, CEILING_TEXT, Ceiling};
pub use frame::{Frame, Remap};
pub use kinds::{PlaneBounds, PlaneExtent, PlaneFrame, PlanePoint};
pub use point::{Extent, Point};
pub use problem::GeometryProblem;
