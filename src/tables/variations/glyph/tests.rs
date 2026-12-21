use truetype::q16;

use super::Table;

macro_rules! ok(($result:expr) => ($result.unwrap()));

#[test]
#[rustfmt::skip]
fn get_synthetic() {
    let mut table = Table::default();
    table.header.axis_count = 1;
    table.data.push(vec![
        0x80, 0x02, // tupleVariationCount with shared point numbers
        0, 20, // dataOffset
        // An embedded peak with an intermediate region from 0.25 via 0.5 to 1.
        0, 4, 0xc0, 0x00, 0x20, 0x00, 0x10, 0x00, 0x40, 0x00,
        // An embedded peak at -1 with private point numbers.
        0, 14, 0xa0, 0x00, 0xc0, 0x00,
        // Shared point numbers: 1 and 4 as bytes.
        2, 0x01, 1, 3,
        // Deltas: 5 and -5 as bytes, and two zeros.
        0x01, 5, 0xfb, 0x81,
        // Private point numbers: 2 as a word, and 3 and 5 as bytes.
        3, 0x80, 0, 2, 0x01, 1, 2,
        // Deltas: 256 as a word, 1 and -1 as bytes, and three zeros.
        0x40, 1, 0, 0x01, 1, 0xff, 0x82,
    ]);
    let records = ok!(table.get(0, 6));
    assert_eq!(records.len(), 2);

    assert_eq!(records[0].peak.coordinates, [q16(0x2000)]);
    let (start, end) = ok!(records[0].intermediate.as_ref());
    assert_eq!(start.coordinates, [q16(0x1000)]);
    assert_eq!(end.coordinates, [q16(0x4000)]);
    assert_eq!(ok!(records[0].point_indices.as_ref()), &[1, 4]);
    assert_eq!(records[0].x_deltas, [5, -5]);
    assert_eq!(records[0].y_deltas, [0, 0]);
    for (coordinate, scalar) in [
        (0.1, 0.0), (0.25, 0.0), (0.375, 0.5), (0.5, 1.0), (0.75, 0.5), (1.0, 0.0), (-0.5, 0.0),
    ] {
        assert_eq!(records[0].scalar(&[coordinate]), scalar);
    }

    assert_eq!(records[1].peak.coordinates, [q16(-0x4000)]);
    assert!(records[1].intermediate.is_none());
    assert_eq!(ok!(records[1].point_indices.as_ref()), &[2, 3, 5]);
    assert_eq!(records[1].x_deltas, [256, 1, -1]);
    assert_eq!(records[1].y_deltas, [0, 0, 0]);
    for (coordinate, scalar) in [(-1.0, 1.0), (-0.5, 0.5), (0.0, 0.0), (0.5, 0.0)] {
        assert_eq!(records[1].scalar(&[coordinate]), scalar);
    }
    // A missing coordinate is taken to be zero.
    assert_eq!(records[1].scalar(&[]), 0.0);

    // Truncated data are rejected, and so is a shared tuple that does not exist.
    let data = table.data[0].clone();
    table.data[0].pop();
    assert!(table.get(0, 6).is_err());
    table.data[0] = data;
    table.data[0][6] = 0x40;
    assert!(table.get(0, 6).is_err());

    // No data give no tuple variations.
    table.data[0].clear();
    assert!(ok!(table.get(0, 6)).is_empty());
}
