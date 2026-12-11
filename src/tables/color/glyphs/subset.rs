use std::collections::{BTreeMap, BTreeSet};

use truetype::glyph::{Mapping, Remap};

use crate::tables::color::glyphs::{Header, Table, clip, layer, paint};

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
