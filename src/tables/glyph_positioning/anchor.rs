//! Anchors.

use bytewise::offset::Offset16;

use crate::Result;
use crate::layout::correction::{self, Visit};

/// An anchor.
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
    /// An anchor in format 1.
    #[derive(Copy)]
    pub struct Format1 { // AnchorFormat1
        format: u16, // anchorFormat
        x: i16,      // xCoordinate
        y: i16,      // yCoordinate
    }
}

table! {
    /// An anchor in format 2.
    #[derive(Copy)]
    pub struct Format2 { // AnchorFormat2
        format: u16, // anchorFormat
        x: i16,      // xCoordinate
        y: i16,      // yCoordinate
        index: u16,  // anchorPoint
    }
}

table! {
    /// An anchor in format 3.
    pub struct Format3 { // AnchorFormat3
        format: u16,                                        // anchorFormat
        x: i16,                                             // xCoordinate
        y: i16,                                             // yCoordinate
        x_correction: Option<Offset16<correction::Record>>, // xDeviceOffset
        y_correction: Option<Offset16<correction::Record>>, // yDeviceOffset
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
        Ok(match tape.peek::<u16>()? {
            1 => Record::Format1(tape.take()?),
            2 => Record::Format2(tape.take()?),
            3 => Record::Format3(tape.take()?),
            value => raise!("found an unknown format of the anchor table ({value})"),
        })
    }
}

// Write records holding optional anchors, with the anchors following the records, offsets
// relative to the start of the count, and identical anchors placed once.

graph! { @read Record }

variants! { Record { Format1, Format2, Format3 } }

impl Visit for Record {
    fn visit(&mut self, function: &mut dyn FnMut(&mut correction::Record)) {
        if let Self::Format3(value) = self {
            value.x_correction.visit(function);
            value.y_correction.visit(function);
        }
    }
}
