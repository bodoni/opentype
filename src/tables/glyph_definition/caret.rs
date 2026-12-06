//! Carets.

use bytewise::offset::Offset16;

use crate::Result;
use crate::layout::correction::{self, Visit};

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
    /// A ligature caret in format 1.
    #[derive(Copy)]
    pub struct Format1 { // CaretValueFormat1
        format: u16,     // caretValueFormat
        coordinate: i16, // coordinate
    }
}

table! {
    /// A ligature caret in format 2.
    #[derive(Copy)]
    pub struct Format2 { // CaretValueFormat2
        format: u16, // caretValueFormat
        index: u16,  // caretValuePointIndex
    }
}

table! {
    /// A ligature caret in format 3.
    pub struct Format3 { // CaretValueFormat3
        format: u16,                              // caretValueFormat
        coordinate: i16,                          // coordinate
        correction: Offset16<correction::Record>, // deviceOffset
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

graph! { @read Record }

variants! { Record { Format1, Format2, Format3 } }

impl Visit for Record {
    fn visit(&mut self, function: &mut dyn FnMut(&mut correction::Record)) {
        if let Self::Format3(value) = self {
            value.correction.visit(function);
        }
    }
}
