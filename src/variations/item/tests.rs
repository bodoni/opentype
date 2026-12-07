use std::io::Cursor;

use super::{NO_VARIATION, Store};
use crate::value::Read;

macro_rules! ok(($result:expr) => ($result.unwrap()));

#[test]
#[rustfmt::skip]
fn prune() {
    let table = ok!(Store::read(&mut Cursor::new(vec![
        0, 1, // format
        0, 0, 0, 48, // variationRegionListOffset
        0, 2, // itemVariationDataCount
        0, 0, 0, 16, 0, 0, 0, 35, // itemVariationDataOffsets
        // Three items with one 16-bit and one 8-bit delta each.
        0, 3, 0, 1, 0, 2, 0, 0, 0, 1,
        0, 1, 2,
        0, 3, 4,
        0, 5, 6,
        // One item with one 16-bit and one 8-bit delta.
        0, 1, 0, 1, 0, 2, 0, 0, 0, 1,
        0, 7, 8,
        // No regions.
        0, 0, 0, 0,
    ])));

    let mut other = table.clone();
    let mapping = other.prune(&[(0, 2), (1, 0), (0, 0)].into());
    assert_eq!(mapping[&(0, 0)], (0, 0));
    assert_eq!(mapping[&(0, 2)], (0, 1));
    assert_eq!(mapping[&(1, 0)], (1, 0));
    assert_eq!(mapping[&NO_VARIATION], NO_VARIATION);
    assert_eq!(other.records[0].item_count, 2);
    assert_eq!(other.get(0, 1).map(|(_, deltas)| deltas), Some(&[0, 5, 6][..]));

    let mut other = table.clone();
    let mapping = other.prune(&[(1, 0)].into());
    assert_eq!(mapping[&(1, 0)], (0, 0));
    assert_eq!(other.records.len(), 1);
    assert_eq!(other.get(0, 0).map(|(_, deltas)| deltas), Some(&[0, 7, 8][..]));
}

#[test]
#[rustfmt::skip]
fn read() {
    let table = ok!(Store::read(&mut Cursor::new(vec![
        0, 1, // format
        0, 0, 0, 51, // variationRegionListOffset
        0, 2, // itemVariationDataCount
        0, 0, 0, 16, 0, 0, 0, 38, // itemVariationDataOffsets
        // Long words: two items with one 32-bit and one 16-bit delta each.
        0, 2, 0x80, 1, 0, 2, 0, 0, 0, 1,
        0xff, 0xff, 0xff, 0xff, 0, 1,
        0, 0, 0, 2, 0xff, 0xfe,
        // Short words: one item with one 16-bit and one 8-bit delta.
        0, 1, 0, 1, 0, 2, 0, 0, 0, 1,
        0xff, 0xff, 3,
        // No regions.
        0, 0, 0, 0,
    ])));
    assert_eq!(table.records.len(), 2);
    assert_eq!(table.records[0].short_delta_count, 0x8001);
    assert_eq!(table.records[0].deltas.len(), 12);
    assert_eq!(table.records[1].deltas.len(), 3);
}
