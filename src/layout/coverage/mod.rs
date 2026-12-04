//! The glyph coverage.

pub mod range;

use truetype::GlyphID;

use crate::Result;

/// A glyph coverage.
#[derive(Clone, Debug)]
pub enum Record {
    /// Format 1.
    Format1(Format1),
    /// Format 2.
    Format2(Format2),
}

table! {
    @write
    /// A glyph coverage in format 1.
    pub Format1 { // CoverageFormat1
        format      (u16), // coverageFormat
        glyph_count (u16), // glyphCount

        glyph_ids (Vec<GlyphID>) |this, tape| { // glyphArray
            tape.take_given(this.glyph_count as usize)
        },
    }
}

table! {
    @write
    /// A glyph coverage in format 2.
    pub Format2 { // CoverageFormat2
        format      (u16), // coverageFormat
        range_count (u16), // rangeCount

        ranges (Vec<range::Record>) |this, tape| { // rangeRecords
            tape.take_given(this.range_count as usize)
        },
    }
}

impl Record {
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

#[cfg(test)]
mod tests {
    use super::{Format1, Format2, Record, range};

    #[test]
    fn format1() {
        let coverage = Record::Format1(Format1 {
            format: 1,
            glyph_count: 3,
            glyph_ids: vec![3, 5, 8],
        });
        assert_eq!(
            coverage.iter().collect::<Vec<_>>(),
            [(3, 0), (5, 1), (8, 2)],
        );
        assert_eq!(coverage.get(2), None);
        assert_eq!(coverage.get(3), Some(0));
        assert_eq!(coverage.get(4), None);
        assert_eq!(coverage.get(8), Some(2));
        assert_eq!(coverage.get(9), None);
    }

    #[test]
    fn format2() {
        let coverage = Record::Format2(Format2 {
            format: 2,
            range_count: 3,
            ranges: vec![
                range::Record {
                    start_glyph_id: 3,
                    end_glyph_id: 5,
                    index: 0,
                },
                range::Record {
                    start_glyph_id: 8,
                    end_glyph_id: 8,
                    index: 3,
                },
                range::Record {
                    start_glyph_id: 0xfffe,
                    end_glyph_id: 0xffff,
                    index: 4,
                },
            ],
        });
        assert_eq!(
            coverage.iter().collect::<Vec<_>>(),
            [(3, 0), (4, 1), (5, 2), (8, 3), (0xfffe, 4), (0xffff, 5)],
        );
        assert_eq!(coverage.get(2), None);
        assert_eq!(coverage.get(3), Some(0));
        assert_eq!(coverage.get(5), Some(2));
        assert_eq!(coverage.get(6), None);
        assert_eq!(coverage.get(8), Some(3));
        assert_eq!(coverage.get(9), None);
        assert_eq!(coverage.get(0xffff), Some(5));
        for (glyph_id, index) in coverage.iter() {
            assert_eq!(coverage.get(glyph_id), Some(index));
        }
    }
}
