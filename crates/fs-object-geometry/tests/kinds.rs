//! Rows of the four kinds through the object contract (the only public way in), and of the exact math.

use fs_core_objects::Object;
use fs_object_geometry::{
    Bounds, Ceiling, Frame, GeometryProblem, PlaneBounds, PlaneExtent, PlaneFrame, PlanePoint,
    Point, Reach, Remap,
};

fn id() -> fs_core_objects::ObjectId {
    fs_core_objects::ObjectId::from_bytes([1, 2, 3, 4, 5, 6, 0x70, 8, 0x80, 1, 2, 3, 4, 5, 6, 7])
        .expect("a version 7 id")
}

fn canonical<K: fs_core_objects::Kind>(raw: &str) -> String {
    let made = Object::<K>::make(id(), raw).expect("accepted");
    K::text(made.object.value())
}

#[test]
fn the_contract_keeps_the_canonical_text() {
    assert_eq!(canonical::<PlanePoint>("12.50,-3"), "12.50,-3");
    assert_eq!(canonical::<PlanePoint>(" .5 , 5. "), "0.5,5");
    assert_eq!(canonical::<PlanePoint>("+5,-0.50"), "5,-0.50");
    assert_eq!(canonical::<PlaneFrame>(" 1,2   10 x 0 "), "1,2 10x0");
    assert_eq!(canonical::<PlaneExtent>("800x600"), "800x600");
    assert_eq!(canonical::<PlaneBounds>("0,0..10,5"), "0,0..10,5");
    assert_eq!(canonical::<PlaneFrame>("1,2 10x0"), "1,2 10x0");
}

#[test]
fn every_refusal_has_its_word() {
    let word = |r: Result<Point, GeometryProblem>| r.unwrap_err().word();
    assert_eq!(word(Point::parse("1")), "BadForm");
    assert_eq!(word(Point::parse("1,2,3")), "BadForm");
    assert_eq!(word(Point::parse("1,a")), "NotANumber");
    assert_eq!(word(Point::parse("1e3,2")), "NotANumber");
    assert_eq!(
        fs_object_geometry::Extent::parse("0x5").unwrap_err().word(),
        "ExtentNotPositive"
    );
    assert_eq!(
        fs_object_geometry::Extent::parse("-1x5")
            .unwrap_err()
            .word(),
        "ExtentNotPositive"
    );
    assert_eq!(
        Bounds::parse("5,5..1,9").unwrap_err().word(),
        "BoundsInverted"
    );
    assert_eq!(
        Frame::parse("0,0 -1x2").unwrap_err().word(),
        "FrameNegative"
    );
    assert_eq!(Reach::parse("-1").unwrap_err().word(), "ExtentNotPositive");
    assert!(Object::<PlanePoint>::make(id(), "").is_err());
}

#[test]
fn boxes_union_touch_hold_and_grow() {
    let a = Bounds::parse("0,0..10,10").unwrap();
    let b = Bounds::parse("10,10..20,20").unwrap();
    let c = Bounds::parse("11,0..12,1").unwrap();
    assert_eq!(a.union(&c).to_string(), "0,0..12,10");
    assert!(a.touches(&b) && !a.touches(&c));
    assert!(a.holds(&Point::parse("10,0").unwrap()) && !a.holds(&Point::parse("10.1,0").unwrap()));
    assert!(a.union(&b).contains(&a) && !a.contains(&b));
    assert_eq!(
        a.grown(&Reach::parse("0.5").unwrap()).unwrap().to_string(),
        "-0.5,-0.5..10.5,10.5"
    );
}

#[test]
fn a_frame_carries_a_shape_exactly_or_refuses() {
    let from = Bounds::parse("0,0..10,10").unwrap();
    let map = Remap::between(&from, &Frame::parse("100,100 20x5").unwrap()).unwrap();
    assert_eq!(
        map.point(&Point::parse("5,5").unwrap())
            .unwrap()
            .to_string(),
        "110,102.5"
    );
    assert!(!map.is_uniform());
    let same = Remap::between(&from, &Frame::parse("0,0 10x10").unwrap()).unwrap();
    assert_eq!(
        same.point(&Point::parse("1,2").unwrap())
            .unwrap()
            .to_string(),
        "1,2"
    );
    let odd = Remap::between(
        &Bounds::parse("0,0..3,3").unwrap(),
        &Frame::parse("0,0 1x1").unwrap(),
    )
    .unwrap();
    assert_eq!(
        odd.point(&Point::parse("1,1").unwrap()),
        Err(GeometryProblem::NotExact)
    );
    let flat = Remap::between(
        &Bounds::parse("0,0..0,5").unwrap(),
        &Frame::parse("0,0 2x5").unwrap(),
    )
    .unwrap();
    assert_eq!(flat.x(&dec("0")), Err(GeometryProblem::FrameFlat));
}

fn dec(text: &str) -> fs_object_decimal_number::Decimal {
    fs_object_decimal_number::Decimal::parse(text).unwrap()
}

#[test]
fn the_ceiling_never_widens_and_admits_either_side() {
    let default = Ceiling::default();
    assert!(Ceiling::parse("1000000000000001").is_err());
    let small = Ceiling::parse("100").unwrap();
    assert!(small.admit(&dec("-100")).is_ok());
    assert_eq!(
        small.admit(&dec("100.01")),
        Err(GeometryProblem::CoordinateTooFar)
    );
    assert!(
        default
            .admit_bounds(&Bounds::parse("-5,-5..5,5").unwrap())
            .is_ok()
    );
    assert!(
        small
            .admit_bounds(&Bounds::parse("-5,-5..500,5").unwrap())
            .is_err()
    );
}

#[test]
fn the_float_edge_round_trips() {
    let at = Point::parse("12.5,-0.1").unwrap();
    let (x, y) = at.to_floats().unwrap();
    assert_eq!(Point::from_floats(x, y).unwrap(), at);
    assert_eq!(
        Point::from_floats(f64::NAN, 0.0),
        Err(GeometryProblem::OutOfRange)
    );
}

#[test]
fn a_stored_value_is_never_wider_than_the_code_ceiling() {
    assert!(Object::<PlanePoint>::make(id(), "1000000000000000,-1000000000000000").is_ok());
    assert!(Object::<PlanePoint>::make(id(), "9000000000000000000,0").is_err());
    assert!(Object::<PlaneExtent>::make(id(), "1x9000000000000000000").is_err());
    assert!(Object::<PlaneBounds>::make(id(), "0,0..1000000000000001,1").is_err());
    assert!(Object::<PlaneFrame>::make(id(), "999999999999999,0 2x1").is_err());
}

#[test]
fn a_high_scale_coordinate_is_carried_exactly() {
    let at = Point::parse("1.000000000000000000,9.000000000000000000").unwrap();
    let map = Remap::between(
        &Bounds::parse("0,0..10,10").unwrap(),
        &Frame::parse("1,1 10x10").unwrap(),
    )
    .unwrap();
    assert_eq!(map.point(&at).unwrap(), Point::parse("2,10").unwrap());
    let grown = Bounds::parse("0,0..9.000000000000000000,1")
        .unwrap()
        .grown(&Reach::parse("1").unwrap())
        .unwrap();
    assert_eq!(grown, Bounds::parse("-1,-1..10,2").unwrap());
}
