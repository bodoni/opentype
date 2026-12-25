use std::io::Cursor;

use bytewise::offset::{Offset16, Offset32};

use super::{Table, Type, alternate, ligature, sequence, substitution};
use crate::graph::Read;
use crate::layout::context::action;
use crate::layout::directory::Version1_0;
use crate::layout::lookup::{Record, Records};
use crate::layout::{context, coverage, feature, language, script};

macro_rules! ok(($result:expr) => ($result.unwrap()));

#[test]
fn closure() {
    // The lookups are given in the order opposite to the one they are triggered in.
    let tables = vec![
        Type::ReverseChainedContextualSubstitution(substitution::ReverseChainedContextual {
            coverage: cover(&[5]),
            glyph_ids: vec![50],
            ..Default::default()
        }),
        Type::ExtensionSubstitution(substitution::Extension {
            format: 1,
            r#type: 1,
            table: Offset32(Box::new(Type::SingleSubstitution(
                substitution::Single::Format1(substitution::Single1 {
                    coverage: cover(&[40]),
                    delta_glyph_id: -35,
                    ..Default::default()
                }),
            ))),
        }),
        Type::LigatureSubstitution(substitution::Ligature {
            coverage: cover(&[21]),
            records: vec![Offset16(ligature::Records {
                records: vec![
                    Offset16(ligature::Record {
                        glyph_id: 40,
                        glyph_ids: vec![22],
                        ..Default::default()
                    }),
                    Offset16(ligature::Record {
                        glyph_id: 41,
                        glyph_ids: vec![22, 99],
                        ..Default::default()
                    }),
                ],
                ..Default::default()
            })],
            ..Default::default()
        }),
        // The ligature is completed by a glyph that comes after its first one has been through.
        Type::LigatureSubstitution(substitution::Ligature {
            coverage: cover(&[3]),
            records: vec![Offset16(ligature::Records {
                records: vec![Offset16(ligature::Record {
                    glyph_id: 60,
                    glyph_ids: vec![31],
                    ..Default::default()
                })],
                ..Default::default()
            })],
            ..Default::default()
        }),
        Type::AlternateSubstitution(substitution::Alternate {
            coverage: cover(&[3]),
            records: vec![Offset16(alternate::Record {
                glyph_ids: vec![30, 31],
                ..Default::default()
            })],
            ..Default::default()
        }),
        Type::MultipleSubstitution(substitution::Multiple {
            coverage: cover(&[20]),
            records: vec![Offset16(sequence::Record {
                glyph_ids: vec![21, 22],
                ..Default::default()
            })],
            ..Default::default()
        }),
        Type::SingleSubstitution(substitution::Single::Format2(substitution::Single2 {
            coverage: cover(&[11, 13]),
            glyph_ids: vec![20, 23],
            ..Default::default()
        })),
        Type::SingleSubstitution(substitution::Single::Format1(substitution::Single1 {
            coverage: cover(&[1, 2]),
            delta_glyph_id: 10,
            ..Default::default()
        })),
    ];
    let table = Table::Version1_0(Version1_0 {
        major_version: 1,
        minor_version: 0,
        scripts: Default::default(),
        features: Default::default(),
        lookups: Offset16(Records {
            record_count: tables.len() as u16,
            records: tables
                .into_iter()
                .map(|table| {
                    Offset16(Record {
                        r#type: 0,
                        flags: Default::default(),
                        table_count: 1,
                        tables: vec![Offset16(table)],
                        mark_filtering_set: None,
                    })
                })
                .collect(),
        }),
    });

    assert!(table.closure(&[].into()).is_empty());
    assert_eq!(
        table.closure(&[1].into()),
        [1, 5, 11, 20, 21, 22, 40, 50].into(),
    );
    assert_eq!(table.closure(&[3, 4].into()), [3, 4, 30, 31, 60].into());
    // The glyphs are more than a coverage has.
    assert_eq!(
        table.closure(&(1..=4).collect()),
        [1, 2, 3, 4, 5, 11, 12, 20, 21, 22, 30, 31, 40, 50, 60].into(),
    );
    assert_eq!(table.closure(&[13, 99].into()), [13, 23, 99].into());

    fn cover(glyph_ids: &[u16]) -> Offset16<coverage::Record> {
        Offset16(coverage::Record::Format1(coverage::Format1 {
            format: 1,
            glyph_count: glyph_ids.len() as u16,
            glyph_ids: glyph_ids.to_vec(),
        }))
    }
}

#[test]
fn extension_substitution() {
    #[rustfmt::skip]
    let data: &[u8] = &[
        0xff, 0xff, // padding
        0, 1, 0, 1, 0, 0, 0, 10, // ExtensionSubstFormat1
        0xff, 0xff, // padding
        0, 1, 0, 6, 0, 5, // SingleSubstFormat1
        0, 1, 0, 2, 0, 10, 0, 11, // CoverageFormat1
    ];
    let mut tape = Cursor::new(data);
    tape.set_position(2);
    let table = match ok!(Type::read(&mut tape, 2, 7)) {
        Type::ExtensionSubstitution(table) => table,
        _ => unreachable!(),
    };
    assert_eq!(table.format, 1);
    assert_eq!(table.r#type, 1);
    match &**table.table {
        Type::SingleSubstitution(substitution::Single::Format1(table)) => {
            assert_eq!(table.delta_glyph_id, 5);
            match &*table.coverage {
                coverage::Record::Format1(coverage) => assert_eq!(coverage.glyph_ids, [10, 11]),
                _ => unreachable!(),
            }
        }
        _ => unreachable!(),
    }

    #[rustfmt::skip]
    let data: &[u8] = &[
        0, 1, 0, 7, 0, 0, 0, 8, // ExtensionSubstFormat1
        0, 1, 0, 1, 0, 0, 0, 8, // ExtensionSubstFormat1
        0, 1, 0, 6, 0, 5, // SingleSubstFormat1
        0, 1, 0, 2, 0, 10, 0, 11, // CoverageFormat1
    ];
    assert!(Type::read(&mut Cursor::new(data), 0, 7).is_err());
}

#[test]
fn lookup_indices() {
    let single = || Type::SingleSubstitution(substitution::Single::Format1(Default::default()));
    let tables = vec![
        single(),
        single(),
        Type::ChainedContextualSubstitution(context::ChainedRecord::Format3(
            context::ChainedFormat3 {
                actions: vec![action::Record {
                    position_index: 0,
                    lookup_index: 3,
                }],
                ..Default::default()
            },
        )),
        single(),
        single(),
        single(),
    ];
    let features = [
        (b"calt", vec![2]),
        (b"liga", vec![0]),
        (b"smcp", vec![1, 3]),
        (b"zzzz", vec![5]),
    ];
    let table = Table::Version1_0(Version1_0 {
        major_version: 1,
        minor_version: 0,
        scripts: Offset16(script::Records {
            header_count: 1,
            headers: vec![script::Header {
                tag: truetype::Tag(*b"DFLT"),
                record: Offset16(script::Record {
                    default_language: Some(Offset16(language::Record {
                        required_feature_index: 3,
                        feature_index_count: 3,
                        feature_indices: vec![0, 1, 2],
                        ..Default::default()
                    })),
                    ..Default::default()
                }),
            }],
        }),
        features: Offset16(feature::Records {
            header_count: features.len() as u16,
            headers: features
                .iter()
                .map(|(tag, indices)| feature::Header {
                    tag: truetype::Tag(**tag),
                    record: Offset16(feature::Record {
                        lookup_index_count: indices.len() as u16,
                        lookup_indices: indices.clone(),
                        ..Default::default()
                    }),
                })
                .collect(),
        }),
        lookups: Offset16(Records {
            record_count: tables.len() as u16,
            records: tables
                .into_iter()
                .map(|table| {
                    Offset16(Record {
                        r#type: 0,
                        flags: Default::default(),
                        table_count: 1,
                        tables: vec![Offset16(table)],
                        mark_filtering_set: None,
                    })
                })
                .collect(),
        }),
    });
    let lookup_indices = |tags: &[&[u8; 4]]| {
        let tags = tags.iter().map(|tag| truetype::Tag(**tag)).collect();
        table.lookup_indices(&tags).into_iter().collect::<Vec<_>>()
    };

    // Lookup 4 is referred to by no feature, and lookup 5 by the required feature.
    assert_eq!(lookup_indices(&[]), [4, 5]);
    assert_eq!(lookup_indices(&[b"liga"]), [0, 4, 5]);
    // Lookup 3 is referred to by lookup 2.
    assert_eq!(lookup_indices(&[b"calt"]), [2, 3, 4, 5]);
    assert_eq!(lookup_indices(&[b"smcp"]), [1, 3, 4, 5]);
    assert_eq!(
        lookup_indices(&[b"calt", b"liga", b"smcp"]),
        [0, 1, 2, 3, 4, 5],
    );
}
