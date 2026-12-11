use std::io::Cursor;

use super::{Type, adjustment};
use crate::graph::Read;
use crate::layout::coverage;

macro_rules! ok(($result:expr) => ($result.unwrap()));

#[test]
fn extension_positioning() {
    #[rustfmt::skip]
    let data: &[u8] = &[
        0xff, 0xff, // padding
        0, 1, 0, 1, 0, 0, 0, 10, // ExtensionPosFormat1
        0xff, 0xff, // padding
        0, 1, 0, 8, 0, 4, 0, 5, // SinglePosFormat1
        0, 1, 0, 2, 0, 10, 0, 11, // CoverageFormat1
    ];
    let mut tape = Cursor::new(data);
    tape.set_position(2);
    let table = match ok!(Type::read(&mut tape, 2, 9)) {
        Type::ExtensionPositioning(table) => table,
        _ => unreachable!(),
    };
    assert_eq!(table.format, 1);
    assert_eq!(table.r#type, 1);
    match &**table.table {
        Type::SingleAdjustment(adjustment::Single::Format1(table)) => {
            assert_eq!(table.value.x_advance, 5);
            match &*table.coverage {
                coverage::Record::Format1(coverage) => assert_eq!(coverage.glyph_ids, [10, 11]),
                _ => unreachable!(),
            }
        }
        _ => unreachable!(),
    }

    #[rustfmt::skip]
    let data: &[u8] = &[
        0, 1, 0, 9, 0, 0, 0, 8, // ExtensionPosFormat1
        0, 1, 0, 1, 0, 0, 0, 8, // ExtensionPosFormat1
        0, 1, 0, 8, 0, 4, 0, 5, // SinglePosFormat1
        0, 1, 0, 2, 0, 10, 0, 11, // CoverageFormat1
    ];
    assert!(Type::read(&mut Cursor::new(data), 0, 9).is_err());
}
