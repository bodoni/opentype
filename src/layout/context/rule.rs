//! Rules.

use bytewise::offset::Offset16;
use truetype::GlyphID;

use crate::layout::context::action;

table! {
    /// Sequence rules.
    pub struct Records { // SequenceRuleSet
        record_count: u16,              // seqRuleCount
        #[count(record_count)]
        records: Vec<Offset16<Record>>, // seqRuleOffsets
    }
}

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
    /// Class sequence rules.
    pub struct ClassRecords { // ClassSequenceRuleSet
        record_count: u16,                   // classSeqRuleCount
        #[count(record_count)]
        records: Vec<Offset16<ClassRecord>>, // classSeqRuleOffsets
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
    /// Chained sequence rules.
    pub struct ChainedRecords { // ChainedSequenceRuleSet
        record_count: u16,                     // chainedSeqRuleCount
        #[count(record_count)]
        records: Vec<Offset16<ChainedRecord>>, // chainedSeqRuleOffsets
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
    /// Chained class sequence rules.
    pub struct ChainedClassRecords { // ChainedClassSequenceRuleSet
        record_count: u16,                          // chainedClassSeqRuleCount
        #[count(record_count)]
        records: Vec<Offset16<ChainedClassRecord>>, // chainedClassSeqRuleOffsets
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
