use super::{Format1, Format2, Record, range};

#[test]
fn format1() {
    let coverage = Record::Format1(Format1 {
        format: 1,
        glyph_count: 3,
        glyph_ids: vec![3, 5, 8],
    });
    assert_eq!(
        coverage.iter().collect::<Vec<_>>(),
        [(3, 0), (5, 1), (8, 2)],
    );
    assert_eq!(coverage.get(2), None);
    assert_eq!(coverage.get(3), Some(0));
    assert_eq!(coverage.get(4), None);
    assert_eq!(coverage.get(8), Some(2));
    assert_eq!(coverage.get(9), None);
}

#[test]
fn format2() {
    let coverage = Record::Format2(Format2 {
        format: 2,
        range_count: 3,
        ranges: vec![
            range::Record {
                start_glyph_id: 3,
                end_glyph_id: 5,
                index: 0,
            },
            range::Record {
                start_glyph_id: 8,
                end_glyph_id: 8,
                index: 3,
            },
            range::Record {
                start_glyph_id: 0xfffe,
                end_glyph_id: 0xffff,
                index: 4,
            },
        ],
    });
    assert_eq!(
        coverage.iter().collect::<Vec<_>>(),
        [(3, 0), (4, 1), (5, 2), (8, 3), (0xfffe, 4), (0xffff, 5)],
    );
    assert_eq!(coverage.get(2), None);
    assert_eq!(coverage.get(3), Some(0));
    assert_eq!(coverage.get(5), Some(2));
    assert_eq!(coverage.get(6), None);
    assert_eq!(coverage.get(8), Some(3));
    assert_eq!(coverage.get(9), None);
    assert_eq!(coverage.get(0xffff), Some(5));
    for (glyph_id, index) in coverage.iter() {
        assert_eq!(coverage.get(glyph_id), Some(index));
    }
}
