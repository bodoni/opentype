use super::{Format1, Format2, Record, range};
use crate::layout::mapping::{Mapping, Remap};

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

#[test]
fn from_classes() {
    let class = Record::from_classes([(3, 1), (4, 1), (5, 2)]);
    assert_eq!(class.iter().collect::<Vec<_>>(), [(3, 1), (4, 1), (5, 2)]);
    let class = Record::from_classes([(3, 1), (100, 2)]);
    assert!(matches!(class, Record::Format2(_)));
    assert_eq!(class.get(100), 2);
}

#[test]
fn remap() {
    // The ranges extend over the glyphs not kept.
    let mut class = Record::from_classes([(1, 1), (3, 1), (5, 2), (7, 1)]);
    assert!(class.remap(&Mapping::identity([1, 3, 5, 7])));
    assert_eq!(class.get(1), 1);
    assert_eq!(class.get(3), 1);
    assert_eq!(class.get(5), 2);
    assert_eq!(class.get(7), 1);
    let mut class = Record::from_classes([(1, 1), (3, 1), (5, 2), (7, 1)]);
    let mapping = Mapping::new([(1, 0), (5, 1), (6, 2), (7, 3)]).unwrap();
    assert!(class.remap(&mapping));
    assert_eq!(
        class
            .iter()
            .filter(|(_, index)| *index != 0)
            .collect::<Vec<_>>(),
        [(0, 1), (1, 2), (3, 1)],
    );
    assert_eq!(class.get(2), 0);
}
