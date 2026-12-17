use photo_finder_indexer::metadata::normalize_exiftool;
use serde_json::{json, Value};

fn degrees(tags: Value) -> Option<(f64, f64)> {
    let m = normalize_exiftool(&serde_json::to_vec(&[tags]).unwrap(), None).unwrap();
    m.gps.and_then(|g| g.decimal_degrees)
}

#[test]
fn southern_and_western_references_give_negative_degrees() {
    let t = json!({"GPS:GPSLatitude":33.9,"GPS:GPSLatitudeRef":"s",
        "GPS:GPSLongitude":151.2,"GPS:GPSLongitudeRef":"W"});
    assert_eq!(degrees(t), Some((-33.9, -151.2)));
    let t = json!({"GPS:GPSLatitude":10,"GPS:GPSLatitudeRef":"N",
        "GPS:GPSLongitude":20,"GPS:GPSLongitudeRef":"E"});
    assert_eq!(degrees(t), Some((10.0, 20.0)));
}

#[test]
fn invalid_reference_or_out_of_range_gives_none() {
    let base = |lat_ref: Value, lat: f64| {
        json!({"GPS:GPSLatitude":lat,"GPS:GPSLatitudeRef":lat_ref,
            "GPS:GPSLongitude":2,"GPS:GPSLongitudeRef":"E"})
    };
    assert_eq!(degrees(base(json!("X"), 1.0)), None);
    assert_eq!(degrees(base(json!(5), 1.0)), None);
    assert_eq!(degrees(base(json!("N"), 90.5)), None);
    assert_eq!(degrees(base(json!("N"), -1.0)), None);
}

#[test]
fn zero_pair_and_absence_give_no_position() {
    let zero = json!({"GPS:GPSLatitude":0,"GPS:GPSLatitudeRef":"N",
        "GPS:GPSLongitude":0,"GPS:GPSLongitudeRef":"E"});
    assert_eq!(degrees(zero), None);
    assert_eq!(degrees(json!({"IFD0:Model":"X"})), None);
}
