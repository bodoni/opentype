//! Clip boxes.

use crate::Result;

/// A clip box.
#[derive(Clone, Copy, Debug)]
pub enum Record {
    /// Format 1.
    Format1(Format1),
    /// Format 2.
    Format2(Format2),
}

table! {
    @write
    /// A clip box in format 1.
    #[derive(Copy)]
    pub Format1 { // ClipBoxFormat1
        format (u8 ) = { 1 }, // format
        min_x  (i16), // xMin
        min_y  (i16), // yMin
        max_x  (i16), // xMax
        max_y  (i16), // yMax
    }
}

table! {
    @write
    /// A clip box in format 2.
    #[derive(Copy)]
    pub Format2 { // ClipBoxFormat2
        format          (u8 ) = { 2 }, // format
        min_x           (i16), // xMin
        min_y           (i16), // yMin
        max_x           (i16), // xMax
        max_y           (i16), // yMax
        variation_index (u32), // varIndexBase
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
        Ok(match tape.peek::<u8>()? {
            1 => Self::Format1(tape.take()?),
            2 => Self::Format2(tape.take()?),
            value => raise!("found an unknown format of the clip box ({value})"),
        })
    }
}

impl crate::value::Write for Record {
    fn write<T: crate::tape::Write>(&self, tape: &mut T) -> Result<()> {
        match self {
            Self::Format1(value) => tape.give(value),
            Self::Format2(value) => tape.give(value),
        }
    }
}
