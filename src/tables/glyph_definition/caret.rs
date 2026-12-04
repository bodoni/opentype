//! Carets.

use crate::Result;
use crate::layout::correction;

/// A ligature caret.
#[derive(Clone, Debug)]
pub enum Record {
    /// Format 1.
    Format1(Format1),
    /// Format 2.
    Format2(Format2),
    /// Format 3.
    Format3(Format3),
}

table! {
    @write
    /// A ligature caret in format 1.
    #[derive(Copy)]
    pub Format1 { // CaretValueFormat1
        format     (u16), // caretValueFormat
        coordinate (i16), // coordinate
    }
}

table! {
    @write
    /// A ligature caret in format 2.
    #[derive(Copy)]
    pub Format2 { // CaretValueFormat2
        format (u16), // caretValueFormat
        index  (u16), // caretValuePointIndex
    }
}

table! {
    @position
    /// A ligature caret in format 3.
    pub Format3 { // CaretValueFormat3
        format            (u16), // caretValueFormat
        coordinate        (i16), // coordinate
        correction_offset (u16), // deviceOffset

        correction (correction::Record) |this, tape, position| {
            jump_take!(tape, position, this.correction_offset)
        },
    }
}

impl crate::value::Read for Record {
    fn read<T: crate::tape::Read>(tape: &mut T) -> Result<Self> {
        Ok(match tape.peek::<u16>()? {
            1 => Self::Format1(tape.take()?),
            2 => Self::Format2(tape.take()?),
            3 => Self::Format3(tape.take()?),
            _ => raise!("found an unknown format of the caret-value table"),
        })
    }
}

impl crate::value::Write for Record {
    fn write<T: crate::tape::Write>(&self, tape: &mut T) -> Result<()> {
        match self {
            Self::Format1(value) => tape.give(value),
            Self::Format2(value) => tape.give(value),
            Self::Format3(value) => tape.give(value),
        }
    }
}

impl crate::value::Write for Format3 {
    fn write<T: crate::tape::Write>(&self, tape: &mut T) -> Result<()> {
        // The correction follows the fields, and its offset is computed.
        tape.give(&self.format)?;
        tape.give(&self.coordinate)?;
        tape.give(&6u16)?;
        tape.give(&self.correction)
    }
}
