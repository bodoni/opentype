use std::io::Cursor;

use truetype::glyph::{Mapping, Remap};
use truetype::u24;

use super::{
    Header, Header0, Header1, Table, composite, glyph, glyph_paint, layer, layer_paint, paint,
};
use crate::value::{Read, Write};

macro_rules! ok(($result:expr) => ($result.unwrap()));

#[test]
fn closure() {
    // The first glyph refers to two layers, one of which refers to the second glyph, and the
    // second glyph refers back to the first one. The third glyph is of version 0.
    let table = Table {
        header: Header::Version1(Header1 {
            version: 1,
            glyph_paint_offset: 100,
            layer_paint_offset: 200,
            ..Default::default()
        }),
        glyphs: vec![glyph::Record {
            glyph_id: 3,
            layer_index: 1,
            layer_count: 2,
        }],
        layers: vec![
            layer::Record {
                glyph_id: 12,
                palette_index: 0,
            },
            layer::Record {
                glyph_id: 13,
                palette_index: 0,
            },
            layer::Record {
                glyph_id: 14,
                palette_index: 1,
            },
        ],
        glyph_paints: Some(glyph_paint::Records {
            record_count: 2,
            records: vec![
                glyph_paint::Record {
                    glyph_id: 1,
                    paint_offset: 0,
                },
                glyph_paint::Record {
                    glyph_id: 2,
                    paint_offset: 10,
                },
            ],
        }),
        layer_paints: Some(layer_paint::Records {
            offset_count: 3,
            offsets: vec![100, 120, 130],
        }),
        clips: None,
        map: None,
        variations: None,
        paints: [
            (
                100,
                paint::Record::LayerReference(paint::LayerReference {
                    format: 1,
                    layer_count: 2,
                    layer_index: 0,
                }),
            ),
            (
                110,
                paint::Record::Glyph(paint::Glyph {
                    format: 10,
                    paint_offset: u24(5),
                    glyph_id: 11,
                }),
            ),
            (
                115,
                paint::Record::GlyphReference(paint::GlyphReference {
                    format: 11,
                    glyph_id: 1,
                }),
            ),
            (
                300,
                paint::Record::Glyph(paint::Glyph {
                    format: 10,
                    paint_offset: u24(10),
                    glyph_id: 10,
                }),
            ),
            (
                310,
                paint::Record::Solid(paint::Solid {
                    format: 2,
                    ..Default::default()
                }),
            ),
            (
                320,
                paint::Record::GlyphReference(paint::GlyphReference {
                    format: 11,
                    glyph_id: 2,
                }),
            ),
            (
                330,
                paint::Record::Glyph(paint::Glyph {
                    format: 10,
                    paint_offset: u24(0),
                    glyph_id: 15,
                }),
            ),
        ]
        .into(),
    };

    assert!(table.closure(&[].into()).is_empty());
    assert_eq!(table.closure(&[1].into()), [1, 2, 10, 11].into());
    assert_eq!(table.closure(&[2].into()), [1, 2, 10, 11].into());
    assert_eq!(table.closure(&[3].into()), [3, 13, 14].into());
    assert_eq!(table.closure(&[7, 10].into()), [7, 10].into());
}

#[test]
fn remap_version1() {
    // The first glyph refers to layers 1 and 2, and the second glyph to layers 2 and 3, which
    // overlap and are kept once. The third glyph, which refers to layer 0, is dropped, and so is
    // layer 0.
    let layer = |layer_index, layer_count| {
        paint::Record::LayerReference(paint::LayerReference {
            format: 1,
            layer_count,
            layer_index,
        })
    };
    let solid = |palette_index| {
        paint::Record::Solid(paint::Solid {
            format: 2,
            palette_index,
            ..Default::default()
        })
    };
    let mut table = Table {
        header: Header::Version1(Header1 {
            version: 1,
            glyph_paint_offset: 100,
            layer_paint_offset: 200,
            ..Default::default()
        }),
        glyphs: vec![],
        layers: vec![],
        glyph_paints: Some(glyph_paint::Records {
            record_count: 3,
            records: [(1, 0), (2, 10), (3, 20)]
                .map(|(glyph_id, paint_offset)| glyph_paint::Record {
                    glyph_id,
                    paint_offset,
                })
                .to_vec(),
        }),
        layer_paints: Some(layer_paint::Records {
            offset_count: 4,
            offsets: vec![100, 110, 120, 130],
        }),
        clips: None,
        map: None,
        variations: None,
        paints: [
            (100, layer(1, 2)),
            (110, layer(2, 2)),
            (120, layer(0, 1)),
            (300, solid(0)),
            (310, solid(1)),
            (320, solid(2)),
            (330, solid(3)),
        ]
        .into(),
    };
    assert!(table.remap(&Mapping::consecutive([0, 1, 2])));
    assert_eq!(ok!(table.layer_paints.as_ref()).offsets, [110, 120, 130]);
    let index = |offset| match table.paints[&offset] {
        paint::Record::LayerReference(ref value) => (value.layer_index, value.layer_count),
        _ => unreachable!(),
    };
    assert_eq!(index(100), (0, 2));
    assert_eq!(index(110), (1, 2));
    let data = ok!(table.to_bytes());
    let other = ok!(Table::read(&mut Cursor::new(data)));
    assert_eq!(ok!(other.layer_paints.as_ref()).offsets.len(), 3);
}

#[test]
fn remap_version0() {
    // The second base glyph is dropped, the layers shared by the first and the third ones are
    // kept once, and the layers of the second one are dropped.
    let mut table = Table {
        header: Header::Version0(Header0::default()),
        glyphs: [(5, 0, 2), (6, 2, 1), (8, 0, 2)]
            .map(|(glyph_id, layer_index, layer_count)| glyph::Record {
                glyph_id,
                layer_index,
                layer_count,
            })
            .to_vec(),
        layers: [(10, 0), (11, 1), (12, 2)]
            .map(|(glyph_id, palette_index)| layer::Record {
                glyph_id,
                palette_index,
            })
            .to_vec(),
        glyph_paints: None,
        layer_paints: None,
        clips: None,
        map: None,
        variations: None,
        paints: Default::default(),
    };
    assert!(table.remap(&Mapping::consecutive([0, 5, 8, 10, 11])));
    let glyphs = table
        .glyphs
        .iter()
        .map(|record| (record.glyph_id, record.layer_index, record.layer_count))
        .collect::<Vec<_>>();
    assert_eq!(glyphs, [(1, 0, 2), (2, 0, 2)]);
    let layers = table
        .layers
        .iter()
        .map(|record| (record.glyph_id, record.palette_index))
        .collect::<Vec<_>>();
    assert_eq!(layers, [(3, 0), (4, 1)]);
}

#[test]
fn version0() {
    #[rustfmt::skip]
    let data: &[u8] = &[
        0xff, 0xff, // padding
        0, 0, 0, 1, 0, 0, 0, 14, 0, 0, 0, 20, 0, 2, // header
        0, 5, 0, 0, 0, 2, // BaseGlyph
        0, 6, 0, 0, // Layer
        0, 7, 0xff, 0xff, // Layer
    ];
    let mut tape = Cursor::new(data);
    tape.set_position(2);
    let table = ok!(Table::read(&mut tape));
    assert!(matches!(table.header, Header::Version0(_)));
    assert_eq!(table.glyphs.len(), 1);
    assert_eq!(table.glyphs[0].glyph_id, 5);
    assert_eq!(table.glyphs[0].layer_index, 0);
    assert_eq!(table.glyphs[0].layer_count, 2);
    assert_eq!(table.layers.len(), 2);
    assert_eq!(table.layers[0].glyph_id, 6);
    assert_eq!(table.layers[0].palette_index, 0);
    assert_eq!(table.layers[1].glyph_id, 7);
    assert_eq!(table.layers[1].palette_index, 0xffff);
    assert!(table.glyph_paints.is_none());
    assert!(table.paints.is_empty());
    assert_eq!(ok!(table.to_bytes()), &data[2..]);
}

#[test]
fn version1() {
    // The first paint is referenced twice, and the second one refers to itself.
    #[rustfmt::skip]
    let data: &[u8] = &[
        0xff, 0xff, // padding
        0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, // header
        0, 0, 0, 34, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, // header
        0, 0, 0, 2, // BaseGlyphList
        0, 1, 0, 0, 0, 16, // BaseGlyphPaintRecord
        0, 2, 0, 0, 0, 16, // BaseGlyphPaintRecord
        10, 0, 0, 6, 0, 7, // PaintGlyph
        32, 0, 0, 8, 3, 0, 0, 0, // PaintComposite
        2, 0, 5, 0x40, 0x00, // PaintSolid
    ];
    let mut tape = Cursor::new(data);
    tape.set_position(2);
    let table = ok!(Table::read(&mut tape));
    assert!(matches!(table.header, Header::Version1(_)));
    assert!(table.glyphs.is_empty());
    assert!(table.layers.is_empty());
    let records = &ok!(table.glyph_paints.as_ref()).records;
    assert_eq!(records.len(), 2);
    assert_eq!(records[1].glyph_id, 2);
    assert_eq!(records[1].paint_offset, 16);
    assert!(table.layer_paints.is_none());
    assert!(table.clips.is_none());
    assert_eq!(
        table.paints.keys().copied().collect::<Vec<_>>(),
        [50, 56, 64],
    );
    match ok!(table.paints.get(&50)) {
        paint::Record::Glyph(paint) => {
            assert_eq!(paint.paint_offset, u24(6));
            assert_eq!(paint.glyph_id, 7);
        }
        _ => unreachable!(),
    }
    match ok!(table.paints.get(&56)) {
        paint::Record::Composite(paint) => {
            assert_eq!(paint.source_paint_offset, u24(8));
            assert_eq!(paint.mode, composite::Mode::SourceOver);
            assert_eq!(paint.backdrop_paint_offset, u24(0));
        }
        _ => unreachable!(),
    }
    match ok!(table.paints.get(&64)) {
        paint::Record::Solid(paint) => {
            assert_eq!(paint.palette_index, 5);
            assert_eq!(f32::from(paint.alpha), 1.0);
            assert_eq!(paint.variation_index, None);
        }
        _ => unreachable!(),
    }
    assert!(table.to_bytes().is_err());
}
