//! The anchors.

use crate::Result;
use crate::layout::correction;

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
    pub Format1 { // AnchorFormat1
        format (u16), // anchorFormat
        x      (i16), // xCoordinate
        y      (i16), // yCoordinate
    }
}

table! {
    /// An anchor in format 2.
    #[derive(Copy)]
    pub Format2 { // AnchorFormat2
        format (u16), // anchorFormat
        x      (i16), // xCoordinate
        y      (i16), // yCoordinate
        index  (u16), // anchorPoint
    }
}

table! {
    @position
    /// An anchor in format 3.
    pub Format3 { // AnchorFormat3
        format              (u16), // anchorFormat
        x                   (i16), // xCoordinate
        y                   (i16), // yCoordinate
        x_correction_offset (u16), // xDeviceOffset
        y_correction_offset (u16), // yDeviceOffset

        x_correction (Option<correction::Record>) |this, tape, position| {
            jump_take_maybe!(tape, position, this.x_correction_offset)
        },

        y_correction (Option<correction::Record>) |this, tape, position| {
            jump_take_maybe!(tape, position, this.y_correction_offset)
        },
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
