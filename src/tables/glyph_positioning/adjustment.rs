//! Adjustments.

use bytewise::offset::Offset16;

use crate::Result;
use crate::layout::mapping::{Mapping, Remap, aligned, count};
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
    pub struct Single1 { // SinglePosFormat1
        format: u16,                          // posFormat
        coverage: Offset16<coverage::Record>, // coverageOffset
        value_flags: value::Flags,            // valueFormat
        #[given(|this| this.value_flags)]
        value: value::Record,                 // valueRecord
    }
}

table! {
    /// A single adjustment in format 2.
    pub struct Single2 { // SinglePosFormat2
        format: u16,                          // posFormat
        coverage: Offset16<coverage::Record>, // coverageOffset
        value_flags: value::Flags,            // valueFormat
        value_count: u16,                     // valueCount
        #[count(value_count)]
        #[given(|this| this.value_flags)]
        values: Vec<value::Record>,           // valueRecords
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
    pub struct Pair1 { // PairPosFormat1
        format: u16,                            // posFormat
        coverage: Offset16<coverage::Record>,   // coverageOffset
        value1_flags: value::Flags,             // valueFormat1
        value2_flags: value::Flags,             // valueFormat2
        record_count: u16,                      // pairSetCount
        #[count(record_count)]
        #[given(|this| (this.value1_flags, this.value2_flags))]
        records: Vec<Offset16<pair::Records1>>, // pairSetOffsets
    }
}

table! {
    /// A pair adjustment in format 2.
    pub struct Pair2 { // PairPosFormat2
        format: u16,                          // posFormat
        coverage: Offset16<coverage::Record>, // coverageOffset
        value1_flags: value::Flags,           // valueFormat1
        value2_flags: value::Flags,           // valueFormat2
        class1: Offset16<class::Record>,      // classDef1Offset
        class2: Offset16<class::Record>,      // classDef2Offset
        class1_count: u16,                    // class1Count
        class2_count: u16,                    // class2Count
        #[count(class1_count)]
        #[given(|this| (this.class2_count, this.value1_flags, this.value2_flags))]
        records: Vec<pair::Records2>,         // class1Records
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

impl Remap for Single {
    fn remap(&mut self, mapping: &Mapping) -> bool {
        match self {
            Self::Format1(table) => table.coverage.remap(mapping),
            Self::Format2(table) => {
                aligned(&mut table.coverage, &mut table.values, mapping, |_| true);
                table.value_count = count(table.values.len());
                !table.values.is_empty()
            }
        }
    }
}

impl Remap for Pair {
    fn remap(&mut self, mapping: &Mapping) -> bool {
        match self {
            Self::Format1(table) => {
                aligned(
                    &mut table.coverage,
                    &mut table.records,
                    mapping,
                    |records| records.remap(mapping),
                );
                table.record_count = count(table.records.len());
                !table.records.is_empty()
            }
            Self::Format2(table) => {
                // The records are indexed by class and stay.
                table.class1.remap(mapping);
                table.class2.remap(mapping);
                table.coverage.remap(mapping)
            }
        }
    }
}

graph! { @read Single, Pair }

variants! { Single { Format1, Format2 } }

variants! { Pair { Format1, Format2 } }
