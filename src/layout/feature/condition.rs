//! Conditions.

use truetype::q16;

use bytewise::offset::Offset32;

use crate::Result;

table! {
    /// Conditions.
    pub struct Records { // ConditionSet
        record_count: u16,              // conditionCount
        #[count(record_count)]
        records: Vec<Offset32<Record>>, // conditionOffsets
    }
}

/// A condition.
#[derive(Clone, Debug)]
pub enum Record {
    /// Format 1.
    Format1(Format1),
}

table! {
    /// A condition in format 1.
    #[derive(Copy)]
    pub struct Format1 { // ConditionAxisRange
        format: u16,      // format
        axis_index: u16,  // axisIndex
        start_value: q16, // filterRangeMinValue
        end_value: q16,   // filterRangeMaxValue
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

graph! { @read Record }

variants! { Record { Format1 } }
