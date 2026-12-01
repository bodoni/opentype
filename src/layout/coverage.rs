//! The glyph coverage.

use truetype::GlyphID;

use crate::Result;

/// A coverage.
#[derive(Clone, Debug)]
pub enum Coverage {
    /// Format 1.
    Format1(Coverage1),
    /// Format 2.
    Format2(Coverage2),
}

table! {
    /// A coverage in format 1.
    pub Coverage1 { // CoverageFormat1
        format      (u16), // coverageFormat
        glyph_count (u16), // glyphCount

        glyph_ids (Vec<GlyphID>) |this, tape| { // glyphArray
            tape.take_given(this.glyph_count as usize)
        },
    }
}

table! {
    /// A coverage in format 2.
    pub Coverage2 { // CoverageFormat2
        format       (u16), // coverageFormat
        record_count (u16), // rangeCount

        records (Vec<Record>) |this, tape| { // rangeRecords
            tape.take_given(this.record_count as usize)
        },
    }
}

table! {
    /// A coverage record.
    #[derive(Copy)]
    pub Record { // RangeRecord
        start_glyph_id (GlyphID), // startGlyphID
        end_glyph_id   (GlyphID), // endGlyphID
        index          (u16    ), // startCoverageIndex
    }
}

impl Coverage {
    /// Return the coverage index of a glyph.
    pub fn get(&self, glyph_id: GlyphID) -> Option<u16> {
        match self {
            Coverage::Format1(value) => value
                .glyph_ids
                .binary_search(&glyph_id)
                .ok()
                .and_then(|index| u16::try_from(index).ok()),
            Coverage::Format2(value) => {
                let index = value
                    .records
                    .partition_point(|record| record.end_glyph_id < glyph_id);
                match value.records.get(index) {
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
            Coverage::Format1(value) => (Some(value.glyph_ids.iter().copied().zip(0..)), None),
            Coverage::Format2(value) => (
                None,
                Some(value.records.iter().flat_map(|&record| {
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

impl Default for Coverage {
    #[inline]
    fn default() -> Self {
        Coverage::Format1(Coverage1::default())
    }
}

impl crate::value::Read for Coverage {
    fn read<T: crate::tape::Read>(tape: &mut T) -> Result<Self> {
        Ok(match tape.peek::<u16>()? {
            1 => Coverage::Format1(tape.take()?),
            2 => Coverage::Format2(tape.take()?),
            value => raise!("found an unknown format of the glyph coverage ({value})"),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{Coverage, Coverage1, Coverage2, Record};

    #[test]
    fn format1() {
        let coverage = Coverage::Format1(Coverage1 {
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
        let coverage = Coverage::Format2(Coverage2 {
            format: 2,
            record_count: 3,
            records: vec![
                Record {
                    start_glyph_id: 3,
                    end_glyph_id: 5,
                    index: 0,
                },
                Record {
                    start_glyph_id: 8,
                    end_glyph_id: 8,
                    index: 3,
                },
                Record {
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
