use std::collections::BTreeSet;

use bytewise::offset::Offset16;
use truetype::glyph::{Mapping, Remap};

use crate::layout::class;
use crate::layout::correction::{self, Visit};
use crate::layout::subset::{aligned, count};
use crate::tables::GlyphPositioning;
use crate::tables::glyph::definition::{Table, ligature, mark};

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
        let mapping = store.prune(&indices);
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
