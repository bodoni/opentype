use opentype::layout::class;
use opentype::tables::glyph_definition::{Header, Table as GlyphDefinition};
use opentype::value::{Read, Write};

#[test]
fn table() {
    let table: GlyphDefinition = ok!(Read::read(&mut setup!(OpenSans, "GDEF")));
    match &table.header {
        &Header::Version1(..) => {}
        _ => unreachable!(),
    }
    match &table.glyph_class {
        &Some(class::Record::Format2(ref table)) => {
            assert_eq!(table.range_count, 1);
            assert_eq!(table.ranges[0].start_glyph_id, 0);
            assert_eq!(table.ranges[0].end_glyph_id, 937);
        }
        _ => unreachable!(),
    }
    assert!(table.attachments.is_none());
    match &table.ligatures {
        Some(table) => assert_eq!(table.count, 0),
        _ => unreachable!(),
    }
}

#[test]
fn write() {
    use std::io::Cursor;

    use crate::support::Fixture;

    for (fixture, size, identical) in [
        (Fixture::AdobeVFPrototypeTTF, 489, true),
        (Fixture::CrimsonText, 414, false),
        (Fixture::KalniaGlaze, 1522, true),
        (Fixture::LondrinaSolid, 16, true),
        (Fixture::OpenSans, 30, true),
    ] {
        let data = ok!(std::fs::read(fixture.path()));
        let offset = fixture.offset("GDEF") as usize;
        let original = &data[offset..offset + size];
        let table: GlyphDefinition = ok!(Read::read(&mut Cursor::new(original)));
        let written = ok!(table.to_bytes());
        let other: GlyphDefinition = ok!(Read::read(&mut Cursor::new(&written)));
        assert_eq!(ok!(other.to_bytes()), written);
        // Identical subtables are written once, as in the original tables, which some of them
        // order differently.
        assert_eq!(written.len(), original.len());
        if identical {
            assert_eq!(written, original);
        }
        let carets = |table: &GlyphDefinition| {
            table.ligatures.as_ref().map(|ligatures| {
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
