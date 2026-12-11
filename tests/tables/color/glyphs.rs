mod kalnia_glaze {
    use std::collections::BTreeSet;

    use opentype::tables::color::glyphs::paint;
    use opentype::tables::color::glyphs::{Header, Table as ColorGlyphs};
    use opentype::value::Read;

    #[test]
    fn closure() {
        let table: ColorGlyphs = ok!(Read::read(&mut setup!(KalniaGlaze, "COLR")));

        let glyph_ids = (0..1138).collect::<BTreeSet<_>>();
        assert_eq!(table.closure(&glyph_ids), glyph_ids);

        let glyph_ids = (0..100).collect::<BTreeSet<_>>();
        let other = table.closure(&glyph_ids);
        assert_eq!(other.len(), 198);
        assert!(other.is_superset(&glyph_ids));
        assert_eq!(table.closure(&other), other);
    }

    #[test]
    fn read() {
        let table: ColorGlyphs = ok!(Read::read(&mut setup!(KalniaGlaze, "COLR")));
        let header = match table.header {
            Header::Version1(ref value) => value,
            _ => unreachable!(),
        };
        assert!(table.glyphs.is_empty());
        assert!(table.layers.is_empty());
        let glyph_paints = ok!(table.glyph_paints.as_ref());
        assert_eq!(glyph_paints.records.len(), 387);
        assert_eq!(ok!(table.layer_paints.as_ref()).offsets.len(), 714);
        assert!(table.clips.is_none());
        assert_eq!(table.paints.len(), 1698);

        let map = ok!(table.map.as_ref());
        assert_eq!(map.entry_count, 1870);
        assert_eq!(map.get(0), Some((0xffff, 0xffff)));
        assert_eq!(ok!(table.variations.as_ref()).records.len(), 1);

        let record = &glyph_paints.records[0];
        assert_eq!(record.glyph_id, 0);
        let offset = header.glyph_paint_offset + record.paint_offset;
        let paint = match ok!(table.paints.get(&offset)) {
            paint::Record::Glyph(value) => value,
            _ => unreachable!(),
        };
        assert_eq!(paint.glyph_id, 0);
        assert!(table.paints.contains_key(&(offset + paint.paint_offset.0)));

        let (mut constant, mut variable, mut stop_count) = (0, 0, 0);
        for paint in table.paints.values() {
            if let paint::Record::LinearGradient(value) = paint {
                assert_eq!(
                    value.color_line.stops.len(),
                    value.color_line.stop_count as usize,
                );
                stop_count += value.color_line.stops.len();
                let mut stops = value.color_line.stops.iter();
                if value.variation_index.is_some() {
                    assert!(stops.all(|stop| stop.variation_index.is_some()));
                    variable += 1;
                } else {
                    assert!(stops.all(|stop| stop.variation_index.is_none()));
                    constant += 1;
                }
            }
        }
        assert_eq!(constant, 310);
        assert_eq!(variable, 287);
        assert_eq!(stop_count, 2985);
    }

    #[test]
    fn write() {
        super::round_trip(crate::support::Fixture::KalniaGlaze);
    }

    #[test]
    fn variations() {
        let table: ColorGlyphs = ok!(Read::read(&mut setup!(KalniaGlaze, "COLR")));
        let store = ok!(table.variations.as_ref());
        assert_eq!(store.records.len(), 1);
        assert_eq!(store.records[0].item_count, 2);
        for (coordinates, sum, value) in [
            ([0.3, 0.7], -12739.28, -4547.48),
            ([-0.6, 0.25], -819.0, 0.0),
        ] {
            let values = [
                ok!(store.evaluate(0, 0, &coordinates)),
                ok!(store.evaluate(0, 1, &coordinates)),
            ];
            assert!((values[0] + values[1] - sum).abs() < 1e-2);
            assert!((values[1] - value).abs() < 1e-2);
        }
    }
}

mod noto_color_emoji {
    use std::collections::BTreeSet;

    use opentype::tables::color::glyphs::Table as ColorGlyphs;
    use opentype::tables::color::glyphs::clip_box;
    use opentype::tables::color::glyphs::paint;
    use opentype::value::Read;

    #[test]
    fn closure() {
        let table: ColorGlyphs = ok!(Read::read(&mut setup!(NotoColorEmoji, "COLR")));

        let glyph_ids = (0..100).collect::<BTreeSet<_>>();
        let other = table.closure(&glyph_ids);
        assert_eq!(other.len(), 389);
        assert!(other.is_superset(&glyph_ids));
        assert_eq!(table.closure(&other), other);

        let glyph_ids = (0..39537).step_by(7).collect::<BTreeSet<_>>();
        assert_eq!(table.closure(&glyph_ids).len(), 13585);
    }

    #[test]
    fn read() {
        let table: ColorGlyphs = ok!(Read::read(&mut setup!(NotoColorEmoji, "COLR")));
        assert_eq!(ok!(table.glyph_paints.as_ref()).records.len(), 3837);
        assert_eq!(ok!(table.layer_paints.as_ref()).offsets.len(), 68637);
        assert!(table.map.is_none());
        assert!(table.variations.is_none());

        let clips = ok!(table.clips.as_ref());
        assert_eq!(clips.records.len(), 1966);
        let clip = &clips.records[0];
        assert_eq!((clip.start_glyph_id, clip.end_glyph_id), (2, 3));
        let clip_box = match *clip.clip_box {
            clip_box::Record::Format1(ref value) => value,
            _ => unreachable!(),
        };
        assert_eq!(
            (
                clip_box.min_x,
                clip_box.min_y,
                clip_box.max_x,
                clip_box.max_y,
            ),
            (480, 192, 800, 512),
        );

        assert_eq!(table.paints.len(), 83843);
        let mut counts = [0; 10];
        for paint in table.paints.values() {
            let index = match paint {
                paint::Record::LayerReference(_) => 0,
                paint::Record::Solid(_) => 1,
                paint::Record::LinearGradient(_) => 2,
                paint::Record::RadialGradient(_) => 3,
                paint::Record::Glyph(_) => 4,
                paint::Record::Transform(_) => 5,
                paint::Record::Translate(_) => 6,
                paint::Record::Scale(_) => 7,
                paint::Record::ScaleAroundCenter(_) => 8,
                paint::Record::Composite(_) => 9,
                _ => unreachable!(),
            };
            counts[index] += 1;
        }
        assert_eq!(
            counts,
            [6809, 4797, 2380, 4202, 48468, 15736, 109, 776, 4, 562],
        );
    }

    #[test]
    fn write() {
        super::round_trip(crate::support::Fixture::NotoColorEmoji);
    }
}

// Write a table, check that it reads back equivalent to the original one, ignoring offsets, and
// check that writing it again gives the same. The paints are keyed by their offsets, which
// legitimately differ, and are compared as reached from the glyph paints and the layer paints
// instead.
fn round_trip(fixture: crate::support::Fixture) {
    use std::io::Cursor;

    use opentype::tables::ColorGlyphs;
    use opentype::tables::color::glyphs::Header;
    use opentype::value::{Read, Write};

    use crate::support::strip_offsets;

    fn expand(table: &ColorGlyphs, offset: u32, result: &mut String) {
        let paint = ok!(table.paints.get(&offset));
        result.push_str(&strip_offsets(&format!("{paint:?}")));
        for other in paint.paint_offsets().into_iter().flatten() {
            expand(table, offset + other, result);
        }
    }

    let table: ColorGlyphs = ok!(Read::read(&mut crate::support::setup(
        fixture,
        Some("COLR")
    )));
    let data = ok!(table.to_bytes());
    let other: ColorGlyphs = ok!(Read::read(&mut Cursor::new(&data)));
    assert_eq!(ok!(other.to_bytes()), data);
    let describe = |table: &ColorGlyphs| {
        let (glyph_paint_offset, layer_paint_offset) = match table.header {
            Header::Version1(ref header) => (header.glyph_paint_offset, header.layer_paint_offset),
            _ => unreachable!(),
        };
        let mut paints = String::new();
        if let Some(ref value) = table.glyph_paints {
            for record in value.records.iter() {
                paints.push_str(&format!("{}: ", record.glyph_id));
                expand(table, glyph_paint_offset + record.paint_offset, &mut paints);
            }
        }
        if let Some(ref value) = table.layer_paints {
            for offset in value.offsets.iter() {
                expand(table, layer_paint_offset + offset, &mut paints);
            }
        }
        format!(
            "{} {:?} {:?} {:?} {:?} {:?} {}",
            table.paints.len(),
            table.glyphs,
            table.layers,
            strip_offsets(&format!("{:?}", table.clips)),
            table.map,
            table.variations,
            paints,
        )
    };
    assert_eq!(describe(&other), describe(&table));
}
