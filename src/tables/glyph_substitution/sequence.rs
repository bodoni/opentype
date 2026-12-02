//! The sequences.

use truetype::GlyphID;

table! {
    /// A sequence of substitutes.
    pub Sequence { // Sequence
        glyph_count (u16), // glyphCount

        glyph_ids (Vec<GlyphID>) |this, tape| { // substituteGlyphIDs
            tape.take_given(this.glyph_count as usize)
        },
    }
}
