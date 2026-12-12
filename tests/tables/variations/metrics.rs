use std::io::Cursor;

use opentype::tables::MetricsVariations;
use opentype::value::{Read, Write};
use truetype::Tag;

use crate::support::Fixture;

#[test]
fn get() {
    let table: MetricsVariations = ok!(Read::read(&mut setup!(AdobeVFPrototypeTTF, "MVAR")));
    assert_eq!(table.records.len(), 2);
    assert_eq!(table.records[0].tag, Tag(*b"stro"));
    assert_eq!(table.records[1].tag, Tag(*b"xhgt"));
    for (coordinates, values) in [
        ([0.0, 0.0], [0.0, 0.0]),
        ([0.3, 0.7], [2.4, 3.9]),
        ([-0.6, 0.25], [-1.2, 0.6]),
        ([1.0, 0.0], [8.0, 13.0]),
        ([0.0, 1.0], [0.0, 0.0]),
    ] {
        for (tag, value) in [b"stro", b"xhgt"].into_iter().zip(values) {
            let other = ok!(table.get(Tag(*tag), &coordinates));
            assert!((other - value).abs() < 1e-4, "{} != {}", other, value);
        }
    }
    // A metric without a record does not vary.
    assert!(table.get(Tag(*b"hasc"), &[1.0, 0.0]).is_none());
}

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
    let table: MetricsVariations = ok!(Read::read(&mut Cursor::new(&data)));
    assert_eq!(table.records.len(), 1);
    assert!(table.variations.is_none());
    assert!(table.get(Tag(*b"xhgt"), &[1.0]).is_none());
    assert_eq!(ok!(table.to_bytes()), data);

    let mut data = data;
    data[7] = 10;
    assert!(MetricsVariations::read(&mut Cursor::new(&data)).is_err());
    data[7] = 0;
    assert!(MetricsVariations::read(&mut Cursor::new(&data)).is_err());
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
    let table = MetricsVariations::read(&mut Cursor::new(&data));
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

#[test]
fn write() {
    crate::support::round_trip::<MetricsVariations>(Fixture::AdobeVFPrototypeTTF, "MVAR");
}
