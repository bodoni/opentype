use std::io::Cursor;

use truetype::tables::names::NameID;

use super::Table;
use crate::value::Read;

macro_rules! ok(($result:expr) => ($result.unwrap()));

#[test]
fn read_without_postscript_names() {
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
    let table: Table = ok!(Read::read(&mut Cursor::new(&data[..])));
    assert_eq!(table.instance_records.len(), 2);
    for (record, name_id) in table.instance_records.iter().zip([0x0101, 0x0102]) {
        assert_eq!(record.subfamily_name_id, NameID::from(name_id));
        assert_eq!(record.postscript_name_id, NameID::from(0xffff));
    }
    assert_eq!(f32::from(table.instance_records[1].coordinates[0]), 700.0);
}
