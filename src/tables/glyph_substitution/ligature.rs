//! Ligatures.

use truetype::GlyphID;

use crate::Result;

table! {
    @write
    /// A ligature record.
    pub Record { // Ligature
        glyph_id    (GlyphID), // ligatureGlyph
        glyph_count (u16    ), // componentCount

        glyph_ids (Vec<GlyphID>) |this, tape| { // componentGlyphIDs
            if this.glyph_count == 0 {
                raise!("found a malformed ligature substitution");
            }
            tape.take_given(this.glyph_count as usize - 1)
        },
    }
}

table! {
    @position
    /// Ligature records.
    pub Records { // LigatureSet
        count (u16), // ligatureCount

        offsets (Vec<u16>) |this, tape, _| { // ligatureOffsets
            tape.take_given(this.count as usize)
        },

        records (Vec<Record>) |this, tape, position| {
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
