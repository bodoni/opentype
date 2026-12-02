//! The attachments.

use crate::layout::coverage;

table! {
    /// An attachment record.
    pub Record { // AttachPoint
        index_count (u16), // pointCount

        indices (Vec<u16>) |this, tape| { // pointIndices
            tape.take_given(this.index_count as usize)
        },
    }
}

table! {
    @position
    /// Attachment records.
    pub Records { // AttachList
        coverage_offset (u16), // coverageOffset
        count           (u16), // glyphCount

        offsets (Vec<u16>) |this, tape, _| { // attachPointOffsets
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
