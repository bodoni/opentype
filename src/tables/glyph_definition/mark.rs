//! The marks.

use crate::layout::Coverage;

table! {
    @position
    /// Sets of marks.
    pub Records { // MarkGlyphSets
        format (u16) = { 1 }, // format
        count  (u16), // markGlyphSetCount

        coverage_offsets (Vec<u32>) |this, tape, _| { // coverageOffsets
            tape.take_given(this.count as usize)
        },

        coverages (Vec<Coverage>) |this, tape, position| {
            jump_take!(tape, position, this.count, this.coverage_offsets)
        },
    }
}
