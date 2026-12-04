//! Positionings.

use crate::Result;
use crate::tables::glyph_positioning::Type;

/// An extension positioning.
#[derive(Clone, Debug)]
#[rustfmt::skip]
pub struct Extension { // ExtensionPosFormat1
    pub format: u16, // posFormat
    pub r#type: u16, // extensionLookupType
    pub offset: u32, // extensionOffset

    pub table: Box<Type>,
}

impl crate::value::Read for Extension {
    fn read<T: crate::tape::Read>(tape: &mut T) -> Result<Self> {
        let position = tape.position()?;
        let format = tape.take()?;
        if format != 1 {
            raise!("found an unknown format of the extension positioning ({format})");
        }
        let r#type = tape.take()?;
        if r#type == 9 {
            raise!("found a malformed extension positioning");
        }
        let offset = tape.take()?;
        let table = jump_take_given!(@unwrap tape, position, offset, r#type);
        Ok(Self {
            format,
            r#type,
            offset,
            table: Box::new(table),
        })
    }
}

impl crate::value::Write for Extension {
    fn write<T: crate::tape::Write>(&self, tape: &mut T) -> Result<()> {
        // The table follows the fields, and its offset is computed.
        tape.give(&self.format)?;
        tape.give(&self.r#type)?;
        tape.give(&8u32)?;
        tape.give(&*self.table)
    }
}
