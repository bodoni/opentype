//! The instances.

use truetype::tables::names::NameID;
use truetype::{Result, q32};

table! {
    @define
    /// An instance record of a font-variations table.
    pub Record { // InstanceRecord
        subfamily_name_id  (NameID  ), // subfamilyNameID
        flags              (Flags   ), // flags
        coordinates        (Vec<q32>), // coordinates
        postscript_name_id (NameID  ), // postScriptNameID
    }
}

flags! {
    /// Instance-record flags.
    pub Flags(u16) {
        0b1111_1111_1111_1111 => is_invalid,
    }
}

impl crate::walue::Read<'static> for Record {
    type Parameter = u16;

    fn read<T: crate::tape::Read>(tape: &mut T, axis_count: Self::Parameter) -> Result<Self> {
        Ok(Self {
            subfamily_name_id: tape.take()?,
            flags: tape.take()?,
            coordinates: tape.take_given(axis_count as usize)?,
            postscript_name_id: tape.take()?,
        })
    }
}
