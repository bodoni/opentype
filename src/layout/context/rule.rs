//! Rules.

use truetype::GlyphID;

use crate::Result;
use crate::layout::context::action;

table! {
    @write
    /// A sequence rule.
    pub Record { // SequenceRule
        glyph_count  (u16), // glyphCount
        action_count (u16), // seqLookupCount

        glyph_ids (Vec<GlyphID>) |this, tape| { // inputSequence
            if this.glyph_count == 0 {
                raise!("found a malformed sequence rule");
            }
            tape.take_given(this.glyph_count as usize - 1)
        },

        actions (Vec<action::Record>) |this, tape| { // seqLookupRecords
            tape.take_given(this.action_count as usize)
        },
    }
}

table! {
    @position
    /// Sequence rules.
    pub Records { // SequenceRuleSet
        count (u16), // seqRuleCount

        offsets (Vec<u16>) |this, tape, _| { // seqRuleOffsets
            tape.take_given(this.count as usize)
        },

        records (Vec<Record>) |this, tape, position| {
            jump_take!(tape, position, this.count, this.offsets)
        },
    }
}

table! {
    @write
    /// A class sequence rule.
    pub ClassRecord { // ClassSequenceRule
        glyph_count  (u16), // glyphCount
        action_count (u16), // seqLookupCount

        indices (Vec<u16>) |this, tape| { // inputSequence
            if this.glyph_count == 0 {
                raise!("found a malformed class sequence rule");
            }
            tape.take_given(this.glyph_count as usize - 1)
        },

        actions (Vec<action::Record>) |this, tape| { // seqLookupRecords
            tape.take_given(this.action_count as usize)
        },
    }
}

table! {
    @position
    /// Class sequence rules.
    pub ClassRecords { // ClassSequenceRuleSet
        count (u16), // classSeqRuleCount

        offsets (Vec<u16>) |this, tape, _| { // classSeqRuleOffsets
            tape.take_given(this.count as usize)
        },

        records (Vec<ClassRecord>) |this, tape, position| {
            jump_take!(tape, position, this.count, this.offsets)
        },
    }
}

table! {
    @write
    /// A chained sequence rule.
    pub ChainedRecord { // ChainedSequenceRule
        backward_glyph_count (u16), // backtrackGlyphCount

        backward_glyph_ids (Vec<GlyphID>) |this, tape| { // backtrackSequence
            tape.take_given(this.backward_glyph_count as usize)
        },

        glyph_count (u16), // inputGlyphCount

        glyph_ids (Vec<GlyphID>) |this, tape| { // inputSequence
            if this.glyph_count == 0 {
                raise!("found a malformed chained sequence rule");
            }
            tape.take_given(this.glyph_count as usize - 1)
        },

        forward_glyph_count (u16), // lookaheadGlyphCount

        forward_glyph_ids (Vec<GlyphID>) |this, tape| { // lookaheadSequence
            tape.take_given(this.forward_glyph_count as usize)
        },

        action_count (u16), // seqLookupCount

        actions (Vec<action::Record>) |this, tape| { // seqLookupRecords
            tape.take_given(this.action_count as usize)
        },
    }
}

table! {
    @position
    /// Chained sequence rules.
    pub ChainedRecords { // ChainedSequenceRuleSet
        count (u16), // chainedSeqRuleCount

        offsets (Vec<u16>) |this, tape, _| { // chainedSeqRuleOffsets
            tape.take_given(this.count as usize)
        },

        records (Vec<ChainedRecord>) |this, tape, position| {
            jump_take!(tape, position, this.count, this.offsets)
        },
    }
}

table! {
    @write
    /// A chained class sequence rule.
    pub ChainedClassRecord { // ChainedClassSequenceRule
        backward_glyph_count (u16), // backtrackGlyphCount

        backward_indices (Vec<u16>) |this, tape| { // backtrackSequence
            tape.take_given(this.backward_glyph_count as usize)
        },

        glyph_count (u16), // inputGlyphCount

        indices (Vec<u16>) |this, tape| { // inputSequence
            if this.glyph_count == 0 {
                raise!("found a malformed chained class sequence rule");
            }
            tape.take_given(this.glyph_count as usize - 1)
        },

        forward_glyph_count (u16), // lookaheadGlyphCount

        forward_indices (Vec<u16>) |this, tape| { // lookaheadSequence
            tape.take_given(this.forward_glyph_count as usize)
        },

        action_count (u16), // seqLookupCount

        actions (Vec<action::Record>) |this, tape| { // seqLookupRecords
            tape.take_given(this.action_count as usize)
        },
    }
}

table! {
    @position
    /// Chained class sequence rules.
    pub ChainedClassRecords { // ChainedClassSequenceRuleSet
        count (u16), // chainedClassSeqRuleCount

        offsets (Vec<u16>) |this, tape, _| { // chainedClassSeqRuleOffsets
            tape.take_given(this.count as usize)
        },

        records (Vec<ChainedClassRecord>) |this, tape, position| {
            jump_take!(tape, position, this.count, this.offsets)
        },
    }
}

impl crate::value::Write for Records {
    #[inline]
    fn write<T: crate::tape::Write>(&self, tape: &mut T) -> Result<()> {
        crate::offset::list(tape, &self.records.iter().map(Some).collect::<Vec<_>>())
    }
}

impl crate::value::Write for ClassRecords {
    #[inline]
    fn write<T: crate::tape::Write>(&self, tape: &mut T) -> Result<()> {
        crate::offset::list(tape, &self.records.iter().map(Some).collect::<Vec<_>>())
    }
}

impl crate::value::Write for ChainedRecords {
    #[inline]
    fn write<T: crate::tape::Write>(&self, tape: &mut T) -> Result<()> {
        crate::offset::list(tape, &self.records.iter().map(Some).collect::<Vec<_>>())
    }
}

impl crate::value::Write for ChainedClassRecords {
    #[inline]
    fn write<T: crate::tape::Write>(&self, tape: &mut T) -> Result<()> {
        crate::offset::list(tape, &self.records.iter().map(Some).collect::<Vec<_>>())
    }
}
