//! Anchors.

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
    @write
    /// An anchor in format 1.
    #[derive(Copy)]
    pub Format1 { // AnchorFormat1
        format (u16), // anchorFormat
        x      (i16), // xCoordinate
        y      (i16), // yCoordinate
    }
}

table! {
    @write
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

impl crate::value::Write for Record {
    fn write<T: crate::tape::Write>(&self, tape: &mut T) -> Result<()> {
        match self {
            Record::Format1(value) => tape.give(value),
            Record::Format2(value) => tape.give(value),
            Record::Format3(value) => tape.give(value),
        }
    }
}

impl crate::value::Write for Format3 {
    fn write<T: crate::tape::Write>(&self, tape: &mut T) -> Result<()> {
        // The offsets are computed, and the corrections follow the fields.
        let chunks = [&self.x_correction, &self.y_correction]
            .into_iter()
            .flatten()
            .map(crate::value::Write::to_bytes)
            .collect::<Result<Vec<_>>>()?;
        let (offsets, chunks) = crate::offset::arrange(10, chunks);
        let mut offsets = offsets.into_iter();
        tape.give(&self.format)?;
        tape.give(&self.x)?;
        tape.give(&self.y)?;
        for correction in [&self.x_correction, &self.y_correction] {
            match correction {
                Some(_) => tape.give(&crate::offset::narrow(offsets.next().unwrap_or(0))?)?,
                _ => tape.give(&0u16)?,
            }
        }
        for chunk in chunks {
            tape.give_bytes(&chunk)?;
        }
        Ok(())
    }
}

// Write records holding optional anchors, with the anchors following the records, offsets
// relative to the start of the count, and identical anchors placed once.
pub(crate) fn give_records<T: crate::tape::Write>(
    tape: &mut T,
    records: &[&[Option<Record>]],
) -> Result<()> {
    let start = 2 + 2 * records.iter().map(|anchors| anchors.len()).sum::<usize>();
    let chunks = records
        .iter()
        .flat_map(|anchors| anchors.iter().flatten())
        .map(crate::value::Write::to_bytes)
        .collect::<Result<Vec<_>>>()?;
    let (offsets, chunks) = crate::offset::arrange(start, chunks);
    let mut offsets = offsets.into_iter();
    tape.give(&crate::offset::narrow(records.len())?)?;
    for anchors in records.iter() {
        for anchor in anchors.iter() {
            match anchor {
                Some(_) => tape.give(&crate::offset::narrow(offsets.next().unwrap_or(0))?)?,
                _ => tape.give(&0u16)?,
            }
        }
    }
    for chunk in chunks {
        tape.give_bytes(&chunk)?;
    }
    Ok(())
}
