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

use truetype::GlyphID;
use truetype::glyph::{Mapping, Remap};

use crate::Result;
use crate::graph::{Graph, Index, Size};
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
    @read
    /// The header of a color-glyphs table of version 0.
    #[derive(Copy)]
    pub struct Header0 {
        version: u16 = 0,  // version
        glyph_count: u16,  // numBaseGlyphRecords
        glyph_offset: u32, // baseGlyphRecordsOffset
        layer_offset: u32, // layerRecordsOffset
        layer_count: u16,  // numLayerRecords
    }
}

table! {
    @read
    /// The header of a color-glyphs table of version 1.
    #[derive(Copy)]
    pub struct Header1 {
        version: u16 = 1,        // version
        glyph_count: u16,        // numBaseGlyphRecords
        glyph_offset: u32,       // baseGlyphRecordsOffset
        layer_offset: u32,       // layerRecordsOffset
        layer_count: u16,        // numLayerRecords
        glyph_paint_offset: u32, // baseGlyphListOffset
        layer_paint_offset: u32, // layerListOffset
        clip_offset: u32,        // clipListOffset
        map_offset: u32,         // varIndexMapOffset
        variation_offset: u32,   // itemVariationStoreOffset
    }
}

// Paints being written, which are keyed by their offsets in the original table.
struct Paints<'l> {
    records: &'l BTreeMap<u32, paint::Record>,
    indices: BTreeMap<u32, Index>,
    visiting: BTreeSet<u32>,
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

impl Remap for Table {
    fn remap(&mut self, mapping: &Mapping) -> bool {
        // The base glyphs, glyph paints, and clips of dropped glyphs are dropped, and the layers
        // of the base glyphs kept are kept, those shared once. The glyphs referred to by layers
        // and paints are renumbered, with dropped ones, which no glyph kept reaches if the
        // glyphs kept are closed, replaced with glyph zero.
        let glyph_id = |value| mapping.get(value).unwrap_or(0);
        let layers = std::mem::take(&mut self.layers);
        let mut starts = BTreeMap::new();
        self.glyphs.retain_mut(|record| {
            let Some(value) = mapping.get(record.glyph_id) else {
                return false;
            };
            record.glyph_id = value;
            let range = (record.layer_index, record.layer_count);
            record.layer_index =
                *starts.entry(range).or_insert_with(|| {
                    let start = self.layers.len();
                    let range = record.layer_index as usize
                        ..(record.layer_index as usize)
                            .saturating_add(record.layer_count as usize)
                            .min(layers.len());
                    self.layers
                        .extend(layers.get(range).into_iter().flatten().map(|layer| {
                            layer::Record {
                                glyph_id: glyph_id(layer.glyph_id),
                                ..*layer
                            }
                        }));
                    start as u16
                });
            true
        });
        if let Some(records) = self.glyph_paints.as_mut() {
            records
                .records
                .retain_mut(|record| match mapping.get(record.glyph_id) {
                    Some(value) => {
                        record.glyph_id = value;
                        true
                    }
                    _ => false,
                });
            records.record_count = records.records.len() as u32;
        }
        for paint in self.paints.values_mut() {
            match paint {
                paint::Record::Glyph(value) => value.glyph_id = glyph_id(value.glyph_id),
                paint::Record::GlyphReference(value) => value.glyph_id = glyph_id(value.glyph_id),
                _ => {}
            }
        }
        self.prune_layers();
        if let Some(clips) = self.clips.as_mut() {
            // Consecutive glyphs kept with the same clip box share a range, extending over the
            // glyphs not kept.
            let records = std::mem::take(&mut clips.records);
            let find = |glyph_id| {
                let index = records.partition_point(|record| record.end_glyph_id < glyph_id);
                records
                    .get(index)
                    .filter(|record| record.start_glyph_id <= glyph_id)
                    .map(|_| index)
            };
            let mut previous = None;
            for (glyph_id, other_glyph_id) in mapping.iter() {
                let index = find(glyph_id);
                match (index, clips.records.last_mut()) {
                    (Some(index), Some(record)) if previous == Some(index) => {
                        record.end_glyph_id = other_glyph_id;
                    }
                    (Some(index), _) => clips.records.push(clip::Record {
                        start_glyph_id: other_glyph_id,
                        end_glyph_id: other_glyph_id,
                        clip_box: records[index].clip_box,
                    }),
                    _ => {}
                }
                previous = index;
            }
            clips.record_count = clips.records.len() as u32;
            if clips.records.is_empty() {
                self.clips = None;
            }
        }
        true
    }
}

impl Table {
    // Keep only the layers referred to by the paints reachable from the glyph paints, those
    // shared or overlapping once, and renumber the references to them. The paints reachable only
    // from the other layers are then no longer written.
    fn prune_layers(&mut self) {
        let Header::Version1(ref header) = self.header else {
            return;
        };
        let Some(layers) = self.layer_paints.as_mut() else {
            return;
        };
        let mut ranges = BTreeSet::new();
        let mut offsets = self
            .glyph_paints
            .iter()
            .flat_map(|value| value.records.iter())
            .filter_map(|record| header.glyph_paint_offset.checked_add(record.paint_offset))
            .collect::<Vec<_>>();
        let mut seen = BTreeSet::new();
        while let Some(offset) = offsets.pop() {
            if !seen.insert(offset) {
                continue;
            }
            let Some(paint) = self.paints.get(&offset) else {
                continue;
            };
            if let paint::Record::LayerReference(value) = paint {
                let start = value.layer_index as usize;
                let end = start
                    .saturating_add(value.layer_count as usize)
                    .min(layers.offsets.len());
                if start < end {
                    ranges.insert((start, end));
                    offsets.extend(
                        layers.offsets[start..end]
                            .iter()
                            .filter_map(|other| header.layer_paint_offset.checked_add(*other)),
                    );
                }
            }
            offsets.extend(
                paint
                    .paint_offsets()
                    .into_iter()
                    .flatten()
                    .filter_map(|other| offset.checked_add(other)),
            );
        }
        // Overlapping ranges are merged into blocks, each of which is kept once.
        let mut blocks: Vec<(usize, usize, usize)> = vec![];
        let mut values = vec![];
        for (start, end) in ranges {
            match blocks.last_mut() {
                Some((_, block_end, _)) if start <= *block_end => {
                    if end > *block_end {
                        values.extend_from_slice(&layers.offsets[*block_end..end]);
                        *block_end = end;
                    }
                }
                _ => {
                    blocks.push((start, end, values.len()));
                    values.extend_from_slice(&layers.offsets[start..end]);
                }
            }
        }
        if values.is_empty() {
            self.layer_paints = None;
        } else {
            layers.offsets = values;
            layers.offset_count = layers.offsets.len() as u32;
        }
        for offset in seen {
            if let Some(paint::Record::LayerReference(value)) = self.paints.get_mut(&offset) {
                let index = value.layer_index as usize;
                if let Some((start, _, other)) = blocks
                    .iter()
                    .find(|(start, end, _)| *start <= index && index < *end)
                {
                    value.layer_index = (other + index - start) as u32;
                }
            }
        }
    }
}

impl crate::graph::Read for Table {
    fn read<T: crate::tape::Read>(tape: &mut T, position: u64, _: ()) -> Result<Self> {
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
        let glyphs = tape.jump_take_given(position, glyph_offset, glyph_count as usize)?;
        let layers = tape.jump_take_given(position, layer_offset, layer_count as usize)?;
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
        table.glyph_paints = tape.jump_take_maybe(position, header.glyph_paint_offset)?;
        table.layer_paints = tape.jump_take_maybe(position, header.layer_paint_offset)?;
        table.clips = tape.jump_take_maybe(position, header.clip_offset)?;
        table.map = tape.jump_take_maybe(position, header.map_offset)?;
        table.variations = tape.jump_take_maybe(position, header.variation_offset)?;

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

impl crate::graph::Write for Table {
    fn write(&self, graph: &mut Graph, _: ()) -> Result<()> {
        // The counts and the offsets are computed. The paints are written once each, keyed by
        // their offsets in the original table, and so are identical color lines and
        // transformations.
        graph.give(&(matches!(self.header, Header::Version1(_)) as u16))?;
        graph.give(&count::<u16>(self.glyphs.len())?)?;
        array(graph, &self.glyphs)?;
        array(graph, &self.layers)?;
        graph.give(&count::<u16>(self.layers.len())?)?;
        let header = match self.header {
            Header::Version1(ref header) => header,
            _ => return Ok(()),
        };
        let mut paints = Paints {
            records: &self.paints,
            indices: BTreeMap::new(),
            visiting: BTreeSet::new(),
        };
        match self.glyph_paints {
            Some(ref value) => {
                graph.open();
                graph.give(&count::<u32>(value.records.len())?)?;
                for record in value.records.iter() {
                    graph.give(&record.glyph_id)?;
                    let offset = header.glyph_paint_offset.checked_add(record.paint_offset);
                    let index = paints.write(graph, offset)?;
                    graph.link(Size::Four, index)?;
                }
                let index = graph.close()?;
                graph.link(Size::Four, index)?;
            }
            _ => graph.give(&0u32)?,
        }
        match self.layer_paints {
            Some(ref value) => {
                graph.open();
                graph.give(&count::<u32>(value.offsets.len())?)?;
                for offset in value.offsets.iter() {
                    let offset = header.layer_paint_offset.checked_add(*offset);
                    let index = paints.write(graph, offset)?;
                    graph.link(Size::Four, index)?;
                }
                let index = graph.close()?;
                graph.link(Size::Four, index)?;
            }
            _ => graph.give(&0u32)?,
        }
        object(graph, self.clips.as_ref())?;
        object(graph, self.map.as_ref())?;
        object(graph, self.variations.as_ref())
    }
}

impl crate::value::Read for Table {
    #[inline]
    fn read<T: crate::tape::Read>(tape: &mut T) -> Result<Self> {
        let position = tape.position()?;
        crate::graph::Read::read(tape, position, ())
    }
}

impl crate::value::Write for Table {
    #[inline]
    fn write<T: crate::tape::Write>(&self, tape: &mut T) -> Result<()> {
        tape.give_bytes(&crate::graph::Write::to_bytes(self, ())?)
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

impl Paints<'_> {
    // Write a paint, together with the paints it refers to, as an object of its own, unless it has
    // been written already, and return the index of the object. A paint referring to itself,
    // directly or not, cannot be written.
    fn write(&mut self, graph: &mut Graph, offset: Option<u32>) -> Result<Index> {
        let (offset, record) = match offset.and_then(|offset| self.records.get_key_value(&offset)) {
            Some((offset, record)) => (*offset, record),
            _ => raise!("found a malformed paint in the color-glyphs table"),
        };
        if let Some(index) = self.indices.get(&offset) {
            return Ok(*index);
        }
        if !self.visiting.insert(offset) {
            raise!("found a cycle of paints in the color-glyphs table");
        }
        let mut indices = [None; 2];
        for (index, other) in indices.iter_mut().zip(record.paint_offsets()) {
            if let Some(other) = other {
                *index = Some(self.write(graph, offset.checked_add(other))?);
            }
        }
        graph.open();
        record.write_given(graph, indices)?;
        let index = graph.close()?;
        self.visiting.remove(&offset);
        self.indices.insert(offset, index);
        Ok(index)
    }
}

// Write an array as an object of its own referred to via a 32-bit offset, which is null if the
// array is empty.
fn array<T: crate::graph::Write>(graph: &mut Graph, values: &[T]) -> Result<()> {
    if values.is_empty() {
        return graph.give(&0u32);
    }
    object(graph, Some(values))
}

fn count<T: TryFrom<usize>>(value: usize) -> Result<T> {
    match T::try_from(value) {
        Ok(value) => Ok(value),
        _ => raise!("found too many records in the color-glyphs table"),
    }
}

// Write a value as an object of its own referred to via a 32-bit offset, which is null if there
// is no value.
fn object<T: crate::graph::Write + ?Sized>(graph: &mut Graph, value: Option<&T>) -> Result<()> {
    match value {
        Some(value) => {
            graph.open();
            graph.put(value)?;
            let index = graph.close()?;
            graph.link(Size::Four, index)
        }
        _ => graph.give(&0u32),
    }
}
