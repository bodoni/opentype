//! The glyph class.

pub mod range;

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
    @write
    /// A glyph class in format 1.
    pub Format1 { // ClassDefFormat1
        format         (u16    ), // classFormat
        start_glyph_id (GlyphID), // startGlyphID
        glyph_count    (u16    ), // glyphCount

        indices (Vec<u16>) |this, tape| { // classValueArray
            tape.take_given(this.glyph_count as usize)
        },
    }
}

table! {
    @write
    /// A glyph class in format 2.
    pub Format2 { // ClassDefFormat2
        format      (u16), // classFormat
        range_count (u16), // classRangeCount

        ranges (Vec<range::Record>) |this, tape| { // classRangeRecords
            tape.take_given(this.range_count as usize)
        },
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

#[cfg(test)]
mod tests {
    use super::{Format1, Format2, Record, range};

    #[test]
    fn format1() {
        let class = Record::Format1(Format1 {
            format: 1,
            start_glyph_id: 3,
            glyph_count: 3,
            indices: vec![2, 0, 1],
        });
        assert_eq!(class.iter().collect::<Vec<_>>(), [(3, 2), (4, 0), (5, 1)]);
        assert_eq!(class.get(2), 0);
        assert_eq!(class.get(3), 2);
        assert_eq!(class.get(5), 1);
        assert_eq!(class.get(6), 0);

        let class = Record::Format1(Format1 {
            format: 1,
            start_glyph_id: 0xffff,
            glyph_count: 2,
            indices: vec![1, 2],
        });
        assert_eq!(class.iter().collect::<Vec<_>>(), [(0xffff, 1)]);
    }

    #[test]
    fn format2() {
        let class = Record::Format2(Format2 {
            format: 2,
            range_count: 2,
            ranges: vec![
                range::Record {
                    start_glyph_id: 3,
                    end_glyph_id: 4,
                    index: 2,
                },
                range::Record {
                    start_glyph_id: 8,
                    end_glyph_id: 8,
                    index: 1,
                },
            ],
        });
        assert_eq!(class.iter().collect::<Vec<_>>(), [(3, 2), (4, 2), (8, 1)]);
        assert_eq!(class.get(2), 0);
        assert_eq!(class.get(4), 2);
        assert_eq!(class.get(5), 0);
        assert_eq!(class.get(8), 1);
        assert_eq!(class.get(9), 0);
        for (glyph_id, index) in class.iter() {
            assert_eq!(class.get(glyph_id), index);
        }
    }
}
