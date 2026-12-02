use opentype::layout::class;
use opentype::tables::glyph_definition::{Header, Table as GlyphDefinition};
use opentype::value::Read;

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
        &Some(ref table) => assert_eq!(table.count, 0),
        _ => unreachable!(),
    }
}
