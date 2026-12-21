use std::io::Cursor;

use super::Table;
use crate::value::{Read, Write};

macro_rules! ok(($result:expr) => ($result.unwrap()));

#[test]
#[rustfmt::skip]
fn advance_width_without_map() {
    let data = vec![
        0, 1, 0, 0, // majorVersion, minorVersion
        0, 0, 0, 20, // itemVariationStoreOffset
        0, 0, 0, 0, // advanceWidthMappingOffset
        0, 0, 0, 0, // lsbMappingOffset
        0, 0, 0, 56, // rsbMappingOffset
        // One record with two items, one per glyph, with one 8-bit delta each.
        0, 1, 0, 0, 0, 12, 0, 1, 0, 0, 0, 22,
        // One axis and one region from 0 to 1.
        0, 1, 0, 1, 0x00, 0x00, 0x40, 0x00, 0x40, 0x00,
        0, 2, 0, 0, 0, 1, 0, 0, 10, 0xec,
        // Padding.
        0, 0, 0, 0,
        // Both glyphs refer to the second item.
        0, 0, 0, 2, 1, 1,
    ];
    let table: Table = ok!(Read::read(&mut Cursor::new(&data)));
    assert!(table.advance_width_map.is_none());
    // The glyphs map to the items of the first record in order.
    assert_eq!(table.advance_width(0, &[0.5]), Some(5.0));
    assert_eq!(table.advance_width(1, &[0.5]), Some(-10.0));
    assert_eq!(table.advance_width(2, &[0.5]), None);
    assert_eq!(table.left_side_bearing(0, &[0.5]), None);
    assert_eq!(table.right_side_bearing(0, &[1.0]), Some(-20.0));
    // An index past the end of a map refers to its last entry.
    assert_eq!(table.right_side_bearing(7, &[1.0]), Some(-20.0));

    let other: Table =
        ok!(Read::read(&mut Cursor::new(ok!(table.to_bytes()))));
    assert_eq!(other.advance_width(1, &[0.5]), Some(-10.0));
    assert_eq!(other.right_side_bearing(0, &[1.0]), Some(-20.0));
}
