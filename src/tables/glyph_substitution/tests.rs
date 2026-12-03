use std::io::Cursor;

use super::{Table, Type, alternate, ligature, sequence, substitution};
use crate::layout::context::action;
use crate::layout::lookup::{Record, Records};
use crate::layout::{context, coverage, feature, language, script};
use crate::walue::Read;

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
            offset: 0,
            table: Box::new(Type::SingleSubstitution(substitution::Single::Format1(
                substitution::Single1 {
                    coverage: cover(&[40]),
                    delta_glyph_id: -35,
                    ..Default::default()
                },
            ))),
        }),
        Type::LigatureSubstitution(substitution::Ligature {
            coverage: cover(&[21]),
            records: vec![ligature::Records {
                records: vec![
                    ligature::Record {
                        glyph_id: 40,
                        glyph_ids: vec![22],
                        ..Default::default()
                    },
                    ligature::Record {
                        glyph_id: 41,
                        glyph_ids: vec![22, 99],
                        ..Default::default()
                    },
                ],
                ..Default::default()
            }],
            ..Default::default()
        }),
        Type::AlternateSubstitution(substitution::Alternate {
            coverage: cover(&[3]),
            records: vec![alternate::Record {
                glyph_ids: vec![30, 31],
                ..Default::default()
            }],
            ..Default::default()
        }),
        Type::MultipleSubstitution(substitution::Multiple {
            coverage: cover(&[20]),
            records: vec![sequence::Record {
                glyph_ids: vec![21, 22],
                ..Default::default()
            }],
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
    let table = Table {
        major_version: 1,
        minor_version: 0,
        script_offset: 0,
        feature_offset: 0,
        lookup_offset: 0,
        variation_offset: 0,
        scripts: Default::default(),
        features: Default::default(),
        lookups: Records {
            count: tables.len() as u16,
            offsets: vec![],
            records: tables
                .into_iter()
                .map(|table| Record {
                    r#type: 0,
                    flags: Default::default(),
                    table_count: 1,
                    table_offsets: vec![],
                    mark_filtering_set: None,
                    tables: vec![table],
                })
                .collect(),
        },
        variations: None,
    };

    assert!(table.closure(&[].into()).is_empty());
    assert_eq!(
        table.closure(&[1].into()),
        [1, 5, 11, 20, 21, 22, 40, 50].into(),
    );
    assert_eq!(table.closure(&[3, 4].into()), [3, 4, 30, 31].into());
    assert_eq!(table.closure(&[13, 99].into()), [13, 23, 99].into());

    fn cover(glyph_ids: &[u16]) -> coverage::Record {
        coverage::Record::Format1(coverage::Format1 {
            format: 1,
            glyph_count: glyph_ids.len() as u16,
            glyph_ids: glyph_ids.to_vec(),
        })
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
    let table = match ok!(Type::read(&mut tape, 7)) {
        Type::ExtensionSubstitution(table) => table,
        _ => unreachable!(),
    };
    assert_eq!(table.format, 1);
    assert_eq!(table.r#type, 1);
    assert_eq!(table.offset, 10);
    match &*table.table {
        Type::SingleSubstitution(substitution::Single::Format1(table)) => {
            assert_eq!(table.delta_glyph_id, 5);
            match &table.coverage {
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
    assert!(Type::read(&mut Cursor::new(data), 7).is_err());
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
    let table = Table {
        major_version: 1,
        minor_version: 0,
        script_offset: 0,
        feature_offset: 0,
        lookup_offset: 0,
        variation_offset: 0,
        scripts: script::Records {
            count: 1,
            headers: vec![script::Header {
                tag: truetype::Tag(*b"DFLT"),
                offset: 0,
            }],
            records: vec![script::Record {
                default_language: Some(language::Record {
                    required_feature_index: 3,
                    feature_index_count: 3,
                    feature_indices: vec![0, 1, 2],
                    ..Default::default()
                }),
                ..Default::default()
            }],
        },
        features: feature::Records {
            count: features.len() as u16,
            headers: features
                .iter()
                .map(|(tag, _)| feature::Header {
                    tag: truetype::Tag(**tag),
                    offset: 0,
                })
                .collect(),
            records: features
                .iter()
                .map(|(_, indices)| feature::Record {
                    lookup_index_count: indices.len() as u16,
                    lookup_indices: indices.clone(),
                    ..Default::default()
                })
                .collect(),
        },
        lookups: Records {
            count: tables.len() as u16,
            offsets: vec![],
            records: tables
                .into_iter()
                .map(|table| Record {
                    r#type: 0,
                    flags: Default::default(),
                    table_count: 1,
                    table_offsets: vec![],
                    mark_filtering_set: None,
                    tables: vec![table],
                })
                .collect(),
        },
        variations: None,
    };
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
