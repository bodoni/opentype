use opentype::tables::HorizontalMetricsVariations;
use opentype::value::Read;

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
fn write() {
    crate::support::round_trip::<HorizontalMetricsVariations>(Fixture::AdobeVFPrototypeTTF, "HVAR");
    crate::support::round_trip::<HorizontalMetricsVariations>(Fixture::KalniaGlaze, "HVAR");
}
