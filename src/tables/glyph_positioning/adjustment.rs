//! Adjustments.

use bytewise::offset::Offset16;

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
    /// A single adjustment in format 1.
    pub Single1 { // SinglePosFormat1
        format      (u16                       ), // posFormat
        coverage    (Offset16<coverage::Record>), // coverageOffset
        value_flags (value::Flags              ), // valueFormat
        value       (value::Record             )  // valueRecord
                    @given |this| this.value_flags,
    }
}

table! {
    /// A single adjustment in format 2.
    pub Single2 { // SinglePosFormat2
        format      (u16                       ),               // posFormat
        coverage    (Offset16<coverage::Record>),               // coverageOffset
        value_flags (value::Flags              ),               // valueFormat
        value_count (u16                       ),               // valueCount
        values      (Vec<value::Record>        ) [value_count] // valueRecords
                    @given |this| this.value_flags,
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
    /// A pair adjustment in format 1.
    pub Pair1 { // PairPosFormat1
        format       (u16                          ), // posFormat
        coverage     (Offset16<coverage::Record>   ), // coverageOffset
        value1_flags (value::Flags                 ), // valueFormat1
        value2_flags (value::Flags                 ), // valueFormat2
        record_count (u16                          ), // pairSetCount
        records      (Vec<Offset16<pair::Records1>>) [record_count] // pairSetOffsets
                     @given |this| (this.value1_flags, this.value2_flags),
    }
}

table! {
    /// A pair adjustment in format 2.
    pub Pair2 { // PairPosFormat2
        format       (u16                       ),                // posFormat
        coverage     (Offset16<coverage::Record>),                // coverageOffset
        value1_flags (value::Flags              ),                // valueFormat1
        value2_flags (value::Flags              ),                // valueFormat2
        class1       (Offset16<class::Record>   ),                // classDef1Offset
        class2       (Offset16<class::Record>   ),                // classDef2Offset
        class1_count (u16                       ),                // class1Count
        class2_count (u16                       ),                // class2Count
        records      (Vec<pair::Records2>       ) [class1_count] // class1Records
                     @given |this| (this.class2_count, this.value1_flags, this.value2_flags),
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

graph! { @read Single, Pair }

variants! { Single { Format1, Format2 } }

variants! { Pair { Format1, Format2 } }
