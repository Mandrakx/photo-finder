use photo_finder_indexer::metadata::{normalize_exiftool, DateSource, MetadataError};
use serde_json::{json, Value};

fn normalize(tags: Value) -> photo_finder_indexer::metadata::ExtractedMetadata {
    normalize_exiftool(&serde_json::to_vec(&[tags]).unwrap(), None).unwrap()
}

#[test]
fn normalizes_grouped_output_and_keeps_raw_gps() {
    let m = normalize(json!({
        "ExifIFD:DateTimeOriginal":"2024:02:29 16:42:03",
        "ExifIFD:OffsetTimeOriginal":"+02:00", "ExifIFD:SubSecTimeOriginal":"031",
        "IFD0:Make":"Fabricant", "IFD0:Model":"Boîtier", "ExifIFD:LensModel":"50 mm",
        "ExifIFD:FNumber":2.8, "ExifIFD:ExposureTime":0.008, "ExifIFD:ISO":400,
        "IFD0:Orientation":6, "IFD1:Orientation":1,
        "GPS:GPSLatitude":"12.5", "GPS:GPSLongitude":45.3,
        "GPS:GPSLatitudeRef":"S", "GPS:GPSLongitudeRef":"W",
        "IPTC:Keywords":[" Été ", "Aix, France"], "XMP-dc:Subject":["ÉTÉ","Famille"]
    }));
    let date = m.date.unwrap();
    assert_eq!(date.local, "2024-02-29T16:42:03.031");
    assert_eq!(date.offset.as_deref(), Some("+02:00"));
    assert_eq!(
        date.source,
        DateSource::CaptureTag("ExifIFD:DateTimeOriginal")
    );
    assert_eq!(m.make.as_deref(), Some("Fabricant"));
    assert_eq!(m.model.as_deref(), Some("Boîtier"));
    assert_eq!(m.lens.as_deref(), Some("50 mm"));
    assert_eq!(m.aperture_f_number, Some(2.8));
    assert_eq!(m.exposure_seconds, Some(0.008));
    assert_eq!(m.iso, Some(400));
    assert_eq!(m.orientation, Some(6));
    let gps = m.gps.unwrap();
    assert_eq!(gps.group, "GPS");
    assert_eq!(gps.decimal_degrees, Some((-12.5, -45.3)));
    assert_eq!(gps.raw_latitude, Some(json!("12.5")));
    assert_eq!(gps.raw_longitude_ref, Some(json!("W")));
    assert_eq!(m.keywords, ["Été", "Aix, France", "Famille"]);
}

#[test]
fn uses_valid_alternatives_and_offsets_only_from_the_chosen_date() {
    let m = normalize(json!({
        "ExifIFD:DateTimeOriginal":"2023:02:29 20:30:40", "ExifIFD:OffsetTimeOriginal":"+03:00",
        "XMP-exif:DateTimeOriginal":"2023-02-28T20:30:40", "ExifIFD:ISO":"unknown",
        "XMP-exif:ISOSpeedRatings":[800], "XMP-exif:ExposureTime":"1/125",
        "IFD0:Orientation":11, "XMP-tiff:Orientation":8,
        "IFD0:Model": {}, "XMP-tiff:Model":"Autre appareil", "XMP-aux:Lens":"Objectif",
        "IPTC:Keywords":"Légende", "XMP-dc:Subject":["Légende",null,15," "]
    }));
    let date = m.date.unwrap();
    assert_eq!(date.local, "2023-02-28T20:30:40");
    assert_eq!(date.offset, None);
    assert_eq!(
        date.source,
        DateSource::CaptureTag("XMP-exif:DateTimeOriginal")
    );
    assert_eq!(m.exposure_seconds, Some(0.008));
    assert_eq!(m.iso, Some(800));
    assert_eq!(m.orientation, Some(8));
    assert_eq!(m.model.as_deref(), Some("Autre appareil"));
    assert_eq!(m.lens.as_deref(), Some("Objectif"));
    assert_eq!(m.keywords, ["Légende"]);
    assert!(m.gps.is_none());
}

#[test]
fn falls_back_to_original_timestamp_only_and_marks_provenance() {
    let data = br#"[{"System:FileModifyDate":"2026:03:04 15:00:00+02:00","ExifIFD:DateTimeOriginal":"0000:00:00 00:00:00"}]"#;
    assert!(normalize_exiftool(data, None).unwrap().date.is_none());
    let date = normalize_exiftool(data, Some("2025-01-30T00:01:02.07Z"))
        .unwrap()
        .date
        .unwrap();
    assert_eq!(date.local, "2025-01-30T00:01:02.07");
    assert_eq!(date.offset.as_deref(), Some("+00:00"));
    assert_eq!(date.source, DateSource::OriginalFileModified);
}

#[test]
fn preserves_iptc_date_precision_and_offset() {
    let m = normalize(json!({"IPTC:DateCreated":"2022:12:31","IPTC:TimeCreated":"23:30:42-0330"}));
    let date = m.date.unwrap();
    assert_eq!(date.local, "2022-12-31T23:30:42");
    assert_eq!(date.offset.as_deref(), Some("-03:30"));
    assert_eq!(date.source, DateSource::CaptureTag("IPTC:DateCreated"));
    let m = normalize(json!({"IPTC:DateCreated":"2022:12:31","IPTC:TimeCreated":"illisible"}));
    assert_eq!(m.date.unwrap().local, "2022-12-31");
}

#[test]
fn retains_other_fields_when_individual_values_are_unusable() {
    let m = normalize(json!({
        "ExifTool:Warning":"Mauvaise balise", "ExifIFD:FNumber":"NaN",
        "ExifIFD:ExposureTime":"1/0", "ExifIFD:ISO":-1, "IFD0:Orientation":0,
        "IFD0:Make":"Défectu�", "IFD0:Model":"Modèle", "XMP-exif:DateTimeOriginal": "invalid",
        "GPS:GPSLatitude":3, "Composite:GPSLongitude":4
    }));
    assert_eq!(m.model.as_deref(), Some("Modèle"));
    assert!(m.make.is_none() && m.orientation.is_none() && m.iso.is_none());
    assert!(m.aperture_f_number.is_none() && m.exposure_seconds.is_none() && m.date.is_none());
    let gps = m.gps.unwrap();
    assert_eq!(gps.raw_latitude, Some(json!(3)));
    assert!(gps.decimal_degrees.is_none());
}

#[test]
fn gps_checks_boundaries_signs_references_and_incomplete_pairs() {
    for (lat, lon, expected) in [
        (json!(-90), json!(180), Some((-90.0, 180.0))),
        (json!(0), json!(0), Some((0.0, 0.0))),
        (json!(90.01), json!(0), None),
        (json!(0), json!(-180.1), None),
        (json!("illisible"), json!(0), None),
        (json!(0), Value::Null, None),
    ] {
        let gps = normalize(json!({"XMP-exif:GPSLatitude":lat,"XMP-exif:GPSLongitude":lon}))
            .gps
            .unwrap();
        assert_eq!(gps.decimal_degrees, expected);
    }
    for reference in [json!("X"), Value::Null] {
        let gps = normalize(json!({"GPS:GPSLatitude":1,"GPS:GPSLongitude":2,
            "GPS:GPSLatitudeRef": reference,"GPS:GPSLongitudeRef":"E"}))
        .gps
        .unwrap();
        assert_eq!(gps.decimal_degrees, None);
    }
}

#[test]
fn rejects_broken_or_ambiguous_envelopes_and_tool_failures() {
    assert_eq!(
        normalize_exiftool(b"invalid", None),
        Err(MetadataError::InvalidJson)
    );
    for raw in [b"{}".as_slice(), b"[]", b"[{},{}]", b"[null]"] {
        assert_eq!(
            normalize_exiftool(raw, None),
            Err(MetadataError::ExpectedSingleRecord)
        );
    }
    assert_eq!(
        normalize_exiftool(br#"[{"ExifTool:Error":"bad"}]"#, None),
        Err(MetadataError::ToolError)
    );
}
