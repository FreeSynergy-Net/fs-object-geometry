# Open work – fs-object-geometry

- [ ] 28.12. Release 0.1.0 after the rows; the repo is new: the allowed-sources line and the wasm crate list entry are made by their owners; the `Cargo.lock` is made against the index (needs `fs-object` 0.9.0 and `fs-object-decimal-number` with the arithmetic indexed).
- [ ] 28.12. Operators over these values (shape bounds, outline, hit test, within, fit to a frame) as operator kinds in their own crates, once the operator trait is indexed; the engine adapter (`craft-geom`) stays a foreign crate behind the operator, never inside the value crate.
- [ ] 28.12. Shared accept/refuse cases as data (`tests/data/*.toml`) like the other kinds, when the kind data cards of the object store settle.
