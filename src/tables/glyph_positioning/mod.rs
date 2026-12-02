//! The [glyph positioning][1].
//!
//! [1]: https://learn.microsoft.com/en-us/typography/opentype/spec/gpos

mod element;
pub mod value;

pub use element::*;

use crate::Result;
use crate::layout::{ChainedContext, Class, Context, Coverage, Directory};

/// A glyph positioning.
pub type GlyphPositioning = Directory<Type>;

/// A glyph-positioning type.
#[derive(Clone, Debug)]
pub enum Type {
    SingleAdjustment(SingleAdjustment),
    PairAdjustment(PairAdjustment),
    CursiveAttachment(CursiveAttachment),
    MarkToBaseAttachment(MarkToBaseAttachment),
    MarkToLigatureAttachment(MarkToLigatureAttachment),
    MarkToMarkAttachment(MarkToMarkAttachment),
    ContextualPositioning(Context),
    ChainedContextualPositioning(ChainedContext),
    ExtensionPositioning(ExtensionPositioning),
}

/// A single adjustment.
#[derive(Clone, Debug)]
pub enum SingleAdjustment {
    /// Format 1.
    Format1(SingleAdjustment1),
    /// Format 2.
    Format2(SingleAdjustment2),
}

table! {
    @position
    /// A single adjustment in format 1.
    pub SingleAdjustment1 { // SinglePosFormat1
        format          (u16         ), // posFormat
        coverage_offset (u16         ), // coverageOffset
        value_flags     (value::Flags), // valueFormat

        value (value::Record) |this, tape, position| { // valueRecord
            tape.take_given((position, this.value_flags))
        },

        coverage (Coverage) |this, tape, position| {
            jump_take!(tape, position, this.coverage_offset)
        },
    }
}

table! {
    @position
    /// A single adjustment in format 2.
    pub SingleAdjustment2 { // SinglePosFormat2
        format          (u16         ), // posFormat
        coverage_offset (u16         ), // coverageOffset
        value_flags     (value::Flags), // valueFormat
        value_count     (u16         ), // valueCount

        values (Vec<value::Record>) |this, tape, position| { // valueRecords
            (0..this.value_count)
                .map(|_| tape.take_given((position, this.value_flags)))
                .collect()
        },

        coverage (Coverage) |this, tape, position| {
            jump_take!(tape, position, this.coverage_offset)
        },
    }
}

/// A pair adjustment.
#[derive(Clone, Debug)]
pub enum PairAdjustment {
    /// Format 1.
    Format1(PairAdjustment1),
    /// Format 2.
    Format2(PairAdjustment2),
}

table! {
    @position
    /// A pair adjustment in format 1.
    pub PairAdjustment1 { // PairPosFormat1
        format          (u16         ), // posFormat
        coverage_offset (u16         ), // coverageOffset
        value1_flags    (value::Flags), // valueFormat1
        value2_flags    (value::Flags), // valueFormat2
        record_count    (u16         ), // pairSetCount

        record_offsets (Vec<u16>) |this, tape, _| { // pairSetOffsets
            tape.take_given(this.record_count as usize)
        },

        coverage (Coverage) |this, tape, position| {
            jump_take!(tape, position, this.coverage_offset)
        },

        records (Vec<Pair1s>) |this, tape, position| {
            jump_take_given!(
                tape,
                position,
                this.record_count,
                this.record_offsets,
                (this.value1_flags, this.value2_flags)
            )
        },
    }
}

table! {
    @position
    /// A pair adjustment in format 2.
    pub PairAdjustment2 { // PairPosFormat2
        format          (u16         ), // posFormat
        coverage_offset (u16         ), // coverageOffset
        value1_flags    (value::Flags), // valueFormat1
        value2_flags    (value::Flags), // valueFormat2
        class1_offset   (u16         ), // classDef1Offset
        class2_offset   (u16         ), // classDef2Offset
        class1_count    (u16         ), // class1Count
        class2_count    (u16         ), // class2Count

        records (Vec<Pair2s>) |this, tape, position| { // class1Records
            (0..this.class1_count)
                .map(|_| tape.take_given((position, this.class2_count, this.value1_flags, this.value2_flags)))
                .collect()
        },

        coverage (Coverage) |this, tape, position| {
            jump_take!(tape, position, this.coverage_offset)
        },

        class1 (Class) |this, tape, position| {
            jump_take!(tape, position, this.class1_offset)
        },

        class2 (Class) |this, tape, position| {
            jump_take!(tape, position, this.class2_offset)
        },
    }
}

table! {
    @position
    /// A cursive attachment.
    pub CursiveAttachment { // CursivePosFormat1
        format           (u16) = { 1 }, // posFormat
        coverage_offset  (u16), // coverageOffset
        connection_count (u16), // entryExitCount

        connections (Vec<Connection>) |this, tape, position| { // entryExitRecords
            (0..this.connection_count)
                .map(|_| tape.take_given(position))
                .collect()
        },

        coverage (Coverage) |this, tape, position| {
            jump_take!(tape, position, this.coverage_offset)
        },
    }
}

table! {
    @position
    /// A mark-to-base attachment.
    pub MarkToBaseAttachment { // MarkBasePosFormat1
        format               (u16) = { 1 }, // posFormat
        mark_coverage_offset (u16), // markCoverageOffset
        base_coverage_offset (u16), // baseCoverageOffset
        mark_class_count     (u16), // markClassCount
        marks_offset         (u16), // markArrayOffset
        bases_offset         (u16), // baseArrayOffset

        mark_coverage (Coverage) |this, tape, position| {
            jump_take!(tape, position, this.mark_coverage_offset)
        },

        base_coverage (Coverage) |this, tape, position| {
            jump_take!(tape, position, this.base_coverage_offset)
        },

        marks (Mark1s) |this, tape, position| {
            jump_take!(tape, position, this.marks_offset)
        },

        bases (Bases) |this, tape, position| {
            jump_take_given!(tape, position, this.bases_offset, this.mark_class_count)
        },
    }
}

table! {
    @position
    /// A mark-to-ligature attachment.
    pub MarkToLigatureAttachment { // MarkLigPosFormat1
        format                   (u16) = { 1 }, // posFormat
        mark_coverage_offset     (u16), // markCoverageOffset
        ligature_coverage_offset (u16), // ligatureCoverageOffset
        mark_class_count         (u16), // markClassCount
        marks_offset             (u16), // markArrayOffset
        ligatures_offset         (u16), // ligatureArrayOffset

        mark_coverage (Coverage) |this, tape, position| {
            jump_take!(tape, position, this.mark_coverage_offset)
        },

        ligature_coverage (Coverage) |this, tape, position| {
            jump_take!(tape, position, this.ligature_coverage_offset)
        },

        marks (Mark1s) |this, tape, position| {
            jump_take!(tape, position, this.marks_offset)
        },

        ligatures (Ligatures) |this, tape, position| {
            jump_take_given!(tape, position, this.ligatures_offset, this.mark_class_count)
        },
    }
}

table! {
    @position
    /// A mark-to-mark attachment.
    pub MarkToMarkAttachment { // MarkMarkPosFormat1
        format                (u16) = { 1 }, // posFormat
        mark1_coverage_offset (u16), // mark1CoverageOffset
        mark2_coverage_offset (u16), // mark2CoverageOffset
        mark_class_count      (u16), // markClassCount
        mark1s_offset         (u16), // mark1ArrayOffset
        mark2s_offset         (u16), // mark2ArrayOffset

        mark1_coverage (Coverage) |this, tape, position| {
            jump_take!(tape, position, this.mark1_coverage_offset)
        },

        mark2_coverage (Coverage) |this, tape, position| {
            jump_take!(tape, position, this.mark2_coverage_offset)
        },

        mark1s (Mark1s) |this, tape, position| {
            jump_take!(tape, position, this.mark1s_offset)
        },

        mark2s (Mark2s) |this, tape, position| {
            jump_take_given!(tape, position, this.mark2s_offset, this.mark_class_count)
        },
    }
}

/// An extension positioning.
#[derive(Clone, Debug)]
#[rustfmt::skip]
pub struct ExtensionPositioning { // ExtensionPosFormat1
    pub format: u16, // posFormat
    pub r#type: u16, // extensionLookupType
    pub offset: u32, // extensionOffset

    pub table: Box<Type>,
}

impl crate::walue::Read<'static> for Type {
    type Parameter = u16;

    fn read<T: crate::tape::Read>(tape: &mut T, r#type: u16) -> Result<Self> {
        Ok(match r#type {
            1 => Self::SingleAdjustment(tape.take()?),
            2 => Self::PairAdjustment(tape.take()?),
            3 => Self::CursiveAttachment(tape.take()?),
            4 => Self::MarkToBaseAttachment(tape.take()?),
            5 => Self::MarkToLigatureAttachment(tape.take()?),
            6 => Self::MarkToMarkAttachment(tape.take()?),
            7 => Self::ContextualPositioning(tape.take()?),
            8 => Self::ChainedContextualPositioning(tape.take()?),
            9 => Self::ExtensionPositioning(tape.take()?),
            value => raise!("found an unknown type of glyph positioning ({value})"),
        })
    }
}

impl crate::value::Read for SingleAdjustment {
    fn read<T: crate::tape::Read>(tape: &mut T) -> Result<Self> {
        Ok(match tape.peek::<u16>()? {
            1 => Self::Format1(tape.take()?),
            2 => Self::Format2(tape.take()?),
            value => raise!("found an unknown format of the single adjustment ({value})"),
        })
    }
}

impl crate::value::Read for PairAdjustment {
    fn read<T: crate::tape::Read>(tape: &mut T) -> Result<Self> {
        Ok(match tape.peek::<u16>()? {
            1 => Self::Format1(tape.take()?),
            2 => Self::Format2(tape.take()?),
            value => raise!("found an unknown format of the pair adjustment ({value})"),
        })
    }
}

impl crate::value::Read for ExtensionPositioning {
    fn read<T: crate::tape::Read>(tape: &mut T) -> Result<Self> {
        let position = tape.position()?;
        let format = tape.take()?;
        if format != 1 {
            raise!("found an unknown format of the extension positioning ({format})");
        }
        let r#type = tape.take()?;
        if r#type == 9 {
            raise!("found a malformed extension positioning");
        }
        let offset = tape.take()?;
        let table = jump_take_given!(@unwrap tape, position, offset, r#type);
        Ok(Self {
            format,
            r#type,
            offset,
            table: Box::new(table),
        })
    }
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use super::{SingleAdjustment, Type};
    use crate::layout::Coverage;
    use crate::walue::Read;

    macro_rules! ok(($result:expr) => ($result.unwrap()));

    #[test]
    fn extension_positioning() {
        #[rustfmt::skip]
        let data: &[u8] = &[
            0xff, 0xff, // padding
            0, 1, 0, 1, 0, 0, 0, 10, // ExtensionPosFormat1
            0xff, 0xff, // padding
            0, 1, 0, 8, 0, 4, 0, 5, // SinglePosFormat1
            0, 1, 0, 2, 0, 10, 0, 11, // CoverageFormat1
        ];
        let mut tape = Cursor::new(data);
        tape.set_position(2);
        let table = match ok!(Type::read(&mut tape, 9)) {
            Type::ExtensionPositioning(table) => table,
            _ => unreachable!(),
        };
        assert_eq!(table.format, 1);
        assert_eq!(table.r#type, 1);
        assert_eq!(table.offset, 10);
        match &*table.table {
            Type::SingleAdjustment(SingleAdjustment::Format1(table)) => {
                assert_eq!(table.value.x_advance, Some(5));
                match &table.coverage {
                    Coverage::Format1(coverage) => assert_eq!(coverage.glyph_ids, [10, 11]),
                    _ => unreachable!(),
                }
            }
            _ => unreachable!(),
        }

        #[rustfmt::skip]
        let data: &[u8] = &[
            0, 1, 0, 9, 0, 0, 0, 8, // ExtensionPosFormat1
            0, 1, 0, 1, 0, 0, 0, 8, // ExtensionPosFormat1
            0, 1, 0, 8, 0, 4, 0, 5, // SinglePosFormat1
            0, 1, 0, 2, 0, 10, 0, 11, // CoverageFormat1
        ];
        assert!(Type::read(&mut Cursor::new(data), 9).is_err());
    }
}
