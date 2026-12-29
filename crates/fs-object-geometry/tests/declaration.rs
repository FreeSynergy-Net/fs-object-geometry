//! The golden declaration rows of the four kinds: a weakening (a lower marking, a wider sight, a higher ceiling) turns this red and forces the
//! `VERSION` step of the kind in the same head.

use fs_core_objects::{AiCeiling, Declaration, Declared, Marking, Sight, declaration_of};
use fs_object_geometry::{PlaneBounds, PlaneExtent, PlaneFrame, PlanePoint};

fn open_row() -> Declaration {
    Declaration::new(Marking::Open, Sight::Everyone, AiCeiling::ReadWrite)
}

#[test]
fn the_golden_declaration_rows_of_the_plane_kinds() {
    assert_eq!(declaration_of::<PlanePoint>(), open_row());
    assert_eq!(declaration_of::<PlaneExtent>(), open_row());
    assert_eq!(declaration_of::<PlaneBounds>(), open_row());
    assert_eq!(declaration_of::<PlaneFrame>(), open_row());
    assert_eq!(PlanePoint::NAME, "plane-point");
    assert_eq!(PlaneExtent::NAME, "plane-extent");
    assert_eq!(PlaneBounds::NAME, "plane-bounds");
    assert_eq!(PlaneFrame::NAME, "plane-frame");
    assert_eq!(
        PlanePoint::VERSION + PlaneExtent::VERSION + PlaneBounds::VERSION + PlaneFrame::VERSION,
        4
    );
}
