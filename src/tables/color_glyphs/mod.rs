//! The [color table][1].
//!
//! [1]: https://learn.microsoft.com/en-us/typography/opentype/spec/colr

pub mod paint;

mod element;

use std::collections::{BTreeMap, BTreeSet};

use truetype::GlyphID;
use typeface::u24;

use crate::Result;
use crate::variations::index::Map;
use crate::variations::item::Store;

pub use element::*;
pub use paint::Paint;

/// A color table.
///
/// The paints reachable from the glyph paints and the layer paints are keyed by their offsets from
/// the beginning of the table. The offset of a glyph paint is the sum of the offset of the glyph
/// paints given in the header and the offset given in the corresponding record, and likewise for
/// the layer paints. The offset of a paint nested in another paint is the sum of the offset of the
/// latter and the offset it gives.
#[derive(Clone, Debug)]
#[rustfmt::skip]
pub struct ColorGlyphs {
    pub header: Header,
    pub glyphs: Vec<Glyph>, // baseGlyphRecords
    pub layers: Vec<Layer>, // layerRecords
    pub glyph_paints: Option<GlyphPaints>, // BaseGlyphList
    pub layer_paints: Option<LayerPaints>, // LayerList
    pub clips: Option<Clips>, // ClipList
    pub map: Option<Map>, // DeltaSetIndexMap
    pub variations: Option<Store>, // ItemVariationStore

    pub paints: BTreeMap<u32, Paint>,
}

/// The header of a color table.
#[derive(Clone, Debug)]
pub enum Header {
    /// Version 0.
    Version0(Header0),
    /// Version 1.
    Version1(Header1),
}

table! {
    /// The header of a color table of version 0.
    #[derive(Copy)]
    pub Header0 {
        version      (u16) = { 0 }, // version
        glyph_count  (u16), // numBaseGlyphRecords
        glyph_offset (u32), // baseGlyphRecordsOffset
        layer_offset (u32), // layerRecordsOffset
        layer_count  (u16), // numLayerRecords
    }
}

table! {
    /// The header of a color table of version 1.
    #[derive(Copy)]
    pub Header1 {
        version            (u16) = { 1 }, // version
        glyph_count        (u16), // numBaseGlyphRecords
        glyph_offset       (u32), // baseGlyphRecordsOffset
        layer_offset       (u32), // layerRecordsOffset
        layer_count        (u16), // numLayerRecords
        glyph_paint_offset (u32), // baseGlyphListOffset
        layer_paint_offset (u32), // layerListOffset
        clip_offset        (u32), // clipListOffset
        map_offset         (u32), // varIndexMapOffset
        variation_offset   (u32), // itemVariationStoreOffset
    }
}

table! {
    /// A glyph.
    #[derive(Copy)]
    pub Glyph { // BaseGlyph
        glyph_id    (GlyphID), // glyphID
        layer_index (u16    ), // firstLayerIndex
        layer_count (u16    ), // numLayers
    }
}

table! {
    /// A layer.
    #[derive(Copy)]
    pub Layer { // Layer
        glyph_id      (GlyphID), // glyphID
        palette_index (u16    ), // paletteIndex
    }
}

table! {
    /// Glyph paints.
    pub GlyphPaints { // BaseGlyphList
        count (u32), // numBaseGlyphPaintRecords

        records (Vec<GlyphPaint>) |this, tape| { // baseGlyphPaintRecords
            (0..this.count).map(|_| tape.take()).collect()
        },
    }
}

table! {
    /// A glyph paint.
    #[derive(Copy)]
    pub GlyphPaint { // BaseGlyphPaintRecord
        glyph_id     (GlyphID), // glyphID
        paint_offset (u32    ), // paintOffset
    }
}

table! {
    /// Layer paints.
    pub LayerPaints { // LayerList
        count (u32), // numLayers

        offsets (Vec<u32>) |this, tape| { // paintOffsets
            (0..this.count).map(|_| tape.take()).collect()
        },
    }
}

table! {
    @position
    /// Clips.
    pub Clips { // ClipList
        format (u8 ) = { 1 }, // format
        count  (u32), // numClips

        records (Vec<Clip>) |this, tape, position| { // clips
            let mut values = (0..this.count)
                .map(|_| tape.take())
                .collect::<Result<Vec<Clip>>>()?;
            for value in values.iter_mut() {
                tape.jump(position + value.clip_box_offset.0 as u64)?;
                value.clip_box = tape.take()?;
            }
            Ok(values)
        },
    }
}

table! {
    @define
    /// A clip.
    #[derive(Copy)]
    pub Clip { // Clip
        start_glyph_id  (GlyphID), // startGlyphID
        end_glyph_id    (GlyphID), // endGlyphID
        clip_box_offset (u24    ), // clipBoxOffset

        clip_box (ClipBox),
    }
}

/// A clip box.
#[derive(Clone, Copy, Debug)]
pub enum ClipBox {
    /// Format 1.
    Format1(ClipBox1),
    /// Format 2.
    Format2(ClipBox2),
}

table! {
    /// A clip box in format 1.
    #[derive(Copy)]
    pub ClipBox1 { // ClipBoxFormat1
        format (u8 ) = { 1 }, // format
        min_x  (i16), // xMin
        min_y  (i16), // yMin
        max_x  (i16), // xMax
        max_y  (i16), // yMax
    }
}

table! {
    /// A clip box in format 2.
    #[derive(Copy)]
    pub ClipBox2 { // ClipBoxFormat2
        format          (u8 ) = { 2 }, // format
        min_x           (i16), // xMin
        min_y           (i16), // yMin
        max_x           (i16), // xMax
        max_y           (i16), // yMax
        variation_index (u32), // varIndexBase
    }
}

impl ColorGlyphs {
    /// Compute the closure of a set of glyphs.
    ///
    /// The result contains the given glyphs and all the glyphs that are needed for drawing them
    /// according to both versions of the table.
    pub fn closure(&self, glyph_ids: &BTreeSet<GlyphID>) -> BTreeSet<GlyphID> {
        let (glyph_paint_offset, layer_paint_offset) = match self.header {
            Header::Version0(_) => (0, 0),
            Header::Version1(ref header) => (header.glyph_paint_offset, header.layer_paint_offset),
        };
        let glyphs = self
            .glyphs
            .iter()
            .map(|record| (record.glyph_id, record))
            .collect::<BTreeMap<_, _>>();
        let glyph_paints = self
            .glyph_paints
            .iter()
            .flat_map(|value| value.records.iter())
            .filter_map(|record| {
                glyph_paint_offset
                    .checked_add(record.paint_offset)
                    .map(|offset| (record.glyph_id, offset))
            })
            .collect::<BTreeMap<_, _>>();
        let layer_paints = self
            .layer_paints
            .as_ref()
            .map(|value| &*value.offsets)
            .unwrap_or_default();

        // The paints form a graph where glyphs and layers can refer to one another. Each glyph
        // and each paint are visited only once.
        let mut values = glyph_ids.clone();
        let mut glyph_ids = glyph_ids.iter().copied().collect::<Vec<_>>();
        let mut seen_glyph_ids = BTreeSet::new();
        let mut offsets = vec![];
        let mut seen_offsets = BTreeSet::new();
        while let Some(glyph_id) = glyph_ids.pop() {
            if !seen_glyph_ids.insert(glyph_id) {
                continue;
            }
            if let Some(record) = glyphs.get(&glyph_id) {
                let start = record.layer_index as usize;
                let end = (start + record.layer_count as usize).min(self.layers.len());
                values.extend(
                    self.layers
                        .get(start..end)
                        .into_iter()
                        .flatten()
                        .map(|layer| layer.glyph_id),
                );
            }
            offsets.extend(glyph_paints.get(&glyph_id).copied());
            while let Some(offset) = offsets.pop() {
                if !seen_offsets.insert(offset) {
                    continue;
                }
                let paint = match self.paints.get(&offset) {
                    Some(paint) => paint,
                    _ => continue,
                };
                match paint {
                    Paint::LayerReference(value) => {
                        let start = value.layer_index as usize;
                        let end = start
                            .saturating_add(value.layer_count as usize)
                            .min(layer_paints.len());
                        offsets.extend(
                            layer_paints
                                .get(start..end)
                                .into_iter()
                                .flatten()
                                .filter_map(|offset| layer_paint_offset.checked_add(*offset)),
                        );
                    }
                    Paint::Glyph(value) => {
                        values.insert(value.glyph_id);
                    }
                    Paint::GlyphReference(value) => {
                        values.insert(value.glyph_id);
                        glyph_ids.push(value.glyph_id);
                    }
                    _ => {}
                }
                offsets.extend(
                    paint
                        .paint_offsets()
                        .into_iter()
                        .flatten()
                        .filter_map(|other| offset.checked_add(other)),
                );
            }
        }
        values
    }
}

impl crate::value::Read for ColorGlyphs {
    fn read<T: crate::tape::Read>(tape: &mut T) -> Result<Self> {
        let position = tape.position()?;
        let header = tape.take::<Header>()?;
        let (glyph_count, glyph_offset, layer_offset, layer_count) = match header {
            Header::Version0(ref header) => (
                header.glyph_count,
                header.glyph_offset,
                header.layer_offset,
                header.layer_count,
            ),
            Header::Version1(ref header) => (
                header.glyph_count,
                header.glyph_offset,
                header.layer_offset,
                header.layer_count,
            ),
        };
        let glyphs = jump_take_given!(@unwrap tape, position, glyph_offset, glyph_count as usize);
        let layers = jump_take_given!(@unwrap tape, position, layer_offset, layer_count as usize);
        let mut table = Self {
            header,
            glyphs,
            layers,
            glyph_paints: None,
            layer_paints: None,
            clips: None,
            map: None,
            variations: None,
            paints: Default::default(),
        };
        let header = match table.header {
            Header::Version0(_) => return Ok(table),
            Header::Version1(header) => header,
        };
        table.glyph_paints = jump_take_maybe!(@unwrap tape, position, header.glyph_paint_offset);
        table.layer_paints = jump_take_maybe!(@unwrap tape, position, header.layer_paint_offset);
        table.clips = jump_take_maybe!(@unwrap tape, position, header.clip_offset);
        table.map = jump_take_maybe!(@unwrap tape, position, header.map_offset);
        table.variations = jump_take_maybe!(@unwrap tape, position, header.variation_offset);

        // The paints form a graph where a paint can be referenced more than once. Each one is
        // read only once.
        let mut offsets = vec![];
        if let Some(ref value) = table.glyph_paints {
            for record in value.records.iter() {
                offsets.push(header.glyph_paint_offset.checked_add(record.paint_offset));
            }
        }
        if let Some(ref value) = table.layer_paints {
            for offset in value.offsets.iter() {
                offsets.push(header.layer_paint_offset.checked_add(*offset));
            }
        }
        while let Some(offset) = offsets.pop() {
            let offset = match offset {
                Some(offset) => offset,
                _ => raise!("found a malformed paint in the color table"),
            };
            if table.paints.contains_key(&offset) {
                continue;
            }
            tape.jump(position + offset as u64)?;
            let paint = tape.take::<Paint>()?;
            offsets.extend(
                paint
                    .paint_offsets()
                    .into_iter()
                    .flatten()
                    .map(|other| offset.checked_add(other)),
            );
            table.paints.insert(offset, paint);
        }
        Ok(table)
    }
}

impl crate::value::Read for Header {
    fn read<T: crate::tape::Read>(tape: &mut T) -> Result<Self> {
        Ok(match tape.peek::<u16>()? {
            0 => Self::Version0(tape.take()?),
            1 => Self::Version1(tape.take()?),
            value => raise!("found an unknown version of the color table ({value})"),
        })
    }
}

impl crate::value::Read for Clip {
    fn read<T: crate::tape::Read>(tape: &mut T) -> Result<Self> {
        Ok(Self {
            start_glyph_id: tape.take()?,
            end_glyph_id: tape.take()?,
            clip_box_offset: tape.take()?,
            clip_box: Default::default(),
        })
    }
}

impl Default for ClipBox {
    #[inline]
    fn default() -> Self {
        ClipBox::Format1(ClipBox1::default())
    }
}

impl crate::value::Read for ClipBox {
    fn read<T: crate::tape::Read>(tape: &mut T) -> Result<Self> {
        Ok(match tape.peek::<u8>()? {
            1 => Self::Format1(tape.take()?),
            2 => Self::Format2(tape.take()?),
            value => raise!("found an unknown format of the clip box ({value})"),
        })
    }
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use typeface::u24;

    use super::{
        ColorGlyphs, CompositeMode, Glyph, GlyphPaint, GlyphPaints, Header, Header1, Layer,
        LayerPaints, Paint, paint,
    };
    use crate::value::Read;

    macro_rules! ok(($result:expr) => ($result.unwrap()));

    #[test]
    fn closure() {
        // The first glyph refers to two layers, one of which refers to the second glyph, and the
        // second glyph refers back to the first one. The third glyph is of version 0.
        let table = ColorGlyphs {
            header: Header::Version1(Header1 {
                version: 1,
                glyph_paint_offset: 100,
                layer_paint_offset: 200,
                ..Default::default()
            }),
            glyphs: vec![Glyph {
                glyph_id: 3,
                layer_index: 1,
                layer_count: 2,
            }],
            layers: vec![
                Layer {
                    glyph_id: 12,
                    palette_index: 0,
                },
                Layer {
                    glyph_id: 13,
                    palette_index: 0,
                },
                Layer {
                    glyph_id: 14,
                    palette_index: 1,
                },
            ],
            glyph_paints: Some(GlyphPaints {
                count: 2,
                records: vec![
                    GlyphPaint {
                        glyph_id: 1,
                        paint_offset: 0,
                    },
                    GlyphPaint {
                        glyph_id: 2,
                        paint_offset: 10,
                    },
                ],
            }),
            layer_paints: Some(LayerPaints {
                count: 3,
                offsets: vec![100, 120, 130],
            }),
            clips: None,
            map: None,
            variations: None,
            paints: [
                (
                    100,
                    Paint::LayerReference(paint::LayerReference {
                        format: 1,
                        layer_count: 2,
                        layer_index: 0,
                    }),
                ),
                (
                    110,
                    Paint::Glyph(paint::Glyph {
                        format: 10,
                        paint_offset: u24(5),
                        glyph_id: 11,
                    }),
                ),
                (
                    115,
                    Paint::GlyphReference(paint::GlyphReference {
                        format: 11,
                        glyph_id: 1,
                    }),
                ),
                (
                    300,
                    Paint::Glyph(paint::Glyph {
                        format: 10,
                        paint_offset: u24(10),
                        glyph_id: 10,
                    }),
                ),
                (
                    310,
                    Paint::Solid(paint::Solid {
                        format: 2,
                        ..Default::default()
                    }),
                ),
                (
                    320,
                    Paint::GlyphReference(paint::GlyphReference {
                        format: 11,
                        glyph_id: 2,
                    }),
                ),
                (
                    330,
                    Paint::Glyph(paint::Glyph {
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
        let table = ok!(ColorGlyphs::read(&mut tape));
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
        let table = ok!(ColorGlyphs::read(&mut tape));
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
            [50, 56, 64]
        );
        match ok!(table.paints.get(&50)) {
            Paint::Glyph(paint) => {
                assert_eq!(paint.paint_offset, u24(6));
                assert_eq!(paint.glyph_id, 7);
            }
            _ => unreachable!(),
        }
        match ok!(table.paints.get(&56)) {
            Paint::Composite(paint) => {
                assert_eq!(paint.source_paint_offset, u24(8));
                assert_eq!(paint.mode, CompositeMode::SourceOver);
                assert_eq!(paint.backdrop_paint_offset, u24(0));
            }
            _ => unreachable!(),
        }
        match ok!(table.paints.get(&64)) {
            Paint::Solid(paint) => {
                assert_eq!(paint.palette_index, 5);
                assert_eq!(f32::from(paint.alpha), 1.0);
                assert_eq!(paint.variation_index, None);
            }
            _ => unreachable!(),
        }
    }
}
