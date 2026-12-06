use bytewise::offset::Offset16;

use super::{ChainedFormat2, ChainedRecord, action, rule};
use crate::layout::mapping::{Mapping, Remap};
use crate::layout::{class, coverage};

#[test]
fn remap_chained_format2() {
    // Glyph 11 is dropped, and so are its class, the rule set covering it, and the rule referring
    // to its class.
    for mapping in [
        Mapping::identity([10, 20, 30]),
        Mapping::consecutive([10, 20, 30]),
    ] {
        let mut table = ChainedRecord::Format2(ChainedFormat2 {
            format: 2,
            coverage: Offset16(coverage::Record::from_glyph_ids(&[10, 11])),
            backward_class: None,
            class: Offset16(class::Record::from_classes([
                (10, 1),
                (11, 2),
                (20, 3),
                (21, 3),
            ])),
            forward_class: Some(Offset16(class::Record::from_classes([(30, 1)]))),
            rule_count: 3,
            rules: vec![
                None,
                Some(Offset16(rule::ChainedClassRecords {
                    record_count: 2,
                    records: vec![
                        Offset16(record(&[3], &[1], 7)),
                        Offset16(record(&[2], &[], 8)),
                    ],
                })),
                Some(Offset16(rule::ChainedClassRecords {
                    record_count: 1,
                    records: vec![Offset16(record(&[3], &[], 9))],
                })),
            ],
        });
        assert!(table.remap(&mapping));
        let ChainedRecord::Format2(table) = table else {
            unreachable!();
        };
        let glyph_id = |value| mapping.get(value).unwrap();
        assert_eq!(
            table.coverage.iter().collect::<Vec<_>>(),
            [(glyph_id(10), 0)],
        );
        assert_eq!(table.class.get(glyph_id(10)), 1);
        assert_eq!(table.class.get(glyph_id(20)), 2);
        assert_eq!(table.class.get(glyph_id(30)), 0);
        assert_eq!(table.forward_class.as_ref().unwrap().get(glyph_id(30)), 1);
        assert_eq!(table.rule_count, 2);
        assert!(table.rules[0].is_none());
        let rules = table.rules[1].as_ref().unwrap();
        assert_eq!(rules.record_count, 1);
        assert_eq!(rules.records[0].indices, [2]);
        assert_eq!(rules.records[0].forward_indices, [1]);
        assert_eq!(rules.records[0].actions[0].lookup_index, 7);
    }
}

fn record(indices: &[u16], forward_indices: &[u16], lookup_index: u16) -> rule::ChainedClassRecord {
    rule::ChainedClassRecord {
        glyph_count: indices.len() as u16 + 1,
        indices: indices.to_vec(),
        forward_glyph_count: forward_indices.len() as u16,
        forward_indices: forward_indices.to_vec(),
        action_count: 1,
        actions: vec![action::Record {
            position_index: 0,
            lookup_index,
        }],
        ..Default::default()
    }
}
