//! The [color-palette table][1].
//!
//! [1]: https://learn.microsoft.com/en-us/typography/opentype/spec/cpal

pub mod color;
pub mod palette;

use crate::Result;

/// A color-palette table.
#[derive(Clone, Debug)]
pub enum Table {
    /// Version 0.
    Version0(Version0),
    /// Version 1.
    Version1(Version1),
}

table! {
    @read
    /// A color-palette table of version 0.
    pub struct Version0 {
        version: u16 = 0,        // version
        entry_count: u16,        // numPaletteEntries
        palette_count: u16,      // numPalettes
        color_count: u16,        // numColorRecords
        color_offset: u32,       // colorRecordsArrayOffset
        #[count(palette_count)]
        color_indices: Vec<u16>, // colorRecordIndices

        colors: Vec<color::Record> |this, tape, base| { // colorRecords
            tape.jump_take_given(base, this.color_offset, this.color_count as usize)
        },
    }
}

table! {
    @read
    /// A color-palette table of version 1.
    pub struct Version1 {
        version: u16 = 1,          // version
        entry_count: u16,          // numPaletteEntries
        palette_count: u16,        // numPalettes
        color_count: u16,          // numColorRecords
        color_offset: u32,         // colorRecordsArrayOffset
        #[count(palette_count)]
        color_indices: Vec<u16>,   // colorRecordIndices
        palette_flags_offset: u32, // paletteTypesArrayOffset
        palette_label_offset: u32, // paletteLabelsArrayOffset
        entry_label_offset: u32,   // paletteEntryLabelsArrayOffset

        colors: Vec<color::Record> |this, tape, base| { // colorRecords
            tape.jump_take_given(base, this.color_offset, this.color_count as usize)
        },

        palette_flags: Option<Vec<palette::Flags>> |this, tape, base| { // paletteTypes
            take(tape, base, this.palette_flags_offset, this.palette_count)
        },

        palette_labels: Option<Vec<u16>> |this, tape, base| { // paletteLabels
            take(tape, base, this.palette_label_offset, this.palette_count)
        },

        entry_labels: Option<Vec<u16>> |this, tape, base| { // paletteEntryLabels
            take(tape, base, this.entry_label_offset, this.entry_count)
        },
    }
}

impl Table {
    /// Iterate over the entries.
    ///
    /// Each item represents a palette given as an iterator over the corresponding colors.
    pub fn iter(&self) -> impl Iterator<Item = impl Iterator<Item = &color::Record>> {
        let (entry_count, color_indices, colors) = match self {
            Self::Version0(table) => (table.entry_count, &table.color_indices, &table.colors),
            Self::Version1(table) => (table.entry_count, &table.color_indices, &table.colors),
        };
        color_indices.iter().map(move |palette_index| {
            (0..entry_count as usize).map(move |entry_index| {
                let color_index = *palette_index as usize + entry_index;
                debug_assert!(color_index < colors.len());
                &colors[color_index]
            })
        })
    }
}

impl crate::value::Read for Table {
    fn read<T: crate::tape::Read>(tape: &mut T) -> Result<Self> {
        Ok(match tape.peek::<u16>()? {
            0 => Self::Version0(tape.take()?),
            1 => Self::Version1(tape.take()?),
            value => raise!("found an unknown version of the color-palette table ({value})"),
        })
    }
}

// Read an optional array at an offset, with a null offset resulting in no array.
fn take<T, U>(tape: &mut T, base: u64, offset: u32, count: u16) -> Result<Option<Vec<U>>>
where
    T: crate::tape::Read,
    U: crate::value::Read,
{
    match offset {
        0 => Ok(None),
        _ => Ok(Some(tape.jump_take_given(base, offset, count as usize)?)),
    }
}
