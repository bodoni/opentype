//! Ligatures.

use crate::Result;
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

impl crate::value::Write for Record {
    fn write<T: crate::tape::Write>(&self, tape: &mut T) -> Result<()> {
        // The count and the offsets are computed, and the carets follow the offsets.
        let carets = self
            .carets
            .iter()
            .map(crate::value::Write::to_bytes)
            .collect::<Result<Vec<_>>>()?;
        let (offsets, carets) = crate::offset::arrange(2 + 2 * carets.len(), carets);
        tape.give(&crate::offset::narrow(offsets.len())?)?;
        for offset in offsets {
            tape.give(&crate::offset::narrow(offset)?)?;
        }
        for caret in carets {
            tape.give_bytes(&caret)?;
        }
        Ok(())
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
