//! Attachments.

use crate::Result;
use crate::layout::coverage;

table! {
    @write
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

impl crate::value::Write for Records {
    fn write<T: crate::tape::Write>(&self, tape: &mut T) -> Result<()> {
        // The count and the offsets are computed, and the coverage and the records follow the
        // offsets in this order.
        let coverage = crate::value::Write::to_bytes(&self.coverage)?;
        let records = self
            .records
            .iter()
            .map(crate::value::Write::to_bytes)
            .collect::<Result<Vec<_>>>()?;
        let start = 2 + 2 + 2 * records.len();
        let (offsets, records) = crate::offset::arrange(start + coverage.len(), records);
        tape.give(&crate::offset::narrow(start)?)?;
        tape.give(&crate::offset::narrow(offsets.len())?)?;
        for offset in offsets {
            tape.give(&crate::offset::narrow(offset)?)?;
        }
        tape.give_bytes(&coverage)?;
        for record in records {
            tape.give_bytes(&record)?;
        }
        Ok(())
    }
}
