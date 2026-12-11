mod kalnia_glaze {
    use opentype::tables::ColorPalettes;
    use opentype::value::Read;

    #[test]
    fn read() {
        use opentype::tables::color::palettes::Table;

        let table: ColorPalettes = ok!(Read::read(&mut setup!(KalniaGlaze, "CPAL")));
        let table = match table {
            Table::Version1(ref value) => value,
            _ => unreachable!(),
        };
        assert_eq!(table.entry_count, 9);
        assert_eq!(table.palette_count, 2);
        let flags = ok!(table.palette_flags.as_ref());
        assert!(flags[0].is_usable_with_light_background());
        assert!(!flags[0].is_usable_with_dark_background());
        assert!(flags[1].is_usable_with_dark_background());
        assert!(table.palette_labels.is_none());
        assert!(table.entry_labels.is_none());
    }
}

mod noto_color_emoji {
    use opentype::tables::color::palettes::Table as ColorPalettes;
    use opentype::value::Read;

    #[test]
    fn read() {
        let table: ColorPalettes = ok!(Read::read(&mut setup!(NotoColorEmoji, "CPAL")));
        assert!(matches!(table, ColorPalettes::Version0(_)));
        let values = table
            .iter()
            .map(|palette| {
                palette
                    .map(|color| {
                        format!(
                            "#{:02x}{:02x}{:02x}{:02x}",
                            color.red, color.green, color.blue, color.alpha,
                        )
                    })
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>();
        assert_eq!(values.len(), 1);
        assert_eq!(values[0].len(), 5895);
        assert_eq!(
            values[0].iter().take(10).collect::<Vec<_>>(),
            &[
                "#000000ff",
                "#00000dff",
                "#000066ff",
                "#000088ff",
                "#00008bff",
                "#000095ff",
                "#0000ffff",
                "#000101ff",
                "#000200ff",
                "#000202ff",
            ],
        );
    }
}
