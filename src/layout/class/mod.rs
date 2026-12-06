//! The glyph class.

pub mod range;

#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet};

use truetype::GlyphID;
use truetype::glyph::{Mapping, Remap};

use crate::Result;
use crate::layout::mapping::count;

/// A glyph class.
#[derive(Clone, Debug)]
pub enum Record {
    /// Format 1.
    Format1(Format1),
    /// Format 2.
    Format2(Format2),
}

table! {
    /// A glyph class in format 1.
    pub struct Format1 { // ClassDefFormat1
        format: u16,             // classFormat
        start_glyph_id: GlyphID, // startGlyphID
        glyph_count: u16,        // glyphCount
        #[count(glyph_count)]
        indices: Vec<u16>,       // classValueArray
    }
}

table! {
    /// A glyph class in format 2.
    pub struct Format2 { // ClassDefFormat2
        format: u16,                // classFormat
        range_count: u16,           // classRangeCount
        #[count(range_count)]
        ranges: Vec<range::Record>, // classRangeRecords
    }
}

// A mapping from original classes to new ones.
pub(crate) type Classes = BTreeMap<u16, u16>;

impl Record {
    /// Create an instance given glyphs in increasing order with their classes other than zero,
    /// in the more compact format.
    pub fn from_classes<T: IntoIterator<Item = (GlyphID, u16)>>(classes: T) -> Self {
        let mut ranges: Vec<range::Record> = vec![];
        for (glyph_id, index) in classes {
            match ranges.last_mut() {
                Some(record)
                    if record.index == index
                        && record.end_glyph_id.checked_add(1) == Some(glyph_id) =>
                {
                    record.end_glyph_id = glyph_id;
                }
                _ => ranges.push(range::Record {
                    start_glyph_id: glyph_id,
                    end_glyph_id: glyph_id,
                    index,
                }),
            }
        }
        Self::from_ranges(ranges)
    }

    /// Return the class of a glyph.
    ///
    /// Glyphs that are not assigned explicitly belong to class zero.
    pub fn get(&self, glyph_id: GlyphID) -> u16 {
        match self {
            Record::Format1(value) => glyph_id
                .checked_sub(value.start_glyph_id)
                .and_then(|index| value.indices.get(index as usize))
                .copied()
                .unwrap_or(0),
            Record::Format2(value) => {
                let index = value
                    .ranges
                    .partition_point(|record| record.end_glyph_id < glyph_id);
                match value.ranges.get(index) {
                    Some(record) if record.start_glyph_id <= glyph_id => record.index,
                    _ => 0,
                }
            }
        }
    }

    /// Return the glyphs that are assigned explicitly along with their classes.
    ///
    /// All other glyphs belong to class zero.
    pub fn iter(&self) -> impl Iterator<Item = (GlyphID, u16)> + '_ {
        let (one, two) = match self {
            Record::Format1(value) => (
                Some((value.start_glyph_id..=GlyphID::MAX).zip(value.indices.iter().copied())),
                None,
            ),
            Record::Format2(value) => (
                None,
                Some(value.ranges.iter().flat_map(|&record| {
                    (record.start_glyph_id..=record.end_glyph_id)
                        .map(move |glyph_id| (glyph_id, record.index))
                })),
            ),
        };
        one.into_iter().flatten().chain(two.into_iter().flatten())
    }
}

impl Record {
    // Create an instance given ranges in increasing order, in the more compact format.
    fn from_ranges(ranges: Vec<range::Record>) -> Self {
        let (start, span) = match (ranges.first(), ranges.last()) {
            (Some(first), Some(last)) => (
                first.start_glyph_id,
                (last.end_glyph_id - first.start_glyph_id) as usize + 1,
            ),
            _ => (0, 0),
        };
        if 2 + 2 * span <= 6 * ranges.len() {
            let mut indices = vec![0; span];
            for record in ranges {
                let range = (record.start_glyph_id - start) as usize
                    ..=(record.end_glyph_id - start) as usize;
                indices[range].fill(record.index);
            }
            Record::Format1(Format1 {
                format: 1,
                start_glyph_id: start,
                glyph_count: count(span),
                indices,
            })
        } else {
            Record::Format2(Format2 {
                format: 2,
                range_count: count(ranges.len()),
                ranges,
            })
        }
    }
}

impl Record {
    // Return the classes of the given glyphs, class zero included, numbered anew consecutively
    // in their order, as a mapping from the original classes to the new ones.
    pub(crate) fn renumber<T: IntoIterator<Item = GlyphID>>(&self, glyph_ids: T) -> Classes {
        let classes = glyph_ids
            .into_iter()
            .map(|glyph_id| self.get(glyph_id))
            .chain([0])
            .collect::<BTreeSet<_>>();
        classes.into_iter().zip(0..).collect()
    }

    // Remap the glyphs and the classes, with the glyphs of the classes that are dropped moved to
    // class zero.
    pub(crate) fn remap_classes<F>(&mut self, mapping: &Mapping, class: F)
    where
        F: Fn(u16) -> Option<u16>,
    {
        // The glyphs not kept can be in any class, and hence ranges extend over them, joining
        // the kept glyphs of the same class that follow one another.
        let mut ranges: Vec<range::Record> = vec![];
        let mut previous = 0;
        for (glyph_id, other_glyph_id) in mapping.iter() {
            let index = class(self.get(glyph_id)).unwrap_or(0);
            if index != 0 {
                match ranges.last_mut() {
                    Some(record) if previous == index && record.index == index => {
                        record.end_glyph_id = other_glyph_id;
                    }
                    _ => ranges.push(range::Record {
                        start_glyph_id: other_glyph_id,
                        end_glyph_id: other_glyph_id,
                        index,
                    }),
                }
            }
            previous = index;
        }
        *self = Self::from_ranges(ranges);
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
            value => raise!("found an unknown format of the glyph class ({value})"),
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
        self.remap_classes(mapping, Some);
        true
    }
}

graph! { Record }
