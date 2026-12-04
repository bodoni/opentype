//! Adjustments.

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

impl crate::value::Write for Single {
    fn write<T: crate::tape::Write>(&self, tape: &mut T) -> Result<()> {
        match self {
            Self::Format1(value) => tape.give(value),
            Self::Format2(value) => tape.give(value),
        }
    }
}

impl crate::value::Write for Single1 {
    fn write<T: crate::tape::Write>(&self, tape: &mut T) -> Result<()> {
        // The offsets are computed, and the coverage and the corrections follow the value in
        // this order.
        let fixed = 6 + value::size(self.value_flags);
        let coverage = crate::value::Write::to_bytes(&self.coverage)?;
        let value::Placement {
            values,
            corrections,
        } = value::place(
            &[(Some(&self.value), self.value_flags)],
            fixed + coverage.len(),
        )?;
        tape.give(&self.format)?;
        tape.give(&crate::offset::narrow(fixed)?)?;
        tape.give(&self.value_flags)?;
        tape.give_bytes(&values[0])?;
        tape.give_bytes(&coverage)?;
        for correction in corrections {
            tape.give_bytes(&correction)?;
        }
        Ok(())
    }
}

impl crate::value::Write for Single2 {
    fn write<T: crate::tape::Write>(&self, tape: &mut T) -> Result<()> {
        // The count and the offsets are computed, and the coverage and the corrections follow
        // the values in this order.
        let fixed = 8 + value::size(self.value_flags) * self.values.len();
        let coverage = crate::value::Write::to_bytes(&self.coverage)?;
        let values = self
            .values
            .iter()
            .map(|value| (Some(value), self.value_flags))
            .collect::<Vec<_>>();
        let value::Placement {
            values,
            corrections,
        } = value::place(&values, fixed + coverage.len())?;
        tape.give(&self.format)?;
        tape.give(&crate::offset::narrow(fixed)?)?;
        tape.give(&self.value_flags)?;
        tape.give(&crate::offset::narrow(values.len())?)?;
        for value in values {
            tape.give_bytes(&value)?;
        }
        tape.give_bytes(&coverage)?;
        for correction in corrections {
            tape.give_bytes(&correction)?;
        }
        Ok(())
    }
}

impl crate::value::Write for Pair {
    fn write<T: crate::tape::Write>(&self, tape: &mut T) -> Result<()> {
        match self {
            Self::Format1(value) => tape.give(value),
            Self::Format2(value) => tape.give(value),
        }
    }
}

impl crate::value::Write for Pair1 {
    fn write<T: crate::tape::Write>(&self, tape: &mut T) -> Result<()> {
        // The count and the offsets are computed, and the coverage and the records follow the
        // offsets in this order.
        let mut chunks = vec![crate::value::Write::to_bytes(&self.coverage)?];
        for record in self.records.iter() {
            chunks.push(crate::walue::Write::to_bytes(
                record,
                (self.value1_flags, self.value2_flags),
            )?);
        }
        let (offsets, chunks) = crate::offset::arrange(10 + 2 * self.records.len(), chunks);
        tape.give(&self.format)?;
        tape.give(&crate::offset::narrow(offsets[0])?)?;
        tape.give(&self.value1_flags)?;
        tape.give(&self.value2_flags)?;
        tape.give(&crate::offset::narrow(self.records.len())?)?;
        for offset in &offsets[1..] {
            tape.give(&crate::offset::narrow(*offset)?)?;
        }
        for chunk in chunks {
            tape.give_bytes(&chunk)?;
        }
        Ok(())
    }
}

impl crate::value::Write for Pair2 {
    fn write<T: crate::tape::Write>(&self, tape: &mut T) -> Result<()> {
        // The counts and the offsets are computed, and the coverage, the classes, and the
        // corrections follow the records in this order.
        let class2_count = self.records.first().map(|records| records.records.len());
        let class2_count = class2_count.unwrap_or(self.class2_count as usize);
        if self
            .records
            .iter()
            .any(|records| records.records.len() != class2_count)
        {
            raise!("found a malformed pair adjustment");
        }
        let size = value::size(self.value1_flags) + value::size(self.value2_flags);
        let fixed = 16 + size * self.records.len() * class2_count;
        let chunks = vec![
            crate::value::Write::to_bytes(&self.coverage)?,
            crate::value::Write::to_bytes(&self.class1)?,
            crate::value::Write::to_bytes(&self.class2)?,
        ];
        let (offsets, chunks) = crate::offset::arrange(fixed, chunks);
        let start = fixed + chunks.iter().map(Vec::len).sum::<usize>();
        let values = self
            .records
            .iter()
            .flat_map(|records| records.records.iter())
            .flat_map(|record| {
                [
                    (record.value1.as_ref(), self.value1_flags),
                    (record.value2.as_ref(), self.value2_flags),
                ]
            })
            .collect::<Vec<_>>();
        let value::Placement {
            values,
            corrections,
        } = value::place(&values, start)?;
        tape.give(&self.format)?;
        tape.give(&crate::offset::narrow(offsets[0])?)?;
        tape.give(&self.value1_flags)?;
        tape.give(&self.value2_flags)?;
        tape.give(&crate::offset::narrow(offsets[1])?)?;
        tape.give(&crate::offset::narrow(offsets[2])?)?;
        tape.give(&crate::offset::narrow(self.records.len())?)?;
        tape.give(&crate::offset::narrow(class2_count)?)?;
        for value in values {
            tape.give_bytes(&value)?;
        }
        for chunk in chunks {
            tape.give_bytes(&chunk)?;
        }
        for correction in corrections {
            tape.give_bytes(&correction)?;
        }
        Ok(())
    }
}
