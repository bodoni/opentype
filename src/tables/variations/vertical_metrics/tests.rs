use std::io::Cursor;

use super::Table;
use crate::value::{Read, Write};

macro_rules! ok(($result:expr) => ($result.unwrap()));

#[test]
#[rustfmt::skip]
fn advance_height_without_map() {
    let data = vec![
        0, 1, 0, 0, // majorVersion, minorVersion
        0, 0, 0, 24, // itemVariationStoreOffset
        0, 0, 0, 0, // advanceHeightMappingOffset
        0, 0, 0, 62, // tsbMappingOffset
        0, 0, 0, 0, // bsbMappingOffset
        0, 0, 0, 56, // vOrgMappingOffset
        // One record with two items, one per glyph, with one 8-bit delta each.
        0, 1, 0, 0, 0, 12, 0, 1, 0, 0, 0, 22,
        // One axis and one region from 0 to 1.
        0, 1, 0, 1, 0x00, 0x00, 0x40, 0x00, 0x40, 0x00,
        0, 2, 0, 0, 0, 1, 0, 0, 10, 0xec,
        // Both glyphs refer to the second item.
        0, 0, 0, 2, 1, 1,
        // All glyphs refer to the first item.
        0, 0, 0, 1, 0,
    ];
    let table: Table = ok!(Read::read(&mut Cursor::new(&data)));
    assert!(table.advance_height_map.is_none());
    // The glyphs map to the items of the first record in order.
    assert_eq!(table.advance_height(0, &[0.5]), Some(5.0));
    assert_eq!(table.advance_height(1, &[0.5]), Some(-10.0));
    assert_eq!(table.advance_height(2, &[0.5]), None);
    assert_eq!(table.bottom_side_bearing(0, &[0.5]), None);
    assert_eq!(table.top_side_bearing(1, &[1.0]), Some(10.0));
    assert_eq!(table.vertical_origin(0, &[1.0]), Some(-20.0));
    // An index past the end of a map refers to its last entry.
    assert_eq!(table.vertical_origin(7, &[1.0]), Some(-20.0));

    let other: Table = ok!(Read::read(&mut Cursor::new(ok!(table.to_bytes()))));
    assert!(other.advance_height_map.is_none());
    assert_eq!(other.advance_height(1, &[0.5]), Some(-10.0));
    assert_eq!(other.bottom_side_bearing(0, &[0.5]), None);
    assert_eq!(other.top_side_bearing(1, &[1.0]), Some(10.0));
    assert_eq!(other.vertical_origin(0, &[1.0]), Some(-20.0));
}
