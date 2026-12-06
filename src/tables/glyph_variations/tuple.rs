//! Tuples.

use truetype::{Result, q16};

table! {
    @define
    /// A tuple record of a glyph-variations table.
    pub struct Record { // Tuple
        coordinates: Vec<q16>, // coordinates
    }
}

impl crate::walue::Read<u16> for Record {
    fn read<T: crate::tape::Read>(tape: &mut T, axis_count: u16) -> Result<Self> {
        Ok(Self {
            coordinates: tape.take_given(axis_count as usize)?,
        })
    }
}

impl crate::value::Write for Record {
    #[inline]
    fn write<T: crate::tape::Write>(&self, tape: &mut T) -> Result<()> {
        tape.give(&*self.coordinates)
    }
}
