use std::io::Cursor;

use opentype::tables::GlyphVariations;
use opentype::tape::Read as TapeRead;
use opentype::value::{Read, Write};

use crate::support::Fixture;

#[test]
#[rustfmt::skip]
fn apply() {
    use opentype::File;
    use opentype::variations::tuple;
    use truetype::tables::glyph_data::description::Record;
    use truetype::tables::{FontHeader, GlyphData, GlyphMapping, MaximumProfile};

    for (fixture, inferred_count, sums) in [
        (
            Fixture::AdobeVFPrototypeTTF,
            185,
            [
                ([0.3, 0.7], [48480.37, -11129.09, 107677.71, 55020.81]),
                ([-0.6, 0.25], [-21854.22, 8910.47, 118453.08, 97713.9]),
            ],
        ),
        (
            Fixture::Gingham,
            0,
            [
                ([0.3, 0.7], [83647.33, 574.55, 83655.47, 11048.49]),
                ([-0.6, 0.25], [28563.25, -254.5, 28563.25, 1791.5]),
            ],
        ),
        (
            Fixture::KalniaGlaze,
            761,
            [
                ([0.3, 0.7], [4111429.04, -17831.94, 4274751.08, 283027.69]),
                ([-0.6, 0.25], [1179894.07, -9661.74, 1224199.27, 37419.56]),
            ],
        ),
    ] {
        let mut tape = crate::support::setup(fixture, None);
        let file = ok!(File::read(&mut tape));
        let font_header = ok!(ok!(file[0].take::<_, FontHeader>(&mut tape)));
        let maximum_profile = ok!(ok!(file[0].take::<_, MaximumProfile>(&mut tape)));
        let glyph_mapping = ok!(ok!(file[0].take_given::<_, GlyphMapping, _>(
            &mut tape,
            (&font_header, &maximum_profile),
        )));
        let glyph_data = ok!(ok!(file[0].take_given::<_, GlyphData, _>(&mut tape, &glyph_mapping)));
        let table = ok!(ok!(file[0].take::<_, GlyphVariations>(&mut tape)));

        let mut other_inferred_count = 0;
        let mut other_sums = [[0f64; 4]; 2];
        for (glyph_id, glyph) in glyph_data.iter().enumerate() {
            let (mut points, end_points) = match glyph.as_ref().map(|glyph| &glyph.description) {
                Some(Record::Simple(description)) => {
                    let mut sum = (0.0, 0.0);
                    let points = description
                        .x
                        .iter()
                        .zip(description.y.iter())
                        .map(|(x, y)| {
                            sum = (sum.0 + *x as f32, sum.1 + *y as f32);
                            sum
                        })
                        .collect::<Vec<_>>();
                    (points, description.end_points.clone())
                }
                Some(Record::Composite(description)) => {
                    (vec![(0.0, 0.0); description.components.len()], vec![])
                }
                _ => (vec![], vec![]),
            };
            points.extend([(0.0, 0.0); 4]);
            let variations = ok!(table.get(glyph_id as u16, points.len()));
            other_inferred_count += variations
                .iter()
                .filter(|variation| variation.point_indices.is_some())
                .count();
            for (i, (coordinates, _)) in sums.iter().enumerate() {
                let values = ok!(tuple::apply(&variations, coordinates, &points, &end_points));
                assert_eq!(values.len(), points.len());
                for (value, point) in values.iter().zip(points.iter()) {
                    let delta = ((value.0 - point.0) as f64, (value.1 - point.1) as f64);
                    other_sums[i][0] += delta.0;
                    other_sums[i][1] += delta.1;
                    other_sums[i][2] += delta.0.abs();
                    other_sums[i][3] += delta.1.abs();
                }
            }
        }
        assert_eq!(other_inferred_count, inferred_count);
        for ((_, sums), other_sums) in sums.iter().zip(other_sums.iter()) {
            for (one, other) in sums.iter().zip(other_sums.iter()) {
                assert!((one - other).abs() < 1e-5 * one.abs().max(1e5), "{one} != {other}");
            }
        }
    }
}

#[test]
#[rustfmt::skip]
fn get() {
    use opentype::File;
    use truetype::tables::glyph_data::description::Record;
    use truetype::tables::{FontHeader, GlyphData, GlyphMapping, MaximumProfile};

    for (fixture, tuple_count, delta_count, x_sum, y_sum, scalar_sums) in [
        (Fixture::AdobeVFPrototypeTTF, 1545, 53113, 118305, -17705, [372.97, 310.0]),
        (Fixture::Gingham, 174, 4314, 119927, 3136, [70.18, 14.5]),
        (Fixture::KalniaGlaze, 3367, 90588, 7782720, 12281, [1360.11, 281.25]),
    ] {
        let mut tape = crate::support::setup(fixture, None);
        let file = ok!(File::read(&mut tape));
        let font_header = ok!(ok!(file[0].take::<_, FontHeader>(&mut tape)));
        let maximum_profile = ok!(ok!(file[0].take::<_, MaximumProfile>(&mut tape)));
        let glyph_mapping = ok!(ok!(file[0].take_given::<_, GlyphMapping, _>(
            &mut tape,
            (&font_header, &maximum_profile),
        )));
        let glyph_data = ok!(ok!(file[0].take_given::<_, GlyphData, _>(&mut tape, &glyph_mapping)));
        let table = ok!(ok!(file[0].take::<_, GlyphVariations>(&mut tape)));

        let mut counts = (0, 0);
        let mut sums = (0i64, 0i64);
        let mut other_scalar_sums = [0f64; 2];
        for (glyph_id, glyph) in glyph_data.iter().enumerate() {
            let point_count = 4 + match glyph.as_ref().map(|glyph| &glyph.description) {
                Some(Record::Simple(description)) => description.x.len(),
                Some(Record::Composite(description)) => description.components.len(),
                _ => 0,
            };
            for record in ok!(table.get(glyph_id as u16, point_count)) {
                assert_eq!(record.x_deltas.len(), record.y_deltas.len());
                match record.point_indices {
                    Some(ref values) => {
                        assert_eq!(values.len(), record.x_deltas.len());
                        assert!(values.iter().all(|value| (*value as usize) < point_count));
                        assert!(values.windows(2).all(|pair| pair[0] < pair[1]));
                    }
                    _ => assert_eq!(record.x_deltas.len(), point_count),
                }
                assert!(record.intermediate.is_none());
                counts.0 += 1;
                counts.1 += record.x_deltas.len();
                sums.0 += record.x_deltas.iter().map(|value| *value as i64).sum::<i64>();
                sums.1 += record.y_deltas.iter().map(|value| *value as i64).sum::<i64>();
                other_scalar_sums[0] += record.scalar(&[0.3, 0.7]) as f64;
                other_scalar_sums[1] += record.scalar(&[-0.6, 0.25]) as f64;
            }
        }
        assert_eq!(counts, (tuple_count, delta_count));
        assert_eq!(sums, (x_sum, y_sum));
        assert!((other_scalar_sums[0] - scalar_sums[0]).abs() < 1e-3);
        assert!((other_scalar_sums[1] - scalar_sums[1]).abs() < 1e-3);
    }

    // The deltas apply to all points.
    let table: GlyphVariations = ok!(Read::read(&mut setup!(AdobeVFPrototypeTTF, "gvar")));
    let records = ok!(table.get(5, 73));
    assert_eq!(records.len(), 5);
    assert_eq!(records[0].peak.coordinates, [truetype::q16(-16384), truetype::q16(0)]);
    assert!(records[0].point_indices.is_none());
    assert_eq!(records[0].x_deltas[..6], [-3, 3, 17, 17, 17, 20]);
    assert_eq!(records[0].y_deltas[..6], [-28, -28, -12, 2, 3, 14]);
    assert_eq!(records[1].peak.coordinates, [truetype::q16(16384), truetype::q16(0)]);
    assert_eq!(records[1].x_deltas[..6], [12, 0, -18, -18, -18, -13]);
    assert_eq!(records[1].y_deltas[..6], [4, 4, -10, -28, -28, -33]);
    // A wrong number of points is detected.
    assert!(table.get(5, 74).is_err());
    // A glyph past the end has no tuple variations.
    assert!(ok!(table.get(313, 4)).is_empty());

    // The deltas apply to some points.
    let table: GlyphVariations = ok!(Read::read(&mut setup!(KalniaGlaze, "gvar")));
    let records = ok!(table.get(5, 6));
    assert!(records[0].point_indices.is_none());
    assert_eq!(records[0].x_deltas, [0, 55, 0, 111, 0, 0]);
    assert_eq!(records[1].peak.coordinates, [truetype::q16(0), truetype::q16(16384)]);
    assert_eq!(ok!(records[1].point_indices.as_ref()), &[1, 3]);
    assert_eq!(records[1].x_deltas, [187, 375]);
    assert_eq!(records[1].y_deltas, [0, 0]);
}

#[test]
#[rustfmt::skip]
fn get_synthetic() {
    use truetype::q16;

    let mut table = GlyphVariations::default();
    table.header.axis_count = 1;
    table.data.push(vec![
        0x80, 0x02, // tupleVariationCount with shared point numbers
        0, 20, // dataOffset
        // An embedded peak with an intermediate region from 0.25 via 0.5 to 1.
        0, 4, 0xc0, 0x00, 0x20, 0x00, 0x10, 0x00, 0x40, 0x00,
        // An embedded peak at -1 with private point numbers.
        0, 14, 0xa0, 0x00, 0xc0, 0x00,
        // Shared point numbers: 1 and 4 as bytes.
        2, 0x01, 1, 3,
        // Deltas: 5 and -5 as bytes, and two zeros.
        0x01, 5, 0xfb, 0x81,
        // Private point numbers: 2 as a word, and 3 and 5 as bytes.
        3, 0x80, 0, 2, 0x01, 1, 2,
        // Deltas: 256 as a word, 1 and -1 as bytes, and three zeros.
        0x40, 1, 0, 0x01, 1, 0xff, 0x82,
    ]);
    let records = ok!(table.get(0, 6));
    assert_eq!(records.len(), 2);

    assert_eq!(records[0].peak.coordinates, [q16(0x2000)]);
    let (start, end) = ok!(records[0].intermediate.as_ref());
    assert_eq!(start.coordinates, [q16(0x1000)]);
    assert_eq!(end.coordinates, [q16(0x4000)]);
    assert_eq!(ok!(records[0].point_indices.as_ref()), &[1, 4]);
    assert_eq!(records[0].x_deltas, [5, -5]);
    assert_eq!(records[0].y_deltas, [0, 0]);
    for (coordinate, scalar) in [
        (0.1, 0.0), (0.25, 0.0), (0.375, 0.5), (0.5, 1.0), (0.75, 0.5), (1.0, 0.0), (-0.5, 0.0),
    ] {
        assert_eq!(records[0].scalar(&[coordinate]), scalar);
    }

    assert_eq!(records[1].peak.coordinates, [q16(-0x4000)]);
    assert!(records[1].intermediate.is_none());
    assert_eq!(ok!(records[1].point_indices.as_ref()), &[2, 3, 5]);
    assert_eq!(records[1].x_deltas, [256, 1, -1]);
    assert_eq!(records[1].y_deltas, [0, 0, 0]);
    for (coordinate, scalar) in [(-1.0, 1.0), (-0.5, 0.5), (0.0, 0.0), (0.5, 0.0)] {
        assert_eq!(records[1].scalar(&[coordinate]), scalar);
    }
    // A missing coordinate is taken to be zero.
    assert_eq!(records[1].scalar(&[]), 0.0);

    // Truncated data are rejected, and so is a shared tuple that does not exist.
    let data = table.data[0].clone();
    table.data[0].pop();
    assert!(table.get(0, 6).is_err());
    table.data[0] = data;
    table.data[0][6] = 0x40;
    assert!(table.get(0, 6).is_err());

    // No data give no tuple variations.
    table.data[0].clear();
    assert!(ok!(table.get(0, 6)).is_empty());
}

#[test]
fn read() {
    let table: GlyphVariations = ok!(Read::read(&mut setup!(AdobeVFPrototypeTTF, "gvar")));
    assert_eq!(table.header.major_version, 1);
    assert_eq!(table.header.minor_version, 0);
    assert_eq!(table.header.axis_count, 2);
    assert_eq!(table.header.shared_tuple_count, 5);
    assert_eq!(table.header.glyph_count, 313);
    assert!(!table.header.flags.has_long_offsets());
    assert_eq!(table.shared_tuples.len(), 5);
    assert_eq!(table.shared_tuples[0].coordinates.len(), 2);
    assert_eq!(table.data.len(), 313);
    assert_eq!(
        table.data[..5]
            .iter()
            .map(|data| data.len())
            .collect::<Vec<_>>(),
        [124, 24, 228, 64, 144],
    );

    let table: GlyphVariations = ok!(Read::read(&mut setup!(KalniaGlaze, "gvar")));
    assert!(table.header.flags.has_long_offsets());
    assert_eq!(table.data.len(), 1138);
}

#[test]
fn remap() {
    use truetype::glyph::{Mapping, Remap};

    for fixture in [
        Fixture::AdobeVFPrototypeTTF,
        Fixture::Gingham,
        Fixture::KalniaGlaze,
    ] {
        let table: GlyphVariations = ok!(Read::read(&mut Cursor::new(bytes(fixture))));
        let glyph_ids = (0..table.data.len() as u16).step_by(3);
        for mapping in [
            Mapping::identity(glyph_ids.clone()),
            Mapping::consecutive(glyph_ids.clone()),
        ] {
            let mut other = table.clone();
            assert!(other.remap(&mapping));
            let other: GlyphVariations = ok!(Read::read(&mut Cursor::new(ok!(other.to_bytes()))));
            // The data of the glyphs kept stay, the others are empty, and so are the shared
            // tuples.
            for (glyph_id, data) in other.data.iter().enumerate() {
                let expected = mapping
                    .iter()
                    .find(|(_, other_glyph_id)| *other_glyph_id as usize == glyph_id)
                    .map(|(glyph_id, _)| table.data[glyph_id as usize].clone())
                    .unwrap_or_default();
                assert_eq!(data, &expected);
            }
            assert_eq!(
                other.header.glyph_count as usize,
                mapping
                    .iter()
                    .map(|(_, glyph_id)| glyph_id as usize + 1)
                    .max()
                    .unwrap(),
            );
            assert_eq!(other.shared_tuples.len(), table.shared_tuples.len());
        }
    }
}

#[test]
fn write() {
    for fixture in [
        Fixture::AdobeVFPrototypeTTF,
        Fixture::Gingham,
        Fixture::KalniaGlaze,
    ] {
        let data = bytes(fixture);
        let table: GlyphVariations = ok!(Read::read(&mut Cursor::new(&data)));
        assert_eq!(ok!(table.to_bytes()), data);

        let mut other = table.clone();
        for data in other.data.iter_mut().skip(1).step_by(2) {
            data.clear();
        }
        let data = ok!(other.to_bytes());
        let other: GlyphVariations = ok!(Read::read(&mut Cursor::new(&data)));
        assert_eq!(other.header.axis_count, table.header.axis_count);
        assert_eq!(other.header.flags, table.header.flags);
        assert_eq!(other.data.len(), table.data.len());
        for (i, (data, original)) in other.data.iter().zip(table.data.iter()).enumerate() {
            if i % 2 == 0 {
                assert_eq!(data, original);
            } else {
                assert!(data.is_empty());
            }
        }
        assert_eq!(other.shared_tuples.len(), table.shared_tuples.len());
        for (tuple, original) in other.shared_tuples.iter().zip(table.shared_tuples.iter()) {
            assert_eq!(tuple.coordinates, original.coordinates);
        }
    }
}

fn bytes(fixture: Fixture) -> Vec<u8> {
    use opentype::File;
    use truetype::Tag;

    let mut tape = crate::support::setup(fixture, None);
    let file = ok!(File::read(&mut tape));
    let record = ok!(file[0]
        .offsets
        .records
        .iter()
        .find(|record| record.tag == Tag(*b"gvar")));
    ok!(tape.jump(record.offset as u64));
    ok!(tape.take_bytes(record.size as usize))
}
