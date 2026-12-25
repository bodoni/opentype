mod adobe_vf_prototype {
    use std::collections::BTreeSet;

    use opentype::tables::GlyphSubstitution;
    use opentype::value::Read;

    #[test]
    fn closure_given() {
        let table: GlyphSubstitution = ok!(Read::read(&mut setup!(AdobeVFPrototypeTTF, "GSUB")));
        let tags = BTreeSet::new();
        // The lookup used only via feature variations is applied.
        assert_eq!(table.closure_given(&[5].into(), &tags), [5, 312].into());
        assert_eq!(table.closure_given(&[9].into(), &tags), [9].into());
        let tags = table
            .features()
            .headers
            .iter()
            .map(|header| header.tag)
            .collect::<BTreeSet<_>>();
        let glyph_ids = (0..100).collect::<BTreeSet<_>>();
        assert_eq!(
            table.closure_given(&glyph_ids, &tags),
            table.closure(&glyph_ids),
        );
    }

    #[test]
    fn closure_with() {
        let table: GlyphSubstitution = ok!(Read::read(&mut setup!(AdobeVFPrototypeTTF, "GSUB")));
        let glyph_ids = (0..100).collect::<BTreeSet<_>>();
        // No lookup is applied.
        assert_eq!(
            table.closure_with(&[5].into(), &BTreeSet::new()),
            [5].into()
        );
        assert_eq!(table.closure_with(&glyph_ids, &BTreeSet::new()), glyph_ids);
        // The lookups of feature tags give the same as the feature tags.
        let tags = table
            .features()
            .headers
            .iter()
            .map(|header| header.tag)
            .collect::<BTreeSet<_>>();
        for tags in [BTreeSet::new(), tags] {
            let lookup_indices = table.lookup_indices(&tags);
            for glyph_ids in [[5].into(), [9].into(), glyph_ids.clone()] {
                assert_eq!(
                    table.closure_with(&glyph_ids, &lookup_indices),
                    table.closure_given(&glyph_ids, &tags),
                );
            }
        }
        // All the lookups give the same as no restriction, and the indices beyond are ignored.
        let lookup_indices = (0..=u16::MAX).collect::<BTreeSet<_>>();
        assert_eq!(
            table.closure_with(&glyph_ids, &lookup_indices),
            table.closure(&glyph_ids),
        );
    }

    #[test]
    fn write() {
        crate::support::round_trip::<opentype::tables::GlyphSubstitution>(
            crate::support::Fixture::AdobeVFPrototypeTTF,
            "GSUB",
        );
    }
}

mod crimson_text {
    #[test]
    fn write() {
        crate::support::round_trip::<opentype::tables::GlyphSubstitution>(
            crate::support::Fixture::CrimsonText,
            "GSUB",
        );
    }
}

mod gingham {
    use std::collections::BTreeSet;

    use opentype::tables::GlyphSubstitution;
    use opentype::truetype::Tag;
    use opentype::value::Read;

    #[test]
    fn closure_given() {
        let table: GlyphSubstitution = ok!(Read::read(&mut setup!(Gingham, "GSUB")));
        let tags = BTreeSet::new();
        assert_eq!(table.closure_given(&[28].into(), &tags), [28].into());
        let tags = BTreeSet::from([Tag(*b"ss01")]);
        assert_eq!(table.closure_given(&[28].into(), &tags), [28, 54].into());
        assert_eq!(table.closure(&[28].into()), [28, 54].into());
    }

    #[test]
    fn write() {
        crate::support::round_trip::<opentype::tables::GlyphSubstitution>(
            crate::support::Fixture::Gingham,
            "GSUB",
        );
    }
}

mod londrina_solid {
    use opentype::tables::GlyphSubstitution;
    use opentype::value::Read;

    #[test]
    #[cfg_attr(not(feature = "ignore-incomplete-directories"), should_panic)]
    fn scripts() {
        let table: GlyphSubstitution = ok!(Read::read(&mut setup!(LondrinaSolid, "GSUB")));
        let scripts = table.scripts();
        assert!(scripts.headers.is_empty());
    }
}

mod noto_color_emoji {
    #[test]
    fn write() {
        crate::support::round_trip::<opentype::tables::GlyphSubstitution>(
            crate::support::Fixture::NotoColorEmoji,
            "GSUB",
        );
    }
}

mod overflow {
    use bytewise::offset::Offset16;
    use opentype::layout::directory::{Table, Version1_0};
    use opentype::layout::lookup::{Record, Records};
    use opentype::layout::{Lookups, coverage};
    use opentype::tables::GlyphSubstitution;
    use opentype::tables::glyph::substitution::{Type, substitution};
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
        assert_eq!(types[7], 7);
        assert!(types.iter().all(|value| *value == 1 || *value == 7));
        for (one, other) in lookups(&table).iter().zip(lookups(&other)) {
            assert_eq!(one.tables.len(), other.tables.len());
            for (one, other) in one.tables.iter().zip(other.tables.iter()) {
                assert_eq!(ok!(one.to_bytes()), ok!(other.to_bytes()));
            }
        }
    }

    // Build a table with lookups of single substitutions of 8000 glyphs each, which share their
    // coverage and differ in their substitutes.
    fn build(lookup_count: usize) -> GlyphSubstitution {
        let records = (0..lookup_count)
            .map(|lookup| {
                let table = substitution::Single2 {
                    format: 2,
                    coverage: Offset16(coverage::Record::Format1(coverage::Format1 {
                        format: 1,
                        glyph_count: 0,
                        glyph_ids: (0..8000).collect(),
                    })),
                    glyph_count: 0,
                    glyph_ids: (0..8000).map(|glyph| 7 * lookup as u16 + glyph).collect(),
                };
                let table = Type::SingleSubstitution(substitution::Single::Format2(table));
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
    fn lookups(table: &GlyphSubstitution) -> Vec<Record<Type>> {
        let Lookups { records, .. } = table.lookups();
        records
            .iter()
            .map(|record| {
                let mut record = (**record).clone();
                for table in record.tables.iter_mut() {
                    if let Type::ExtensionSubstitution(value) = &**table {
                        *table = Offset16((**value.table).clone());
                    }
                }
                record
            })
            .collect()
    }

    fn round_trip(table: &GlyphSubstitution) -> GlyphSubstitution {
        let data = ok!(table.to_bytes());
        ok!(GlyphSubstitution::read(&mut std::io::Cursor::new(&data)))
    }

    fn types(table: &GlyphSubstitution) -> Vec<u16> {
        table
            .lookups()
            .records
            .iter()
            .map(|record| record.r#type)
            .collect()
    }
}

mod source_serif {
    use opentype::layout::{Language, Script};
    use opentype::tables::glyph::substitution::{Table as GlyphSubstitution, Type, substitution};
    use opentype::value::Read;

    #[test]
    fn closure() {
        use std::collections::BTreeSet;

        let table: GlyphSubstitution = ok!(Read::read(&mut setup!(SourceSerifPro, "GSUB")));

        let glyph_ids = (0..547).collect::<BTreeSet<_>>();
        assert_eq!(table.closure(&glyph_ids), glyph_ids);

        let glyph_ids = (0..100).collect::<BTreeSet<_>>();
        let mut other = glyph_ids.clone();
        other.extend([163, 211, 212, 213, 432]);
        other.extend(389..=414);
        assert_eq!(table.closure(&glyph_ids), other);

        let glyph_ids = (0..547).step_by(7).collect::<BTreeSet<_>>();
        let other = table.closure(&glyph_ids);
        assert_eq!(other.len(), 118);
        assert!(other.is_superset(&glyph_ids));
        assert_eq!(table.closure(&other), other);
    }

    #[test]
    fn features() {
        let table: GlyphSubstitution = ok!(Read::read(&mut setup!(SourceSerifPro, "GSUB")));
        let features = table.features();
        let tags = features
            .headers
            .iter()
            .map(|header| header.tag)
            .collect::<Vec<_>>();
        #[rustfmt::skip]
        assert_eq!(
            tags,
            tags![
                b"aalt", b"aalt", b"aalt", b"aalt", b"aalt",
                b"case", b"case", b"case", b"case", b"case",
                b"dnom", b"dnom", b"dnom", b"dnom", b"dnom",
                b"frac", b"frac", b"frac", b"frac", b"frac",
                b"liga", b"liga", b"liga", b"liga", b"liga",
                b"lnum", b"lnum", b"lnum", b"lnum", b"lnum",
                b"locl", b"locl", b"locl",
                b"numr", b"numr", b"numr", b"numr", b"numr",
                b"onum", b"onum", b"onum", b"onum", b"onum",
                b"ordn", b"ordn", b"ordn", b"ordn", b"ordn",
                b"pnum", b"pnum", b"pnum", b"pnum", b"pnum",
                b"sinf", b"sinf", b"sinf", b"sinf", b"sinf",
                b"subs", b"subs", b"subs", b"subs", b"subs",
                b"sups", b"sups", b"sups", b"sups", b"sups",
                b"tnum", b"tnum", b"tnum", b"tnum", b"tnum",
                b"zero", b"zero", b"zero", b"zero", b"zero",
            ],
        );
        let lookups = features
            .headers
            .iter()
            .map(|header| header.record.lookup_index_count)
            .collect::<Vec<_>>();
        #[rustfmt::skip]
        assert_eq!(
            lookups,
            vec![
                2, 2, 2, 2, 2,
                1, 1, 1, 1, 1,
                1, 1, 1, 1, 1,
                3, 3, 3, 3, 3,
                1, 1, 1, 1, 1,
                1, 1, 1, 1, 1,
                1, 1, 1,
                1, 1, 1, 1, 1,
                1, 1, 1, 1, 1,
                1, 1, 1, 1, 1,
                1, 1, 1, 1, 1,
                1, 1, 1, 1, 1,
                1, 1, 1, 1, 1,
                3, 3, 3, 3, 3,
                1, 1, 1, 1, 1,
                1, 1, 1, 1, 1,
            ],
        );
    }

    #[test]
    fn lookup_indices() {
        use std::collections::BTreeSet;

        use opentype::truetype::Tag;

        let table: GlyphSubstitution = ok!(Read::read(&mut setup!(SourceSerifPro, "GSUB")));
        let lookup_indices = |tags: &[&[u8; 4]]| {
            let tags = tags.iter().map(|tag| Tag(**tag)).collect::<BTreeSet<_>>();
            table.lookup_indices(&tags).into_iter().collect::<Vec<_>>()
        };
        let all = table
            .features()
            .headers
            .iter()
            .map(|header| header.tag)
            .collect::<BTreeSet<_>>();
        assert_eq!(table.lookup_indices(&all), (0..19).collect());
        // Lookup 18 is referred to by no feature.
        assert_eq!(lookup_indices(&[]), [18]);
        assert_eq!(lookup_indices(&[b"liga"]), [17, 18]);
        assert_eq!(lookup_indices(&[b"frac"]), [4, 6, 7, 18]);
    }

    #[test]
    fn lookups() {
        let table: GlyphSubstitution = ok!(Read::read(&mut setup!(SourceSerifPro, "GSUB")));
        let lookups = table.lookups();
        let types = lookups
            .records
            .iter()
            .map(|record| record.r#type)
            .collect::<Vec<_>>();
        assert_eq!(
            types,
            &[1, 3, 1, 1, 1, 1, 1, 6, 1, 1, 1, 1, 1, 1, 1, 1, 1, 4, 1],
        );
        let record = &lookups.records[0];
        assert_eq!(record.tables.len(), 1);
        match &*record.tables[0] {
            &Type::SingleSubstitution(substitution::Single::Format2(ref table)) => {
                assert_eq!(table.glyph_count, 61);
            }
            _ => unreachable!(),
        }
        let record = &lookups.records[17];
        assert_eq!(record.tables.len(), 1);
        match &*record.tables[0] {
            Type::LigatureSubstitution(table) => {
                assert_eq!(table.record_count, 1);
                let table = &table.records[0];
                assert_eq!(table.record_count, 3);
                let table = &table.records[0];
                assert_eq!(table.glyph_count, 2);
            }
            _ => unreachable!(),
        }
    }

    #[test]
    fn scripts() {
        let table: GlyphSubstitution = ok!(Read::read(&mut setup!(SourceSerifPro, "GSUB")));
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
        crate::support::round_trip::<opentype::tables::GlyphSubstitution>(
            crate::support::Fixture::SourceSerifPro,
            "GSUB",
        );
    }
}
