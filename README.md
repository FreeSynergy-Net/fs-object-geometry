# fs-object-geometry

Points, extents, boxes and frames on a plane (a canvas) as value kinds of the object contract (`fs-object`): the kinds `PlanePoint` (`x,y`), `PlaneExtent` (`WxH`, both above zero), `PlaneBounds` (`x1,y1..x2,y2`) and `PlaneFrame` (`x,y WxH`, a flat side allowed). The numbers are exact decimals (`fs-object-decimal-number`), never floats; a float appears only at the edge of an engine (`Point::to_floats`, `Point::from_floats`).

The exact math is here as plain pure functions on the values: box union, touch, hold, contain, grow by a reach; `Remap` carries a shape from the box it has to the frame it is given (a scale that would have to round is refused); `Ceiling` keeps every coordinate within ±1e15 or a stricter bound. An object is made only through the contract: `Object::<PlanePoint>::make(id, "12.5,-3")`.

Every kind declares: marking `Open`, sight everyone, AI ceiling read and write (plain vocabulary of a drawing; the field narrows it). A weakening is a breaking change (the golden row in `tests/declaration.rs`).

Not here: shapes, path text (format packages), drag meaning, engines, the operators (bounds of a shape, hit test, fit to a frame) over these values: they come as operator kinds in their own crates once the operator trait is indexed. Earth coordinates are `fs-object-geo-point`.

AI participation: written with Claude Sonnet 5.5.
