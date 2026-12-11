use opentype::tables::FontVariations;
use opentype::value::Read;
use truetype::Tag;

#[test]
fn read_without_postscript_names() {
    use std::io::Cursor;

    use truetype::tables::names::NameID;

    // One axis and two instances of size 8, which leaves no room for the PostScript names,
    // followed by bytes that are not to be read as such.
    #[rustfmt::skip]
    let data = [
        0x00, 0x01, 0x00, 0x00, 0x00, 0x10, 0x00, 0x02, // version, offset, reserved
        0x00, 0x01, 0x00, 0x14, 0x00, 0x02, 0x00, 0x08, // axis and instance counts and sizes
        0x77, 0x67, 0x68, 0x74, 0x00, 0x64, 0x00, 0x00, // axis tag, minimum
        0x01, 0x90, 0x00, 0x00, 0x03, 0x84, 0x00, 0x00, // default, maximum
        0x00, 0x00, 0x01, 0x00,                         // flags, name
        0x01, 0x01, 0x00, 0x00, 0x01, 0x90, 0x00, 0x00, // instance
        0x01, 0x02, 0x00, 0x00, 0x02, 0xbc, 0x00, 0x00, // instance
        0x12, 0x34,
    ];
    let table: FontVariations = ok!(Read::read(&mut Cursor::new(&data[..])));
    assert_eq!(table.instance_records.len(), 2);
    for (record, name_id) in table.instance_records.iter().zip([0x0101, 0x0102]) {
        assert_eq!(record.subfamily_name_id, NameID::from(name_id));
        assert_eq!(record.postscript_name_id, NameID::from(0xffff));
    }
    assert_eq!(f32::from(table.instance_records[1].coordinates[0]), 700.0);
}

#[test]
fn table() {
    let table: FontVariations = ok!(Read::read(&mut setup!(AdobeVFPrototypeTTF, "fvar")));
    assert_eq!(table.header.major_version, 1);
    assert_eq!(table.header.minor_version, 0);
    assert_eq!(table.header.axis_count, 2);
    assert_eq!(table.axis_records[0].tag, Tag(*b"wght"));
    assert_eq!(f32::from(table.axis_records[0].min_value), 200.0);
    assert_eq!(f32::from(table.axis_records[0].max_value), 900.0);
}
