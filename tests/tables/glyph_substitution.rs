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

mod source_serif {
    use opentype::layout::{Language, Script};
    use opentype::tables::glyph_substitution::{Table as GlyphSubstitution, Type, substitution};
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
