//! The [glyph definition][1].
//!
//! [1]: https://learn.microsoft.com/en-gb/typography/opentype/spec/gdef

pub mod attachment;
pub mod caret;
pub mod ligature;
pub mod mark;

use crate::Result;
use crate::layout::class;
use crate::variations::item::Store;

macro_rules! field(
    ($table:expr => $field:ident, $enumeration:ident::{$($variant:ident),*}) => (
        match $table {
            $($enumeration::$variant(ref table) => table.$field,)*
        }
    );
    ($table:expr => $field:ident($default:expr), $enumeration:ident::{$($variant:ident),*}) => (
        match $table {
            $($enumeration::$variant(ref table) => table.$field,)*
            _ => $default,
        }
    );
);

table! {
    @position
    /// A glyph-definition table.
    pub Table {
        header (Header),

        glyph_class (Option<class::Record>) |this, tape, position| {
            jump_take_maybe!(
                tape,
                position,
                field!(this.header => glyph_class_offset, Header::{Version1, Version12, Version13})
            )
        },

        attachments (Option<attachment::Records>) |this, tape, position| {
            jump_take_maybe!(
                tape,
                position,
                field!(this.header => attachment_offset, Header::{Version1, Version12, Version13})
            )
        },

        ligatures (Option<ligature::Records>) |this, tape, position| {
            jump_take_maybe!(
                tape,
                position,
                field!(this.header => ligature_offset, Header::{Version1, Version12, Version13})
            )
        },

        mark_class (Option<class::Record>) |this, tape, position| {
            jump_take_maybe!(
                tape,
                position,
                field!(this.header => mark_class_offset, Header::{Version1, Version12, Version13})
            )
        },

        marks (Option<mark::Records>) |this, tape, position| {
            jump_take_maybe!(
                tape,
                position,
                field!(this.header => mark_offset(0), Header::{Version12, Version13})
            )
        },

        variations (Option<Store>) |this, tape, position| {
            jump_take_maybe!(
                tape,
                position,
                field!(this.header => variation_offset(0), Header::{Version13})
            )
        },
    }
}

/// The header of a glyph-definition table.
#[derive(Clone, Debug)]
pub enum Header {
    /// Version 1.0.
    Version1(Header1),
    /// Version 1.2.
    Version12(Header12),
    /// Version 1.3.
    Version13(Header13),
}

table! {
    /// The header of a glyph-definition table of version 1.0.
    #[derive(Copy)]
    pub Header1 {
        major_version      (u16) = { 1 }, // majorVersion
        minor_version      (u16) = { 0 }, // minorVersion
        glyph_class_offset (u16), // glyphClassDefOffset
        attachment_offset  (u16), // attachListOffset
        ligature_offset    (u16), // ligCaretListOffset
        mark_class_offset  (u16), // markAttachClassDefOffset
    }
}

table! {
    /// The header of a glyph-definition table of version 1.2.
    #[derive(Copy)]
    pub Header12 {
        major_version      (u16) = { 1 }, // majorVersion
        minor_version      (u16) = { 2 }, // minorVersion
        glyph_class_offset (u16), // glyphClassDefOffset
        attachment_offset  (u16), // attachListOffset
        ligature_offset    (u16), // ligCaretListOffset
        mark_class_offset  (u16), // markAttachClassDefOffset
        mark_offset        (u16), // markGlyphSetsDefOffset
    }
}

table! {
    /// The header of a glyph-definition table of version 1.3.
    #[derive(Copy)]
    pub Header13 {
        major_version      (u16) = { 1 }, // majorVersion
        minor_version      (u16) = { 3 }, // minorVersion
        glyph_class_offset (u16), // glyphClassDefOffset
        attachment_offset  (u16), // attachListOffset
        ligature_offset    (u16), // ligCaretListOffset
        mark_class_offset  (u16), // markAttachClassDefOffset
        mark_offset        (u16), // markGlyphSetsDefOffset
        variation_offset   (u32), // itemVarStoreOffset
    }
}

impl Default for Header {
    #[inline]
    fn default() -> Self {
        Self::Version1(Header1::default())
    }
}

impl crate::value::Read for Header {
    fn read<T: crate::tape::Read>(tape: &mut T) -> Result<Self> {
        Ok(match tape.peek::<u32>()? {
            0x00010000 => Self::Version1(tape.take()?),
            0x00010002 => Self::Version12(tape.take()?),
            0x00010003 => Self::Version13(tape.take()?),
            _ => raise!("found an unknown format of the glyph definition"),
        })
    }
}

impl crate::value::Write for Table {
    fn write<T: crate::tape::Write>(&self, tape: &mut T) -> Result<()> {
        // The offsets are computed, and the subtables follow the header in the order of the
        // offsets, with absent ones and the ones the version of the header does not support
        // being skipped.
        let (major_version, minor_version, size) = match self.header {
            Header::Version1(_) => (1u16, 0u16, 12),
            Header::Version12(_) => (1, 2, 14),
            Header::Version13(_) => (1, 3, 18),
        };
        fn bytes<U: crate::value::Write>(value: &Option<U>) -> Result<Option<Vec<u8>>> {
            value
                .as_ref()
                .map(crate::value::Write::to_bytes)
                .transpose()
        }
        let mut chunks = vec![
            bytes(&self.glyph_class)?,
            bytes(&self.attachments)?,
            bytes(&self.ligatures)?,
            bytes(&self.mark_class)?,
        ];
        if minor_version >= 2 {
            chunks.push(bytes(&self.marks)?);
        }
        if minor_version >= 3 {
            chunks.push(bytes(&self.variations)?);
        }
        let mut offset = size;
        let mut offsets = Vec::with_capacity(chunks.len());
        for chunk in chunks.iter() {
            match chunk {
                Some(chunk) => {
                    offsets.push(offset);
                    offset += chunk.len();
                }
                _ => offsets.push(0),
            }
        }
        tape.give(&major_version)?;
        tape.give(&minor_version)?;
        for (index, offset) in offsets.iter().enumerate() {
            if index == 5 {
                tape.give(&crate::offset::widen(*offset)?)?;
            } else {
                tape.give(&crate::offset::narrow(*offset)?)?;
            }
        }
        for chunk in chunks.into_iter().flatten() {
            tape.give_bytes(&chunk)?;
        }
        Ok(())
    }
}
