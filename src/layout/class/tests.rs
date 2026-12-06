use super::{Format1, Format2, Record, range};

#[test]
fn format1() {
    let class = Record::Format1(Format1 {
        format: 1,
        start_glyph_id: 3,
        glyph_count: 3,
        indices: vec![2, 0, 1],
    });
    assert_eq!(class.iter().collect::<Vec<_>>(), [(3, 2), (4, 0), (5, 1)]);
    assert_eq!(class.get(2), 0);
    assert_eq!(class.get(3), 2);
    assert_eq!(class.get(5), 1);
    assert_eq!(class.get(6), 0);

    let class = Record::Format1(Format1 {
        format: 1,
        start_glyph_id: 0xffff,
        glyph_count: 2,
        indices: vec![1, 2],
    });
    assert_eq!(class.iter().collect::<Vec<_>>(), [(0xffff, 1)]);
}

#[test]
fn format2() {
    let class = Record::Format2(Format2 {
        format: 2,
        range_count: 2,
        ranges: vec![
            range::Record {
                start_glyph_id: 3,
                end_glyph_id: 4,
                index: 2,
            },
            range::Record {
                start_glyph_id: 8,
                end_glyph_id: 8,
                index: 1,
            },
        ],
    });
    assert_eq!(class.iter().collect::<Vec<_>>(), [(3, 2), (4, 2), (8, 1)]);
    assert_eq!(class.get(2), 0);
    assert_eq!(class.get(4), 2);
    assert_eq!(class.get(5), 0);
    assert_eq!(class.get(8), 1);
    assert_eq!(class.get(9), 0);
    for (glyph_id, index) in class.iter() {
        assert_eq!(class.get(glyph_id), index);
    }
}
