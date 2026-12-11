use std::io::Cursor;

use opentype::tables::HorizontalMetricsVariations;
use opentype::value::{Read, Write};

use crate::support::Fixture;

#[test]
#[rustfmt::skip]
fn advance_width() {
    for (fixture, glyph_count, sums, values) in [
        (
            Fixture::AdobeVFPrototypeTTF,
            313,
            [2674.65, -1106.4],
            [(0, [0.0, 0.0]), (5, [18.9, -4.2]), (40, [-3.0, 1.8]), (312, [18.9, -4.2])],
        ),
        (
            Fixture::KalniaGlaze,
            1138,
            [295927.83, 84029.25],
            [(0, [245.0, 87.5]), (5, [307.56, 93.75]), (40, [137.06, 29.75]), (1137, [370.68, 120.0])],
        ),
    ] {
        let table: HorizontalMetricsVariations =
            ok!(Read::read(&mut crate::support::setup(fixture, Some("HVAR"))));
        assert!(table.advance_width_map.is_some());
        assert!(table.left_side_bearing_map.is_none());
        assert!(table.right_side_bearing_map.is_none());
        for (j, coordinates) in [[0.3, 0.7], [-0.6, 0.25]].iter().enumerate() {
            let sum = (0..glyph_count)
                .map(|glyph_id| ok!(table.advance_width(glyph_id, coordinates)) as f64)
                .sum::<f64>();
            assert!((sum - sums[j]).abs() < 5e-2, "{} != {}", sum, sums[j]);
            for (glyph_id, values) in values {
                let value = ok!(table.advance_width(glyph_id, coordinates));
                assert!((value - values[j]).abs() < 1e-2, "{} != {}", value, values[j]);
            }
            assert!(table.left_side_bearing(0, coordinates).is_none());
            assert!(table.right_side_bearing(0, coordinates).is_none());
        }
        // The default instance has no deltas.
        assert_eq!(table.advance_width(5, &[0.0, 0.0]), Some(0.0));
    }
}

#[test]
#[rustfmt::skip]
fn advance_width_without_map() {
    let data = vec![
        0, 1, 0, 0, // majorVersion, minorVersion
        0, 0, 0, 20, // itemVariationStoreOffset
        0, 0, 0, 0, // advanceWidthMappingOffset
        0, 0, 0, 0, // lsbMappingOffset
        0, 0, 0, 56, // rsbMappingOffset
        // One record with two items, one per glyph, with one 8-bit delta each.
        0, 1, 0, 0, 0, 12, 0, 1, 0, 0, 0, 22,
        // One axis and one region from 0 to 1.
        0, 1, 0, 1, 0x00, 0x00, 0x40, 0x00, 0x40, 0x00,
        0, 2, 0, 0, 0, 1, 0, 0, 10, 0xec,
        // Padding.
        0, 0, 0, 0,
        // Both glyphs refer to the second item.
        0, 0, 0, 2, 1, 1,
    ];
    let table: HorizontalMetricsVariations = ok!(Read::read(&mut Cursor::new(&data)));
    assert!(table.advance_width_map.is_none());
    // The glyphs map to the items of the first record in order.
    assert_eq!(table.advance_width(0, &[0.5]), Some(5.0));
    assert_eq!(table.advance_width(1, &[0.5]), Some(-10.0));
    assert_eq!(table.advance_width(2, &[0.5]), None);
    assert_eq!(table.left_side_bearing(0, &[0.5]), None);
    assert_eq!(table.right_side_bearing(0, &[1.0]), Some(-20.0));
    // An index past the end of a map refers to its last entry.
    assert_eq!(table.right_side_bearing(7, &[1.0]), Some(-20.0));

    let other: HorizontalMetricsVariations =
        ok!(Read::read(&mut Cursor::new(ok!(table.to_bytes()))));
    assert_eq!(other.advance_width(1, &[0.5]), Some(-10.0));
    assert_eq!(other.right_side_bearing(0, &[1.0]), Some(-20.0));
}

#[test]
fn write() {
    crate::support::round_trip::<HorizontalMetricsVariations>(Fixture::AdobeVFPrototypeTTF, "HVAR");
    crate::support::round_trip::<HorizontalMetricsVariations>(Fixture::KalniaGlaze, "HVAR");
}
