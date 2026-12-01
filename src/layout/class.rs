//! The glyph class.

use truetype::GlyphID;

use crate::Result;

/// A class.
#[derive(Clone, Debug)]
pub enum Class {
    /// Format 1.
    Format1(Class1),
    /// Format 2.
    Format2(Class2),
}

table! {
    /// A class in format 1.
    pub Class1 { // ClassDefFormat1
        format         (u16    ), // classFormat
        start_glyph_id (GlyphID), // startGlyphID
        glyph_count    (u16    ), // glyphCount

        indices (Vec<u16>) |this, tape| { // classValueArray
            tape.take_given(this.glyph_count as usize)
        },
    }
}

table! {
    /// A class in format 2.
    pub Class2 { // ClassDefFormat2
        format       (u16), // classFormat
        record_count (u16), // classRangeCount

        records (Vec<Record>) |this, tape| { // classRangeRecords
            tape.take_given(this.record_count as usize)
        },
    }
}

table! {
    /// A class record.
    #[derive(Copy)]
    pub Record { // ClassRangeRecord
        start_glyph_id (GlyphID), // startGlyphID
        end_glyph_id   (GlyphID), // endGlyphID
        index          (u16    ), // class
    }
}

impl Class {
    /// Return the class of a glyph.
    ///
    /// Glyphs that are not assigned explicitly belong to class zero.
    pub fn get(&self, glyph_id: GlyphID) -> u16 {
        match self {
            Class::Format1(value) => glyph_id
                .checked_sub(value.start_glyph_id)
                .and_then(|index| value.indices.get(index as usize))
                .copied()
                .unwrap_or(0),
            Class::Format2(value) => {
                let index = value
                    .records
                    .partition_point(|record| record.end_glyph_id < glyph_id);
                match value.records.get(index) {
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
            Class::Format1(value) => (
                Some((value.start_glyph_id..=GlyphID::MAX).zip(value.indices.iter().copied())),
                None,
            ),
            Class::Format2(value) => (
                None,
                Some(value.records.iter().flat_map(|&record| {
                    (record.start_glyph_id..=record.end_glyph_id)
                        .map(move |glyph_id| (glyph_id, record.index))
                })),
            ),
        };
        one.into_iter().flatten().chain(two.into_iter().flatten())
    }
}

impl Default for Class {
    #[inline]
    fn default() -> Self {
        Class::Format1(Class1::default())
    }
}

impl crate::value::Read for Class {
    fn read<T: crate::tape::Read>(tape: &mut T) -> Result<Self> {
        Ok(match tape.peek::<u16>()? {
            1 => Class::Format1(tape.take()?),
            2 => Class::Format2(tape.take()?),
            value => raise!("found an unknown format of the glyph class ({value})"),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{Class, Class1, Class2, Record};

    #[test]
    fn format1() {
        let class = Class::Format1(Class1 {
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

        let class = Class::Format1(Class1 {
            format: 1,
            start_glyph_id: 0xffff,
            glyph_count: 2,
            indices: vec![1, 2],
        });
        assert_eq!(class.iter().collect::<Vec<_>>(), [(0xffff, 1)]);
    }

    #[test]
    fn format2() {
        let class = Class::Format2(Class2 {
            format: 2,
            record_count: 2,
            records: vec![
                Record {
                    start_glyph_id: 3,
                    end_glyph_id: 4,
                    index: 2,
                },
                Record {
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
