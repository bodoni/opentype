//! Marks.

use crate::Result;
use crate::layout::coverage;

table! {
    @position
    /// Sets of marks.
    pub Records { // MarkGlyphSets
        format (u16) = { 1 }, // format
        count  (u16), // markGlyphSetCount

        coverage_offsets (Vec<u32>) |this, tape, _| { // coverageOffsets
            tape.take_given(this.count as usize)
        },

        coverages (Vec<coverage::Record>) |this, tape, position| {
            jump_take!(tape, position, this.count, this.coverage_offsets)
        },
    }
}

impl crate::value::Write for Records {
    fn write<T: crate::tape::Write>(&self, tape: &mut T) -> Result<()> {
        // The count and the offsets are computed, and the coverages follow the offsets.
        let coverages = self
            .coverages
            .iter()
            .map(crate::value::Write::to_bytes)
            .collect::<Result<Vec<_>>>()?;
        let (offsets, coverages) = crate::offset::arrange(2 + 2 + 4 * coverages.len(), coverages);
        tape.give(&self.format)?;
        tape.give(&crate::offset::narrow(offsets.len())?)?;
        for offset in offsets {
            tape.give(&crate::offset::widen(offset)?)?;
        }
        for coverage in coverages {
            tape.give_bytes(&coverage)?;
        }
        Ok(())
    }
}
