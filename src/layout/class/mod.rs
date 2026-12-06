//! The glyph class.

pub mod range;

#[cfg(test)]
mod tests;

use truetype::GlyphID;

use crate::Result;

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

impl Record {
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

graph! { Record }
