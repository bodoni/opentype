//! The [color-glyphs table][1].
//!
//! [1]: https://learn.microsoft.com/en-us/typography/opentype/spec/colr

pub mod affine;
pub mod clip;
pub mod clip_box;
pub mod color_line;
pub mod composite;
pub mod glyph;
pub mod glyph_paint;
pub mod layer;
pub mod layer_paint;
pub mod paint;

#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet};

use truetype::{GlyphID, u24};

use crate::Result;
use crate::variations::index::Map;
use crate::variations::item::Store;

/// A color-glyphs table.
///
/// The paints reachable from the glyph paints and the layer paints are keyed by their offsets from
/// the beginning of the table. The offset of a glyph paint is the sum of the offset of the glyph
/// paints given in the header and the offset given in the corresponding record, and likewise for
/// the layer paints. The offset of a paint nested in another paint is the sum of the offset of the
/// latter and the offset it gives.
#[derive(Clone, Debug)]
pub struct Table {
    pub header: Header,
    pub glyphs: Vec<glyph::Record>,                 // baseGlyphRecords
    pub layers: Vec<layer::Record>,                 // layerRecords
    pub glyph_paints: Option<glyph_paint::Records>, // BaseGlyphList
    pub layer_paints: Option<layer_paint::Records>, // LayerList
    pub clips: Option<clip::Records>,               // ClipList
    pub map: Option<Map>,                           // DeltaSetIndexMap
    pub variations: Option<Store>,                  // ItemVariationStore

    pub paints: BTreeMap<u32, paint::Record>,
}

/// The header of a color-glyphs table.
#[derive(Clone, Debug)]
pub enum Header {
    /// Version 0.
    Version0(Header0),
    /// Version 1.
    Version1(Header1),
}

table! {
    /// The header of a color-glyphs table of version 0.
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
    /// The header of a color-glyphs table of version 1.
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

impl Table {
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
                    paint::Record::LayerReference(value) => {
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
                    paint::Record::Glyph(value) => {
                        values.insert(value.glyph_id);
                    }
                    paint::Record::GlyphReference(value) => {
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

impl crate::value::Read for Table {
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
                _ => raise!("found a malformed paint in the color-glyphs table"),
            };
            if table.paints.contains_key(&offset) {
                continue;
            }
            tape.jump(position + offset as u64)?;
            let paint = tape.take::<paint::Record>()?;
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

impl crate::value::Write for Table {
    fn write<T: crate::tape::Write>(&self, tape: &mut T) -> Result<()> {
        // The offsets and the counts are computed. The records of glyphs and layers, the lists
        // of glyph paints, layer paints, and clips, the index map, and the variation store follow
        // the header in this order. The paints follow them in the order of the original table,
        // which keeps the offsets between paints forward, and the color lines and the
        // transformations of the paints follow the paints, with identical ones placed once.
        let version1 = matches!(self.header, Header::Version1(_));
        let mut offset = if version1 { 34 } else { 14 };
        let glyph_offset = if self.glyphs.is_empty() { 0 } else { offset };
        offset += 6 * self.glyphs.len();
        let layer_offset = if self.layers.is_empty() { 0 } else { offset };
        offset += 4 * self.layers.len();
        let mut chunks = vec![];
        let mut paint_offsets = [0; 5];
        if version1 {
            let sizes = [
                self.glyph_paints
                    .as_ref()
                    .map(|value| 4 + 6 * value.records.len()),
                self.layer_paints
                    .as_ref()
                    .map(|value| 4 + 4 * value.offsets.len()),
                None,
                None,
                None,
            ];
            let others = [
                None,
                None,
                self.clips
                    .as_ref()
                    .map(crate::value::Write::to_bytes)
                    .transpose()?,
                self.map
                    .as_ref()
                    .map(crate::value::Write::to_bytes)
                    .transpose()?,
                self.variations
                    .as_ref()
                    .map(crate::value::Write::to_bytes)
                    .transpose()?,
            ];
            for (index, (size, other)) in sizes.into_iter().zip(others).enumerate() {
                let size = match (size, &other) {
                    (Some(size), _) => size,
                    (_, Some(other)) => other.len(),
                    _ => continue,
                };
                paint_offsets[index] = offset;
                offset += size;
                chunks.push((index, other));
            }
        }

        // Place the paints, whose sizes do not depend on the offsets, and then their subtables.
        let mut positions = BTreeMap::new();
        let mut subtables = vec![];
        for (original, paint) in self.paints.iter() {
            positions.insert(*original, offset);
            let mut tape = std::io::Cursor::new(vec![]);
            paint.write_given(&mut tape, u24(0), |_| Ok(u24(0)))?;
            offset += tape.into_inner().len();
            subtables.extend(paint.subtable()?);
        }
        let (subtable_offsets, subtables) = crate::offset::arrange(offset, subtables);
        let mut subtable_offsets = subtable_offsets.into_iter();
        let (glyph_paint_offset, layer_paint_offset) = match self.header {
            Header::Version1(ref header) => (header.glyph_paint_offset, header.layer_paint_offset),
            _ => (0, 0),
        };
        let locate = |original: u32| -> Result<usize> {
            match positions.get(&original) {
                Some(value) => Ok(*value),
                _ => raise!("found a malformed paint in the color-glyphs table"),
            }
        };

        tape.give(&(version1 as u16))?;
        tape.give(&crate::offset::narrow(self.glyphs.len())?)?;
        tape.give(&crate::offset::widen(glyph_offset)?)?;
        tape.give(&crate::offset::widen(layer_offset)?)?;
        tape.give(&crate::offset::narrow(self.layers.len())?)?;
        if version1 {
            for value in paint_offsets {
                tape.give(&crate::offset::widen(value)?)?;
            }
        }
        tape.give(&*self.glyphs)?;
        tape.give(&*self.layers)?;
        for (index, other) in chunks {
            match (index, other) {
                (0, _) => {
                    let records = &self.glyph_paints.as_ref().map(|value| &value.records);
                    let records = records.map(|value| &value[..]).unwrap_or_default();
                    tape.give(&crate::offset::widen(records.len())?)?;
                    for record in records {
                        let position = locate(glyph_paint_offset + record.paint_offset)?;
                        tape.give(&record.glyph_id)?;
                        tape.give(&crate::offset::widen(position - paint_offsets[0])?)?;
                    }
                }
                (1, _) => {
                    let offsets = &self.layer_paints.as_ref().map(|value| &value.offsets);
                    let offsets = offsets.map(|value| &value[..]).unwrap_or_default();
                    tape.give(&crate::offset::widen(offsets.len())?)?;
                    for original in offsets {
                        let position = locate(layer_paint_offset + original)?;
                        tape.give(&crate::offset::widen(position - paint_offsets[1])?)?;
                    }
                }
                (_, Some(other)) => tape.give_bytes(&other)?,
                _ => {}
            }
        }
        for (original, paint) in self.paints.iter() {
            let position = positions[original];
            let subtable = match paint.subtable()? {
                Some(_) => match subtable_offsets.next().map(|value| value - position) {
                    Some(value) if value <= 0xFFFFFF => u24(value as u32),
                    _ => raise!("found too large an offset"),
                },
                _ => u24(0),
            };
            paint.write_given(tape, subtable, |offset| {
                let other = locate(original + u32::from(offset))?;
                match u32::try_from(other - position) {
                    Ok(value) if value <= 0xFFFFFF => Ok(u24(value)),
                    _ => raise!("found too large an offset"),
                }
            })?;
        }
        for subtable in subtables {
            tape.give_bytes(&subtable)?;
        }
        Ok(())
    }
}

impl crate::value::Read for Header {
    fn read<T: crate::tape::Read>(tape: &mut T) -> Result<Self> {
        Ok(match tape.peek::<u16>()? {
            0 => Self::Version0(tape.take()?),
            1 => Self::Version1(tape.take()?),
            value => raise!("found an unknown version of the color-glyphs table ({value})"),
        })
    }
}
