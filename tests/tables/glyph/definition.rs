use opentype::layout::class;
use opentype::tables::glyph::definition::Table as GlyphDefinition;
use opentype::value::{Read, Write};

#[test]
fn table() {
    let table: GlyphDefinition = ok!(Read::read(&mut setup!(OpenSans, "GDEF")));
    assert!(matches!(table, GlyphDefinition::Version1_0(_)));
    match table.glyph_class() {
        Some(class::Record::Format2(table)) => {
            assert_eq!(table.range_count, 1);
            assert_eq!(table.ranges[0].start_glyph_id, 0);
            assert_eq!(table.ranges[0].end_glyph_id, 937);
        }
        _ => unreachable!(),
    }
    assert!(table.attachments().is_none());
    match table.ligatures() {
        Some(table) => assert_eq!(table.record_count, 0),
        _ => unreachable!(),
    }
}

#[test]
fn write() {
    use std::io::Cursor;

    use crate::support::Fixture;

    for (fixture, size) in [
        (Fixture::AdobeVFPrototypeTTF, 489),
        (Fixture::CrimsonText, 414),
        (Fixture::KalniaGlaze, 1522),
        (Fixture::LondrinaSolid, 16),
        (Fixture::OpenSans, 30),
    ] {
        let data = ok!(std::fs::read(fixture.path()));
        let offset = fixture.offset("GDEF") as usize;
        let original = &data[offset..offset + size];
        let table: GlyphDefinition = ok!(Read::read(&mut Cursor::new(original)));
        let written = ok!(table.to_bytes());
        let other: GlyphDefinition = ok!(Read::read(&mut Cursor::new(&written)));
        assert_eq!(ok!(other.to_bytes()), written);
        // Identical subtables are written once, as in the original tables, which order them
        // differently in some cases.
        assert_eq!(written.len(), original.len());
        let carets = |table: &GlyphDefinition| {
            table.ligatures().map(|ligatures| {
                ligatures
                    .coverage
                    .iter()
                    .map(|(glyph_id, index)| {
                        let record = &ligatures.records[index as usize];
                        (glyph_id, format!("{:?}", record.carets))
                    })
                    .collect::<Vec<_>>()
            })
        };
        assert_eq!(carets(&other), carets(&table));
    }
}

#[test]
#[rustfmt::skip]
fn variations() {
    for (fixture, count, sums, values) in [
        (
            crate::support::Fixture::AdobeVFPrototypeTTF,
            191,
            [-118.5, -651.0],
            [((0, 14), [0.0, 36.0]), ((1, 26), [30.0, 0.0]), ((3, 4), [9.0, 13.5])],
        ),
        (
            crate::support::Fixture::KalniaGlaze,
            283,
            [20263.36, 5522.5],
            [((1, 57), [2.7, 0.0]), ((2, 86), [106.7, 30.5]), ((5, 44), [408.16, 119.5])],
        ),
    ] {
        let table: GlyphDefinition = ok!(Read::read(&mut crate::support::setup(fixture, Some("GDEF"))));
        let store = ok!(table.variations());
        for (j, coordinates) in [[0.3, 0.7], [-0.6, 0.25]].iter().enumerate() {
            let mut other_count = 0;
            let mut sum = 0f64;
            for (outer, record) in store.records.iter().enumerate() {
                for inner in 0..record.item_count {
                    sum += ok!(store.evaluate(outer as u16, inner, coordinates)) as f64;
                    other_count += 1;
                }
                assert!(store.evaluate(outer as u16, record.item_count, coordinates).is_none());
            }
            assert_eq!(other_count, count);
            assert!((sum - sums[j]).abs() < 1e-2, "{} != {}", sum, sums[j]);
            for ((outer, inner), values) in values {
                let value = ok!(store.evaluate(outer, inner, coordinates));
                assert!((value - values[j]).abs() < 1e-3, "{} != {}", value, values[j]);
            }
        }
    }
}
