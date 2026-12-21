use std::io::Cursor;

use super::Table;
use crate::value::{Read, Write};

macro_rules! ok(($result:expr) => ($result.unwrap()));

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
    let table: Table = ok!(Read::read(&mut Cursor::new(&data)));
    assert!(matches!(table, Table::Version2(_)));
    assert_eq!(table.segments().len(), 1);
    assert_eq!(ok!(table.map()).get(0), Some((0, 0)));
    assert_eq!(ok!(table.variations()).regions.axis_count, 1);

    let other: Table = ok!(Read::read(&mut Cursor::new(ok!(table.to_bytes()))));
    assert_eq!(ok!(other.map()).get(0), Some((0, 0)));
    assert_eq!(ok!(other.variations()).regions.axis_count, 1);

    let mut data = data;
    data[1] = 3;
    assert!(Table::read(&mut Cursor::new(&data)).is_err());
}
