//! Conditions.

use truetype::q16;

use crate::Result;

table! {
    @define
    /// Conditions.
    pub Records { // ConditionSet
        count   (u16        ), // conditionCount
        offsets (Vec<u32>   ), // conditionOffsets

        records (Vec<Record>),
    }
}

/// A condition.
#[derive(Clone, Debug)]
pub enum Record {
    /// Format 1.
    Format1(Format1),
}

table! {
    @write
    /// A condition in format 1.
    #[derive(Copy)]
    pub Format1 { // ConditionAxisRange
        format      (u16), // format
        axis_index  (u16), // axisIndex
        start_value (q16), // filterRangeMinValue
        end_value   (q16), // filterRangeMaxValue
    }
}

impl crate::value::Read for Records {
    fn read<T: crate::tape::Read>(tape: &mut T) -> Result<Self> {
        let position = tape.position()?;
        let count = tape.take::<u16>()?;
        let offsets: Vec<u32> = tape.take_given(count as usize)?;
        let records = jump_take!(@unwrap tape, position, count, offsets);
        Ok(Self {
            count,
            offsets,
            records,
        })
    }
}

impl crate::value::Write for Records {
    fn write<T: crate::tape::Write>(&self, tape: &mut T) -> Result<()> {
        // The count and the offsets are computed, and the records follow the offsets.
        let records = self
            .records
            .iter()
            .map(crate::value::Write::to_bytes)
            .collect::<Result<Vec<_>>>()?;
        let (offsets, records) = crate::offset::arrange(2 + 4 * records.len(), records);
        tape.give(&crate::offset::narrow(offsets.len())?)?;
        for offset in offsets {
            tape.give(&crate::offset::widen(offset)?)?;
        }
        for record in records {
            tape.give_bytes(&record)?;
        }
        Ok(())
    }
}

impl crate::value::Read for Record {
    fn read<T: crate::tape::Read>(tape: &mut T) -> Result<Self> {
        Ok(match tape.peek::<u16>()? {
            1 => Self::Format1(tape.take()?),
            value => raise!("found an unknown format of the condition ({value})"),
        })
    }
}

impl crate::value::Write for Record {
    fn write<T: crate::tape::Write>(&self, tape: &mut T) -> Result<()> {
        match self {
            Self::Format1(value) => tape.give(value),
        }
    }
}
