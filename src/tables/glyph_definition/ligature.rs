//! The ligatures.

use crate::layout::coverage;
use crate::tables::glyph_definition::caret;

table! {
    @position
    /// A ligature record.
    pub Record { // LigGlyph
        caret_count (u16), // caretCount

        caret_offsets (Vec<u16>) |this, tape, _| { // caretValueOffsets
            tape.take_given(this.caret_count as usize)
        },

        carets (Vec<caret::Record>) |this, tape, position| {
            jump_take!(tape, position, this.caret_count, this.caret_offsets)
        },
    }
}

table! {
    @position
    /// Ligature records.
    pub Records { // LigCaretList
        coverage_offset (u16), // coverageOffset
        count           (u16), // ligGlyphCount

        offsets (Vec<u16>) |this, tape, _| { // ligGlyphOffsets
            tape.take_given(this.count as usize)
        },

        coverage (coverage::Record) |this, tape, position| {
            jump_take!(tape, position, this.coverage_offset)
        },

        records (Vec<Record>) |this, tape, position| {
            jump_take!(tape, position, this.count, this.offsets)
        },
    }
}
