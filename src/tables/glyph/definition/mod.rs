//! The [glyph definition][1].
//!
//! [1]: https://learn.microsoft.com/en-us/typography/opentype/spec/gdef

pub mod attachment;
pub mod caret;
pub mod ligature;
pub mod mark;

mod subset;

use bytewise::offset::{Offset16, Offset32};

use crate::Result;
use crate::layout::class;
use crate::variations::item::Store;

/// A glyph-definition table.
#[derive(Clone, Debug)]
pub enum Table {
    /// Version 1.0.
    Version1_0(Version1_0),
    /// Version 1.2.
    Version1_2(Version1_2),
    /// Version 1.3.
    Version1_3(Version1_3),
}

table! {
    /// A glyph-definition table of version 1.0.
    pub struct Version1_0 { // GDEFHeader
        major_version: u16 = 1,                             // majorVersion
        minor_version: u16 = 0,                             // minorVersion
        glyph_class: Option<Offset16<class::Record>>,       // glyphClassDefOffset
        attachments: Option<Offset16<attachment::Records>>, // attachListOffset
        ligatures: Option<Offset16<ligature::Records>>,     // ligCaretListOffset
        mark_class: Option<Offset16<class::Record>>,        // markAttachClassDefOffset
    }
}

table! {
    /// A glyph-definition table of version 1.2.
    pub struct Version1_2 { // GDEFHeader
        major_version: u16 = 1,                             // majorVersion
        minor_version: u16 = 2,                             // minorVersion
        glyph_class: Option<Offset16<class::Record>>,       // glyphClassDefOffset
        attachments: Option<Offset16<attachment::Records>>, // attachListOffset
        ligatures: Option<Offset16<ligature::Records>>,     // ligCaretListOffset
        mark_class: Option<Offset16<class::Record>>,        // markAttachClassDefOffset
        marks: Option<Offset16<mark::Records>>,             // markGlyphSetsDefOffset
    }
}

table! {
    /// A glyph-definition table of version 1.3.
    pub struct Version1_3 { // GDEFHeader
        major_version: u16 = 1,                             // majorVersion
        minor_version: u16 = 3,                             // minorVersion
        glyph_class: Option<Offset16<class::Record>>,       // glyphClassDefOffset
        attachments: Option<Offset16<attachment::Records>>, // attachListOffset
        ligatures: Option<Offset16<ligature::Records>>,     // ligCaretListOffset
        mark_class: Option<Offset16<class::Record>>,        // markAttachClassDefOffset
        marks: Option<Offset16<mark::Records>>,             // markGlyphSetsDefOffset
        variations: Option<Offset32<Store>>,                // itemVarStoreOffset
    }
}

macro_rules! field(
    ($table:expr, $field:ident) => (
        match $table {
            Table::Version1_0(table) => &table.$field,
            Table::Version1_2(table) => &table.$field,
            Table::Version1_3(table) => &table.$field,
        }
    );
);

impl Table {
    /// Return the glyph classes.
    #[inline]
    pub fn glyph_class(&self) -> Option<&class::Record> {
        field!(self, glyph_class).as_deref()
    }

    /// Return the attachment points.
    #[inline]
    pub fn attachments(&self) -> Option<&attachment::Records> {
        field!(self, attachments).as_deref()
    }

    /// Return the ligature carets.
    #[inline]
    pub fn ligatures(&self) -> Option<&ligature::Records> {
        field!(self, ligatures).as_deref()
    }

    /// Return the mark-attachment classes.
    #[inline]
    pub fn mark_class(&self) -> Option<&class::Record> {
        field!(self, mark_class).as_deref()
    }

    /// Return the mark-glyph sets, which are present as of version 1.2.
    pub fn marks(&self) -> Option<&mark::Records> {
        match self {
            Self::Version1_0(_) => None,
            Self::Version1_2(table) => table.marks.as_deref(),
            Self::Version1_3(table) => table.marks.as_deref(),
        }
    }

    /// Return the item-variation store, which is present as of version 1.3.
    pub fn variations(&self) -> Option<&Store> {
        match self {
            Self::Version1_3(table) => table.variations.as_deref(),
            _ => None,
        }
    }
}

impl crate::value::Read for Table {
    fn read<T: crate::tape::Read>(tape: &mut T) -> Result<Self> {
        Ok(match tape.peek::<u32>()? {
            0x0001_0000 => Self::Version1_0(tape.take()?),
            0x0001_0002 => Self::Version1_2(tape.take()?),
            0x0001_0003 => Self::Version1_3(tape.take()?),
            value => raise!(
                "found an unknown version of the glyph-definition table ({}.{})",
                value >> 16,
                value & 0xffff,
            ),
        })
    }
}

graph! { @read Table }

variants! { Table { Version1_0, Version1_2, Version1_3 } }
