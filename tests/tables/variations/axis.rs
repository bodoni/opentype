use std::io::Cursor;

use opentype::tables::AxisVariations;
use opentype::tables::variations::axis::segment;
use opentype::tape::Read as TapeRead;
use opentype::value::{Read, Write};

use crate::support::Fixture;

macro_rules! assert_close(
    ($one:expr, $other:expr) => (assert!(($one - $other).abs() < 1e-6, "{} != {}", $one, $other));
);

#[test]
fn apply() {
    let table: AxisVariations = ok!(Read::read(&mut setup!(AdobeVFPrototypeTTF, "avar")));
    let segment = &table.segments()[0];
    assert_close!(segment.apply(-1.0), -1.0);
    assert_close!(segment.apply(0.0), 0.0);
    assert_close!(segment.apply(1.0), 1.0);
    // A record is hit exactly.
    assert_close!(segment.apply(-7731.0 / 16384.0), -9706.0 / 16384.0);
    // The middle of two records is mapped to the middle of their targets.
    assert_close!(
        segment.apply((-16384.0 - 7731.0) / 2.0 / 16384.0),
        (-16384.0 - 9706.0) / 2.0 / 16384.0
    );
    assert_close!(
        segment.apply((342.0 + 6759.0) / 2.0 / 16384.0),
        (674.0 + 6014.0) / 2.0 / 16384.0
    );
    // A coordinate outside the records is shifted as the nearest one is.
    assert_close!(segment.apply(-1.5), -1.5);
    assert_close!(segment.apply(1.5), 1.5);

    // The identity is given by the three required records.
    let segment = &table.segments()[1];
    for coordinate in [-1.0, -0.25, 0.0, 0.75, 1.0] {
        assert_close!(segment.apply(coordinate), coordinate);
    }

    // No records leave the coordinate intact, and one shifts it.
    let mut segment = segment::Records::default();
    assert_close!(segment.apply(0.5), 0.5);
    segment.records.push(segment::Record {
        from_coordinate: truetype::q16(0),
        to_coordinate: truetype::q16(4096),
    });
    assert_close!(segment.apply(0.5), 0.75);
}

#[test]
fn read() {
    let table: AxisVariations = ok!(Read::read(&mut setup!(AdobeVFPrototypeTTF, "avar")));
    assert!(matches!(table, AxisVariations::Version1(_)));
    assert!(table.map().is_none());
    assert!(table.variations().is_none());
    let segments = table.segments();
    assert_eq!(segments.len(), 2);
    assert_eq!(segments[0].records.len(), 7);
    assert_eq!(segments[1].records.len(), 3);
    assert_eq!(segments[0].records[1].from_coordinate, truetype::q16(-7731));
    assert_eq!(segments[0].records[1].to_coordinate, truetype::q16(-9706));

    let table: AxisVariations = ok!(Read::read(&mut setup!(KalniaGlaze, "avar")));
    let segments = table.segments();
    assert_eq!(segments.len(), 2);
    assert_eq!(segments[0].records.len(), 8);
    assert_eq!(segments[1].records.len(), 3);
}

#[test]
#[rustfmt::skip]
fn read_version2() {
    let data = vec![
        0, 2, 0, 0, // majorVersion, minorVersion
        0, 0, // reserved
        0, 1, // axisCount
        0, 0, // positionMapCount
        0, 0, 0, 18, // axisIndexMapOffset
        0, 0, 0, 23, // varStoreOffset
        // One entry referring to the first delta set of the first record.
        0, 0, 0, 1, 0,
        // No records.
        0, 1, 0, 0, 0, 8, 0, 0,
        // No regions.
        0, 1, 0, 0,
    ];
    let table: AxisVariations = ok!(Read::read(&mut Cursor::new(&data)));
    assert!(matches!(table, AxisVariations::Version2(_)));
    assert_eq!(table.segments().len(), 1);
    assert_eq!(ok!(table.map()).get(0), Some((0, 0)));
    assert_eq!(ok!(table.variations()).regions.axis_count, 1);

    let other: AxisVariations = ok!(Read::read(&mut Cursor::new(ok!(table.to_bytes()))));
    assert_eq!(ok!(other.map()).get(0), Some((0, 0)));
    assert_eq!(ok!(other.variations()).regions.axis_count, 1);

    let mut data = data;
    data[1] = 3;
    assert!(AxisVariations::read(&mut Cursor::new(&data)).is_err());
}

#[test]
fn write() {
    for (fixture, size) in [
        (Fixture::AdobeVFPrototypeTTF, 52),
        (Fixture::KalniaGlaze, 56),
    ] {
        let mut tape = crate::support::setup(fixture, Some("avar"));
        let data = ok!(tape.take_bytes(size));
        let table: AxisVariations = ok!(Read::read(&mut Cursor::new(&data)));
        assert_eq!(ok!(table.to_bytes()), data);
    }
}
