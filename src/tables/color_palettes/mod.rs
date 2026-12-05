//! The [color-palette table][1].
//!
//! [1]: https://learn.microsoft.com/en-us/typography/opentype/spec/cpal

pub mod color;

use crate::Result;

/// A color-palette table.
#[derive(Clone, Debug)]
pub struct Table {
    pub header: Header,
    pub colors: Vec<color::Record>, // colorRecords
}

/// The header of a color-palette table.
#[derive(Clone, Debug)]
pub enum Header {
    /// Version 0.
    Version0(Header0),
    /// Version 1.
    Version1(Header1),
}

table! {
    @read
    /// The header of a color-palette table of version 0.
    pub Header0 {
        version       (u16     ) = { 0 },         // version
        entry_count   (u16     ),                 // numPaletteEntries
        palette_count (u16     ),                 // numPalettes
        color_count   (u16     ),                 // numColorRecords
        color_offset  (u32     ),                 // colorRecordsArrayOffset
        color_indices (Vec<u16>) [palette_count], // colorRecordIndices
    }
}

table! {
    @read
    /// The header of a color-palette table of version 1.
    pub Header1 {
        version       (u16     ) = { 1 },         // version
        entry_count   (u16     ),                 // numPaletteEntries
        palette_count (u16     ),                 // numPalettes
        color_count   (u16     ),                 // numColorRecords
        color_offset  (u32     ),                 // colorRecordsArrayOffset
        color_indices (Vec<u16>) [palette_count], // colorRecordIndices
    }
}

impl Table {
    /// Iterate over the entries.
    ///
    /// Each item represents a palette given as an iterator over the corresponding colors.
    pub fn iter(&self) -> impl Iterator<Item = impl Iterator<Item = &color::Record>> {
        let (entry_count, color_count, color_indices) = match self.header {
            Header::Version0(ref header) => (
                header.entry_count,
                header.color_count,
                &header.color_indices,
            ),
            Header::Version1(ref header) => (
                header.entry_count,
                header.color_count,
                &header.color_indices,
            ),
        };
        color_indices.iter().map(move |palette_index| {
            (0..entry_count as usize).map(move |entry_index| {
                let color_index = *palette_index as usize + entry_index;
                debug_assert!(color_index < color_count as usize);
                &self.colors[color_index]
            })
        })
    }
}

impl crate::value::Read for Table {
    fn read<T: crate::tape::Read>(tape: &mut T) -> Result<Self> {
        let position = tape.position()?;
        let header = tape.take()?;
        let (offset, count) = match header {
            Header::Version0(ref header) => (header.color_offset, header.color_count as usize),
            Header::Version1(ref header) => (header.color_offset, header.color_count as usize),
        };
        let colors = tape.jump_take_given(position, offset, count)?;
        Ok(Self { header, colors })
    }
}

impl crate::value::Read for Header {
    fn read<T: crate::tape::Read>(tape: &mut T) -> Result<Self> {
        Ok(match tape.peek::<u16>()? {
            0 => Self::Version0(tape.take()?),
            1 => Self::Version1(tape.take()?),
            value => raise!("found an unknown version of the color-palette table ({value})"),
        })
    }
}
