//! The four kinds of object of the plane: `PlanePoint`, `PlaneExtent`, `PlaneBounds`, `PlaneFrame`.
//!
//! Pattern: Template method with a sealed call – each kind brings its check, only the contract (`Object::make`) calls it.
//!
//! The check of every kind also holds the value against the default (code) ceiling of 1e15 (`Ceiling`): a stored value is never wider.
//!
//! Plain vocabulary of a drawing, so every kind is `Open` (no mask), sight everyone, the widest ceiling for an AI seat; a stricter use is
//! the field's business (a composite slot is never weaker than its leaf kind), never a change of the kind. A weakening is a breaking
//! change of a kind: the golden row in `tests/declaration.rs` turns red and forces the `VERSION` step in the same head.

use fs_core_objects::{AiCeiling, CheckToken, Declared, Kind, Marking, Sight};

use crate::{Admit, Bounds, Ceiling, Extent, Frame, GeometryProblem, Point};

macro_rules! plane_kind {
    ($(#[$doc:meta])* $kind:ident, $name:literal, $value:ty) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug)]
        pub struct $kind;

        impl Declared for $kind {
            const NAME: &'static str = $name;
            const VERSION: u32 = 1;
            const MARKING: Marking = Marking::Open;
            const SIGHT: Sight = Sight::Everyone;
            const AI_CEILING: AiCeiling = AiCeiling::ReadWrite;
        }

        impl Kind for $kind {
            type Value = $value;
            type Problem = GeometryProblem;

            fn check(_token: &CheckToken, raw: &str) -> Result<$value, GeometryProblem> {
                let value = <$value>::parse(raw)?;
                value.admit(&Ceiling::default())?;
                Ok(value)
            }

            fn text(value: &$value) -> String {
                value.to_string()
            }
        }
    };
}

plane_kind!(
    /// The kind of object "point on the plane": `Object::<PlanePoint>::make(id, "12.5,-3")`.
    PlanePoint,
    "plane-point",
    Point
);
plane_kind!(
    /// The kind of object "width and height above zero": `Object::<PlaneExtent>::make(id, "800x600")`.
    PlaneExtent,
    "plane-extent",
    Extent
);
plane_kind!(
    /// The kind of object "box": `Object::<PlaneBounds>::make(id, "0,0..10,5")`.
    PlaneBounds,
    "plane-bounds",
    Bounds
);
plane_kind!(
    /// The kind of object "frame" (a place and a size, a flat side allowed): `Object::<PlaneFrame>::make(id, "1,2 10x0")`.
    PlaneFrame,
    "plane-frame",
    Frame
);
