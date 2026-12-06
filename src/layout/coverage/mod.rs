//! The glyph coverage.

pub mod range;

#[cfg(test)]
mod tests;

use truetype::GlyphID;
use truetype::glyph::{Mapping, Remap};

use crate::Result;
use crate::layout::mapping::count;

/// A glyph coverage.
#[derive(Clone, Debug)]
pub enum Record {
    /// Format 1.
    Format1(Format1),
    /// Format 2.
    Format2(Format2),
}

table! {
    /// A glyph coverage in format 1.
    pub struct Format1 { // CoverageFormat1
        format: u16,             // coverageFormat
        glyph_count: u16,        // glyphCount
        #[count(glyph_count)]
        glyph_ids: Vec<GlyphID>, // glyphArray
    }
}

table! {
    /// A glyph coverage in format 2.
    pub struct Format2 { // CoverageFormat2
        format: u16,                // coverageFormat
        range_count: u16,           // rangeCount
        #[count(range_count)]
        ranges: Vec<range::Record>, // rangeRecords
    }
}

impl Record {
    /// Create an instance given glyphs in increasing order, in the more compact format.
    pub fn from_glyph_ids(glyph_ids: &[GlyphID]) -> Self {
        let mut ranges: Vec<range::Record> = vec![];
        for (index, glyph_id) in glyph_ids.iter().copied().enumerate() {
            match ranges.last_mut() {
                Some(record) if record.end_glyph_id.checked_add(1) == Some(glyph_id) => {
                    record.end_glyph_id = glyph_id;
                }
                _ => ranges.push(range::Record {
                    start_glyph_id: glyph_id,
                    end_glyph_id: glyph_id,
                    index: count(index),
                }),
            }
        }
        if 6 * ranges.len() < 2 * glyph_ids.len() {
            Record::Format2(Format2 {
                format: 2,
                range_count: count(ranges.len()),
                ranges,
            })
        } else {
            Record::Format1(Format1 {
                format: 1,
                glyph_count: count(glyph_ids.len()),
                glyph_ids: glyph_ids.to_vec(),
            })
        }
    }

    /// Return the coverage index of a glyph.
    pub fn get(&self, glyph_id: GlyphID) -> Option<u16> {
        match self {
            Record::Format1(value) => value
                .glyph_ids
                .binary_search(&glyph_id)
                .ok()
                .and_then(|index| u16::try_from(index).ok()),
            Record::Format2(value) => {
                let index = value
                    .ranges
                    .partition_point(|record| record.end_glyph_id < glyph_id);
                match value.ranges.get(index) {
                    Some(record) if record.start_glyph_id <= glyph_id => {
                        record.index.checked_add(glyph_id - record.start_glyph_id)
                    }
                    _ => None,
                }
            }
        }
    }

    /// Return the glyphs along with their coverage indices.
    pub fn iter(&self) -> impl Iterator<Item = (GlyphID, u16)> + '_ {
        let (one, two) = match self {
            Record::Format1(value) => (Some(value.glyph_ids.iter().copied().zip(0..)), None),
            Record::Format2(value) => (
                None,
                Some(value.ranges.iter().flat_map(|&record| {
                    (record.start_glyph_id..=record.end_glyph_id).filter_map(move |glyph_id| {
                        record
                            .index
                            .checked_add(glyph_id - record.start_glyph_id)
                            .map(|index| (glyph_id, index))
                    })
                })),
            ),
        };
        one.into_iter().flatten().chain(two.into_iter().flatten())
    }
}

impl Record {
    // Remap the glyphs and return the original coverage indices of the glyphs kept, in order.
    pub(crate) fn remap_indices(&mut self, mapping: &Mapping) -> Vec<usize> {
        let (glyph_ids, indices): (Vec<_>, Vec<_>) = self
            .iter()
            .filter_map(|(glyph_id, index)| {
                mapping
                    .get(glyph_id)
                    .map(|glyph_id| (glyph_id, index as usize))
            })
            .unzip();
        *self = Self::from_glyph_ids(&glyph_ids);
        indices
    }
}

impl Default for Record {
    #[inline]
    fn default() -> Self {
        Record::Format1(Format1::default())
    }
}

impl crate::value::Read for Record {
    fn read<T: crate::tape::Read>(tape: &mut T) -> Result<Self> {
        Ok(match tape.peek::<u16>()? {
            1 => Record::Format1(tape.take()?),
            2 => Record::Format2(tape.take()?),
            value => raise!("found an unknown format of the glyph coverage ({value})"),
        })
    }
}

impl crate::value::Write for Record {
    fn write<T: crate::tape::Write>(&self, tape: &mut T) -> Result<()> {
        match self {
            Record::Format1(value) => tape.give(value),
            Record::Format2(value) => tape.give(value),
        }
    }
}

impl Remap for Record {
    #[inline]
    fn remap(&mut self, mapping: &Mapping) -> bool {
        !self.remap_indices(mapping).is_empty()
    }
}

graph! { Record }
