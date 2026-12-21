use std::io::Cursor;

use truetype::Tag;

use super::Table;
use crate::value::{Read, Write};

macro_rules! ok(($result:expr) => ($result.unwrap()));

#[test]
#[rustfmt::skip]
fn get_without_variations() {
    let data = vec![
        0, 1, 0, 0, // majorVersion, minorVersion
        0, 0, // reserved
        0, 8, // valueRecordSize
        0, 1, // valueRecordCount
        0, 0, // itemVariationStoreOffset
        b'x', b'h', b'g', b't', 0, 0, 0, 0, // valueRecords
    ];
    let table: Table = ok!(Read::read(&mut Cursor::new(&data)));
    assert_eq!(table.records.len(), 1);
    assert!(table.variations.is_none());
    assert!(table.get(Tag(*b"xhgt"), &[1.0]).is_none());
    assert_eq!(ok!(table.to_bytes()), data);

    let mut data = data;
    data[7] = 10;
    assert!(Table::read(&mut Cursor::new(&data)).is_err());
    data[7] = 0;
    assert!(Table::read(&mut Cursor::new(&data)).is_err());
}

#[test]
#[rustfmt::skip]
fn read_without_records() {
    let data = vec![
        0, 1, 0, 0, // majorVersion, minorVersion
        0, 0, // reserved
        0, 0, // valueRecordSize
        0, 0, // valueRecordCount
        0, 0, // itemVariationStoreOffset
    ];
    let table = Table::read(&mut Cursor::new(&data));
    #[cfg(not(feature = "ignore-invalid-record-sizes"))]
    assert!(table.is_err());
    #[cfg(feature = "ignore-invalid-record-sizes")]
    {
        let table = ok!(table);
        assert!(table.records.is_empty());
        assert!(table.get(Tag(*b"xhgt"), &[1.0]).is_none());
        assert_eq!(ok!(table.to_bytes()), data);
    }
}
