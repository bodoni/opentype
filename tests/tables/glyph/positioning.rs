mod adobe_vf_prototype {
    use opentype::tables::GlyphPositioning;
    use opentype::value::Read;

    #[test]
    fn features() {
        let table: GlyphPositioning = ok!(Read::read(&mut setup!(AdobeVFPrototypeTTF, "GPOS")));
        let features = table.features();
        let tags = features
            .headers
            .iter()
            .map(|header| header.tag)
            .collect::<Vec<_>>();
        assert_eq!(tags, tags![b"kern", b"size"]);
    }

    #[test]
    fn write() {
        crate::support::round_trip::<GlyphPositioning>(
            crate::support::Fixture::AdobeVFPrototypeTTF,
            "GPOS",
        );
    }
}

mod crimson_text {
    use opentype::tables::GlyphPositioning;
    use opentype::value::Read;

    #[test]
    fn features() {
        let table: GlyphPositioning = ok!(Read::read(&mut setup!(CrimsonText, "GPOS")));
        let features = table.features();
        let tags = features
            .headers
            .iter()
            .map(|header| header.tag)
            .collect::<Vec<_>>();
        assert_eq!(tags, tags![b"kern", b"mark", b"mkmk"]);
    }

    #[test]
    fn write() {
        crate::support::round_trip::<GlyphPositioning>(
            crate::support::Fixture::CrimsonText,
            "GPOS",
        );
    }
}

mod overflow {
    use bytewise::offset::Offset16;
    use opentype::layout::directory::{Table, Version1_0};
    use opentype::layout::lookup::{Record, Records};
    use opentype::layout::{Lookups, coverage};
    use opentype::tables::GlyphPositioning;
    use opentype::tables::glyph::positioning::{Type, adjustment, value};
    use opentype::value::{Read, Write};

    #[test]
    fn attach() {
        // The subtables fit when placed right after their lookups.
        let table = build(4);
        let other = round_trip(&table);
        assert!(types(&other).iter().all(|value| *value == 1));
    }

    #[test]
    fn promote() {
        // The lookups do not fit without some of them turned into extensions, starting from the
        // last ones.
        let table = build(8);
        let other = round_trip(&table);
        let types = types(&other);
        assert_eq!(types[0], 1);
        assert_eq!(types[7], 9);
        assert!(types.iter().all(|value| *value == 1 || *value == 9));
        for (one, other) in lookups(&table).iter().zip(lookups(&other)) {
            assert_eq!(one.tables.len(), other.tables.len());
            for (one, other) in one.tables.iter().zip(other.tables.iter()) {
                assert_eq!(ok!(one.to_bytes()), ok!(other.to_bytes()));
            }
        }
    }

    // Build a table with lookups of single adjustments of 8000 glyphs each, which share their
    // coverage and differ in their values.
    fn build(lookup_count: usize) -> GlyphPositioning {
        let records = (0..lookup_count)
            .map(|lookup| {
                let table = adjustment::Single2 {
                    format: 2,
                    coverage: Offset16(coverage::Record::Format1(coverage::Format1 {
                        format: 1,
                        glyph_count: 0,
                        glyph_ids: (0..8000).collect(),
                    })),
                    value_flags: value::Flags(0b100),
                    value_count: 0,
                    values: (0..8000)
                        .map(|glyph| value::Record {
                            x_advance: (7 * lookup + glyph) as i16,
                            ..Default::default()
                        })
                        .collect(),
                };
                let table = Type::SingleAdjustment(adjustment::Single::Format2(table));
                Offset16(Record {
                    r#type: 1,
                    flags: Default::default(),
                    table_count: 1,
                    tables: vec![Offset16(table)],
                    mark_filtering_set: None,
                })
            })
            .collect();
        Table::Version1_0(Version1_0 {
            major_version: 1,
            minor_version: 0,
            scripts: Default::default(),
            features: Default::default(),
            lookups: Offset16(Records {
                record_count: 0,
                records,
            }),
        })
    }

    // Return the lookups with their extensions unwrapped.
    fn lookups(table: &GlyphPositioning) -> Vec<Record<Type>> {
        let Lookups { records, .. } = table.lookups();
        records
            .iter()
            .map(|record| {
                let mut record = (**record).clone();
                for table in record.tables.iter_mut() {
                    if let Type::ExtensionPositioning(value) = &**table {
                        *table = Offset16((**value.table).clone());
                    }
                }
                record
            })
            .collect()
    }

    fn round_trip(table: &GlyphPositioning) -> GlyphPositioning {
        let data = ok!(table.to_bytes());
        ok!(GlyphPositioning::read(&mut std::io::Cursor::new(&data)))
    }

    fn types(table: &GlyphPositioning) -> Vec<u16> {
        table
            .lookups()
            .records
            .iter()
            .map(|record| record.r#type)
            .collect()
    }
}

mod source_serif {
    use opentype::layout::Language;
    use opentype::layout::Script;
    use opentype::tables::glyph::positioning::{Table as GlyphPositioning, Type, adjustment};
    use opentype::value::Read;

    #[test]
    fn features() {
        let table: GlyphPositioning = ok!(Read::read(&mut setup!(SourceSerifPro, "GPOS")));
        let features = table.features();
        let tags = features
            .headers
            .iter()
            .map(|header| header.tag)
            .collect::<Vec<_>>();
        assert_eq!(
            tags,
            tags![
                b"kern", b"kern", b"kern", b"kern", b"kern", b"size", b"size", b"size", b"size",
                b"size",
            ],
        );
        let lookups = features
            .headers
            .iter()
            .map(|header| header.record.lookup_index_count)
            .collect::<Vec<_>>();
        assert_eq!(lookups, &[1, 1, 1, 1, 1, 0, 0, 0, 0, 0]);
    }

    #[test]
    fn lookups() {
        let table: GlyphPositioning = ok!(Read::read(&mut setup!(SourceSerifPro, "GPOS")));
        let lookups = table.lookups();
        assert_eq!(lookups.records.len(), 1);
        let record = &lookups.records[0];
        assert!(record.mark_filtering_set.is_none());
        assert_eq!(record.tables.len(), 2);
        match &*record.tables[0] {
            &Type::PairAdjustment(adjustment::Pair::Format1(ref table)) => {
                assert_eq!(table.record_count, 65);
            }
            _ => unreachable!(),
        }
        match &*record.tables[1] {
            &Type::PairAdjustment(adjustment::Pair::Format2(ref table)) => {
                assert_eq!(table.class1_count, 99);
                assert_eq!(table.class2_count, 95);
            }
            _ => unreachable!(),
        }
    }

    #[test]
    fn scripts() {
        let table: GlyphPositioning = ok!(Read::read(&mut setup!(SourceSerifPro, "GPOS")));
        let scripts = table.scripts();
        let tags = scripts
            .headers
            .iter()
            .map(|header| header.tag)
            .collect::<Vec<_>>();
        assert_eq!(tags, tags![b"DFLT", b"latn"]);
        assert!(scripts.get(Script::Default).is_some());
        assert!(scripts.get(Script::Latin).is_some());
        let tags = scripts
            .headers
            .iter()
            .map(|header| {
                header
                    .record
                    .language_headers
                    .iter()
                    .map(|header| header.tag)
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>();
        assert_eq!(tags, &[vec![], tags![b"AZE ", b"CRT ", b"TRK "]]);
        let record = &*scripts.headers[0].record;
        assert!(record.default_language.is_some());
        assert_eq!(record.language_count, 0);
        let record = &*scripts.headers[1].record;
        assert_eq!(record.language_count, 3);
        assert!(record.get(Language::Turkish).is_some());
    }

    #[test]
    fn write() {
        crate::support::round_trip::<GlyphPositioning>(
            crate::support::Fixture::SourceSerifPro,
            "GPOS",
        );
    }
}
