//! Rules.

use bytewise::offset::Offset16;
use truetype::GlyphID;
use truetype::glyph::{Mapping, Remap};

use crate::layout::class::Classes;
use crate::layout::context::action;
use crate::layout::mapping::count;

table! {
    /// A sequence rule.
    pub struct Record { // SequenceRule
        glyph_count: u16,             // glyphCount
        action_count: u16,            // seqLookupCount
        #[count(glyph_count - 1)]
        glyph_ids: Vec<GlyphID>,      // inputSequence
        #[count(action_count)]
        actions: Vec<action::Record>, // seqLookupRecords
    }
}

table! {
    /// Sequence rules.
    pub struct Records { // SequenceRuleSet
        record_count: u16,              // seqRuleCount
        #[count(record_count)]
        records: Vec<Offset16<Record>>, // seqRuleOffsets
    }
}

table! {
    /// A class sequence rule.
    pub struct ClassRecord { // ClassSequenceRule
        glyph_count: u16,             // glyphCount
        action_count: u16,            // seqLookupCount
        #[count(glyph_count - 1)]
        indices: Vec<u16>,            // inputSequence
        #[count(action_count)]
        actions: Vec<action::Record>, // seqLookupRecords
    }
}

table! {
    /// Class sequence rules.
    pub struct ClassRecords { // ClassSequenceRuleSet
        record_count: u16,                   // classSeqRuleCount
        #[count(record_count)]
        records: Vec<Offset16<ClassRecord>>, // classSeqRuleOffsets
    }
}

table! {
    /// A chained sequence rule.
    pub struct ChainedRecord { // ChainedSequenceRule
        backward_glyph_count: u16,        // backtrackGlyphCount
        #[count(backward_glyph_count)]
        backward_glyph_ids: Vec<GlyphID>, // backtrackSequence
        glyph_count: u16,                 // inputGlyphCount
        #[count(glyph_count - 1)]
        glyph_ids: Vec<GlyphID>,          // inputSequence
        forward_glyph_count: u16,         // lookaheadGlyphCount
        #[count(forward_glyph_count)]
        forward_glyph_ids: Vec<GlyphID>,  // lookaheadSequence
        action_count: u16,                // seqLookupCount
        #[count(action_count)]
        actions: Vec<action::Record>,     // seqLookupRecords
    }
}

table! {
    /// Chained sequence rules.
    pub struct ChainedRecords { // ChainedSequenceRuleSet
        record_count: u16,                     // chainedSeqRuleCount
        #[count(record_count)]
        records: Vec<Offset16<ChainedRecord>>, // chainedSeqRuleOffsets
    }
}

table! {
    /// A chained class sequence rule.
    pub struct ChainedClassRecord { // ChainedClassSequenceRule
        backward_glyph_count: u16,    // backtrackGlyphCount
        #[count(backward_glyph_count)]
        backward_indices: Vec<u16>,   // backtrackSequence
        glyph_count: u16,             // inputGlyphCount
        #[count(glyph_count - 1)]
        indices: Vec<u16>,            // inputSequence
        forward_glyph_count: u16,     // lookaheadGlyphCount
        #[count(forward_glyph_count)]
        forward_indices: Vec<u16>,    // lookaheadSequence
        action_count: u16,            // seqLookupCount
        #[count(action_count)]
        actions: Vec<action::Record>, // seqLookupRecords
    }
}

table! {
    /// Chained class sequence rules.
    pub struct ChainedClassRecords { // ChainedClassSequenceRuleSet
        record_count: u16,                          // chainedClassSeqRuleCount
        #[count(record_count)]
        records: Vec<Offset16<ChainedClassRecord>>, // chainedClassSeqRuleOffsets
    }
}

impl Remap for Record {
    #[inline]
    fn remap(&mut self, mapping: &Mapping) -> bool {
        // The rule is dropped if any of its glyphs is dropped.
        sequence(&mut self.glyph_ids, mapping)
    }
}

impl Remap for Records {
    fn remap(&mut self, mapping: &Mapping) -> bool {
        self.records.retain_mut(|record| record.remap(mapping));
        self.record_count = count(self.records.len());
        !self.records.is_empty()
    }
}

impl Remap for ChainedRecord {
    fn remap(&mut self, mapping: &Mapping) -> bool {
        // The rule is dropped if any of its glyphs is dropped.
        sequence(&mut self.backward_glyph_ids, mapping)
            && sequence(&mut self.glyph_ids, mapping)
            && sequence(&mut self.forward_glyph_ids, mapping)
    }
}

impl Remap for ChainedRecords {
    fn remap(&mut self, mapping: &Mapping) -> bool {
        self.records.retain_mut(|record| record.remap(mapping));
        self.record_count = count(self.records.len());
        !self.records.is_empty()
    }
}

impl ClassRecords {
    // Renumber the classes of the rules, dropping those referring to dropped classes, and
    // return whether any rule remains.
    pub(crate) fn remap_classes(&mut self, classes: &Classes) -> bool {
        self.records
            .retain_mut(|record| renumber(&mut record.indices, classes));
        self.record_count = count(self.records.len());
        !self.records.is_empty()
    }
}

impl ChainedClassRecords {
    // Renumber the classes of the rules, dropping those referring to dropped classes, and
    // return whether any rule remains.
    pub(crate) fn remap_classes(
        &mut self,
        backward: &Classes,
        classes: &Classes,
        forward: &Classes,
    ) -> bool {
        self.records.retain_mut(|record| {
            renumber(&mut record.backward_indices, backward)
                && renumber(&mut record.indices, classes)
                && renumber(&mut record.forward_indices, forward)
        });
        self.record_count = count(self.records.len());
        !self.records.is_empty()
    }
}

// Renumber classes unless any of them is dropped.
fn renumber(indices: &mut Vec<u16>, classes: &Classes) -> bool {
    match indices
        .iter()
        .map(|index| classes.get(index).copied())
        .collect::<Option<Vec<_>>>()
    {
        Some(values) => {
            *indices = values;
            true
        }
        _ => false,
    }
}

// Remap a sequence of glyphs unless any of them is dropped.
fn sequence(glyph_ids: &mut Vec<GlyphID>, mapping: &Mapping) -> bool {
    match glyph_ids
        .iter()
        .map(|glyph_id| mapping.get(*glyph_id))
        .collect::<Option<Vec<_>>>()
    {
        Some(values) => {
            *glyph_ids = values;
            true
        }
        _ => false,
    }
}
