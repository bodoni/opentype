//! The [glyph definition][1].
//!
//! [1]: https://learn.microsoft.com/en-gb/typography/opentype/spec/gdef

pub mod attachment;
pub mod caret;
pub mod ligature;
pub mod mark;

use std::collections::BTreeSet;

use bytewise::offset::{Offset16, Offset32};
use truetype::glyph::{Mapping, Remap};

use crate::Result;
use crate::layout::class;
use crate::layout::correction::{self, Visit};
use crate::layout::mapping::{aligned, count};
use crate::tables::GlyphPositioning;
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
    pub struct Version1_0 { // GDEF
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
    pub struct Version1_2 { // GDEF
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
    pub struct Version1_3 { // GDEF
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

impl Table {
    /// Drop the delta sets of the item variation store that neither the table nor the given
    /// glyph-positioning table refers to, and renumber the references of both.
    pub fn prune_variations(&mut self, positioning: Option<&mut GlyphPositioning>) {
        let Self::Version1_3(table) = self else {
            return;
        };
        let mut positioning = positioning;
        let mut indices = BTreeSet::new();
        visit(&mut table.ligatures, &mut positioning, &mut |record| {
            if let correction::Record::Variation(value) = record {
                indices.insert((value.outer_index, value.inner_index));
            }
        });
        let Some(store) = table.variations.as_mut() else {
            return;
        };
        let mapping = store.retain(&indices);
        visit(&mut table.ligatures, &mut positioning, &mut |record| {
            if let correction::Record::Variation(value) = record
                && let Some((outer, inner)) = mapping.get(&(value.outer_index, value.inner_index))
            {
                value.outer_index = *outer;
                value.inner_index = *inner;
            }
        });
    }
}

impl Remap for Table {
    fn remap(&mut self, mapping: &Mapping) -> bool {
        // The mark-glyph sets stay, even if empty, since lookups refer to them by index.
        macro_rules! remap(
            ($table:ident) => ({
                classes(&mut $table.glyph_class, mapping);
                if let Some(records) = $table.attachments.as_mut() {
                    let records = &mut **records;
                    aligned(&mut records.coverage, &mut records.records, mapping, |_| true);
                    records.record_count = count(records.records.len());
                    if records.records.is_empty() {
                        $table.attachments = None;
                    }
                }
                if let Some(records) = $table.ligatures.as_mut() {
                    let records = &mut **records;
                    aligned(&mut records.coverage, &mut records.records, mapping, |_| true);
                    records.record_count = count(records.records.len());
                    if records.records.is_empty() {
                        $table.ligatures = None;
                    }
                }
                classes(&mut $table.mark_class, mapping);
            });
        );

        match self {
            Self::Version1_0(table) => remap!(table),
            Self::Version1_2(table) => {
                remap!(table);
                marks(&mut table.marks, mapping);
            }
            Self::Version1_3(table) => {
                remap!(table);
                marks(&mut table.marks, mapping);
            }
        }
        true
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
                value & 0xFFFF,
            ),
        })
    }
}

graph! { @read Table }

variants! { Table { Version1_0, Version1_2, Version1_3 } }

// Remap a class definition, dropping it if no glyph is assigned explicitly.
fn classes(value: &mut Option<Offset16<class::Record>>, mapping: &Mapping) {
    if let Some(record) = value.as_mut() {
        record.remap(mapping);
        if record.iter().next().is_none() {
            *value = None;
        }
    }
}

fn marks(value: &mut Option<Offset16<mark::Records>>, mapping: &Mapping) {
    if let Some(records) = value.as_mut() {
        for coverage in records.coverages.iter_mut() {
            coverage.remap(mapping);
        }
    }
}

fn visit(
    ligatures: &mut Option<Offset16<ligature::Records>>,
    positioning: &mut Option<&mut GlyphPositioning>,
    function: &mut dyn FnMut(&mut correction::Record),
) {
    if let Some(records) = ligatures.as_mut() {
        for record in records.records.iter_mut() {
            record.carets.visit(function);
        }
    }
    if let Some(table) = positioning.as_mut() {
        table.visit(function);
    }
}
