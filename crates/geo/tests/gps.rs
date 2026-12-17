use photo_finder_geo::gps::{normalize_gps, Angle::*, GpsError};

#[test]
fn southern_and_western_hemispheres_are_negative() {
    let r = normalize_gps(
        Some(Dms(33.0, 30.0, 0.0)),
        Some("S"),
        Some(Decimal(70.25)),
        Some("w"),
    );
    assert_eq!(r, Ok(Some((-33.5, -70.25))));
    let r = normalize_gps(
        Some(Decimal(48.5)),
        Some("N"),
        Some(Decimal(2.5)),
        Some("E"),
    );
    assert_eq!(r, Ok(Some((48.5, 2.5))));
}

#[test]
fn exact_bounds_are_accepted_and_beyond_is_refused() {
    let ok = normalize_gps(
        Some(Decimal(90.0)),
        Some("S"),
        Some(Decimal(180.0)),
        Some("W"),
    );
    assert_eq!(ok, Ok(Some((-90.0, -180.0))));
    for (lat, lon) in [(90.000001, 1.0), (1.0, 180.000001), (-1.0, 1.0)] {
        let r = normalize_gps(Some(Decimal(lat)), Some("N"), Some(Decimal(lon)), Some("E"));
        assert_eq!(r, Err(GpsError::OutOfRange));
    }
    let r = normalize_gps(
        Some(Dms(10.0, 60.0, 0.0)),
        Some("N"),
        Some(Decimal(1.0)),
        Some("E"),
    );
    assert_eq!(r, Err(GpsError::OutOfRange));
}

#[test]
fn absence_never_becomes_a_position() {
    assert_eq!(normalize_gps(None, None, None, None), Ok(None));
    assert_eq!(normalize_gps(None, Some(" "), None, Some("")), Ok(None));
    let zero = normalize_gps(Some(Decimal(0.0)), Some("N"), Some(Decimal(0.0)), Some("E"));
    assert_eq!(zero, Ok(None));
    let zero_dms = normalize_gps(
        Some(Dms(0.0, 0.0, 0.0)),
        Some("S"),
        Some(Decimal(0.0)),
        Some("W"),
    );
    assert_eq!(zero_dms, Ok(None));
}

#[test]
fn single_axis_or_missing_reference_is_incomplete() {
    let lat = Some(Decimal(10.0));
    assert_eq!(
        normalize_gps(lat, Some("N"), None, None),
        Err(GpsError::Incomplete)
    );
    assert_eq!(
        normalize_gps(None, None, lat, Some("E")),
        Err(GpsError::Incomplete)
    );
    assert_eq!(
        normalize_gps(lat, None, lat, Some("E")),
        Err(GpsError::Incomplete)
    );
    assert_eq!(
        normalize_gps(lat, Some("N"), lat, None),
        Err(GpsError::Incomplete)
    );
    assert_eq!(
        normalize_gps(None, Some("N"), None, Some("E")),
        Err(GpsError::Incomplete)
    );
}

#[test]
fn invalid_references_and_non_finite_values_are_refused() {
    let v = Some(Decimal(10.0));
    assert_eq!(
        normalize_gps(v, Some("E"), v, Some("E")),
        Err(GpsError::InvalidReference)
    );
    assert_eq!(
        normalize_gps(v, Some("N"), v, Some("X")),
        Err(GpsError::InvalidReference)
    );
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let r = normalize_gps(Some(Decimal(bad)), Some("N"), v, Some("E"));
        assert_eq!(r, Err(GpsError::NotFinite));
        let r = normalize_gps(Some(Dms(1.0, bad, 0.0)), Some("N"), v, Some("E"));
        assert_eq!(r, Err(GpsError::NotFinite));
    }
}
