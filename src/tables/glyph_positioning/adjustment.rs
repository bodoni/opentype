//! The adjustments.

use crate::Result;
use crate::layout::{class, coverage};
use crate::tables::glyph_positioning::{pair, value};

/// A single adjustment.
#[derive(Clone, Debug)]
pub enum Single {
    /// Format 1.
    Format1(Single1),
    /// Format 2.
    Format2(Single2),
}

table! {
    @position
    /// A single adjustment in format 1.
    pub Single1 { // SinglePosFormat1
        format          (u16         ), // posFormat
        coverage_offset (u16         ), // coverageOffset
        value_flags     (value::Flags), // valueFormat

        value (value::Record) |this, tape, position| { // valueRecord
            tape.take_given((position, this.value_flags))
        },

        coverage (coverage::Record) |this, tape, position| {
            jump_take!(tape, position, this.coverage_offset)
        },
    }
}

table! {
    @position
    /// A single adjustment in format 2.
    pub Single2 { // SinglePosFormat2
        format          (u16         ), // posFormat
        coverage_offset (u16         ), // coverageOffset
        value_flags     (value::Flags), // valueFormat
        value_count     (u16         ), // valueCount

        values (Vec<value::Record>) |this, tape, position| { // valueRecords
            (0..this.value_count)
                .map(|_| tape.take_given((position, this.value_flags)))
                .collect()
        },

        coverage (coverage::Record) |this, tape, position| {
            jump_take!(tape, position, this.coverage_offset)
        },
    }
}

/// A pair adjustment.
#[derive(Clone, Debug)]
pub enum Pair {
    /// Format 1.
    Format1(Pair1),
    /// Format 2.
    Format2(Pair2),
}

table! {
    @position
    /// A pair adjustment in format 1.
    pub Pair1 { // PairPosFormat1
        format          (u16         ), // posFormat
        coverage_offset (u16         ), // coverageOffset
        value1_flags    (value::Flags), // valueFormat1
        value2_flags    (value::Flags), // valueFormat2
        record_count    (u16         ), // pairSetCount

        record_offsets (Vec<u16>) |this, tape, _| { // pairSetOffsets
            tape.take_given(this.record_count as usize)
        },

        coverage (coverage::Record) |this, tape, position| {
            jump_take!(tape, position, this.coverage_offset)
        },

        records (Vec<pair::Records1>) |this, tape, position| {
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
    pub Pair2 { // PairPosFormat2
        format          (u16         ), // posFormat
        coverage_offset (u16         ), // coverageOffset
        value1_flags    (value::Flags), // valueFormat1
        value2_flags    (value::Flags), // valueFormat2
        class1_offset   (u16         ), // classDef1Offset
        class2_offset   (u16         ), // classDef2Offset
        class1_count    (u16         ), // class1Count
        class2_count    (u16         ), // class2Count

        records (Vec<pair::Records2>) |this, tape, position| { // class1Records
            (0..this.class1_count)
                .map(|_| tape.take_given((position, this.class2_count, this.value1_flags, this.value2_flags)))
                .collect()
        },

        coverage (coverage::Record) |this, tape, position| {
            jump_take!(tape, position, this.coverage_offset)
        },

        class1 (class::Record) |this, tape, position| {
            jump_take!(tape, position, this.class1_offset)
        },

        class2 (class::Record) |this, tape, position| {
            jump_take!(tape, position, this.class2_offset)
        },
    }
}

impl crate::value::Read for Single {
    fn read<T: crate::tape::Read>(tape: &mut T) -> Result<Self> {
        Ok(match tape.peek::<u16>()? {
            1 => Self::Format1(tape.take()?),
            2 => Self::Format2(tape.take()?),
            value => raise!("found an unknown format of the single adjustment ({value})"),
        })
    }
}

impl crate::value::Read for Pair {
    fn read<T: crate::tape::Read>(tape: &mut T) -> Result<Self> {
        Ok(match tape.peek::<u16>()? {
            1 => Self::Format1(tape.take()?),
            2 => Self::Format2(tape.take()?),
            value => raise!("found an unknown format of the pair adjustment ({value})"),
        })
    }
}
