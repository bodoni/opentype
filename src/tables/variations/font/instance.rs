//! Instances.

use truetype::tables::names::NameID;
use truetype::{Result, q32};

table! {
    @define
    /// An instance record of a font-variations table.
    pub struct Record { // InstanceRecord
        subfamily_name_id: NameID,  // subfamilyNameID
        flags: Flags,               // flags
        coordinates: Vec<q32>,      // coordinates
        postscript_name_id: NameID, // postScriptNameID
    }
}

flags! {
    /// Instance-record flags.
    pub struct Flags(u16) {
        0b1111_1111_1111_1111 => is_invalid,
    }
}

impl crate::walue::Read<u16> for Record {
    /// Read a record given the number of axes, assuming that it has a PostScript name.
    #[inline]
    fn read<T: crate::tape::Read>(tape: &mut T, axis_count: u16) -> Result<Self> {
        crate::walue::Read::read(tape, (axis_count, u16::MAX))
    }
}

impl crate::walue::Read<(u16, u16)> for Record {
    /// Read a record given the number of axes and the size of the record.
    ///
    /// The PostScript name is present only if the size allows for it, as the specification
    /// prescribes, and is 0xffff, meaning none, otherwise.
    fn read<T: crate::tape::Read>(tape: &mut T, (axis_count, size): (u16, u16)) -> Result<Self> {
        let subfamily_name_id = tape.take()?;
        let flags = tape.take()?;
        let coordinates = tape.take_given(axis_count as usize)?;
        let postscript_name_id = if size as u32 >= 4 * axis_count as u32 + 6 {
            tape.take()?
        } else {
            NameID::from(0xffff)
        };
        Ok(Self {
            subfamily_name_id,
            flags,
            coordinates,
            postscript_name_id,
        })
    }
}
