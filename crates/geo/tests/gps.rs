use photo_finder_geo::gps::{normalize_gps, Angle::*, GpsError};

#[test]
fn southern_and_western_hemispheres_are_negative() {
    let r = normalize_gps(
        Some(Dms(33.0, 30.0, 0.0)),
        Some(" s "),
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
fn hemispheres_are_applied_independently() {
    let latitude = Some(Dms(12.0, 15.0, 45.0));
    let longitude = Some(Dms(30.0, 30.0, 0.0));
    assert_eq!(
        normalize_gps(latitude, Some("N"), longitude, Some("W")),
        Ok(Some((12.2625, -30.5)))
    );
    assert_eq!(
        normalize_gps(latitude, Some("S"), longitude, Some("E")),
        Ok(Some((-12.2625, 30.5)))
    );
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
fn single_zero_coordinate_is_valid() {
    assert_eq!(
        normalize_gps(Some(Decimal(0.0)), Some("N"), Some(Decimal(2.0)), Some("E")),
        Ok(Some((0.0, 2.0)))
    );
    assert_eq!(
        normalize_gps(Some(Decimal(2.0)), Some("S"), Some(Decimal(0.0)), Some("W")),
        Ok(Some((-2.0, 0.0)))
    );
}

#[test]
fn dms_bounds_reject_excess_even_if_it_rounds_to_the_limit() {
    assert_eq!(
        normalize_gps(
            Some(Dms(90.0, 0.0, 0.0)),
            Some("N"),
            Some(Dms(180.0, 0.0, 0.0)),
            Some("E"),
        ),
        Ok(Some((90.0, 180.0)))
    );
    for (latitude, longitude) in [
        (Dms(90.0, 0.0, 1e-12), Decimal(1.0)),
        (Decimal(1.0), Dms(180.0, 1e-12, 0.0)),
        (Dms(89.5, 29.5, 30.0 + 1e-14), Decimal(1.0)),
    ] {
        let result = normalize_gps(Some(latitude), Some("N"), Some(longitude), Some("E"));
        assert_eq!(result, Err(GpsError::OutOfRange));
    }
    assert_eq!(
        normalize_gps(
            Some(Dms(89.0, 59.0, 59.5)),
            Some("N"),
            Some(Dms(179.0, 59.0, 59.5)),
            Some("E"),
        ),
        Ok(Some((90.0 - 0.5 / 3600.0, 180.0 - 0.5 / 3600.0)))
    );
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
        normalize_gps(lat, Some("N"), lat, Some(" \t ")),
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
        for angle in [Dms(bad, 0.0, 0.0), Dms(1.0, bad, 0.0), Dms(1.0, 0.0, bad)] {
            let r = normalize_gps(v, Some("N"), Some(angle), Some("E"));
            assert_eq!(r, Err(GpsError::NotFinite));
        }
    }
}

#[test]
fn invalid_dms_components_are_refused() {
    for angle in [
        Dms(-1.0, 30.0, 0.0),
        Dms(10.0, -1.0, 0.0),
        Dms(10.0, 0.0, -1.0),
        Dms(10.0, 60.0, 0.0),
        Dms(10.0, 0.0, 60.0),
    ] {
        let r = normalize_gps(Some(angle), Some("N"), Some(Decimal(1.0)), Some("E"));
        assert_eq!(r, Err(GpsError::OutOfRange));
    }
}
