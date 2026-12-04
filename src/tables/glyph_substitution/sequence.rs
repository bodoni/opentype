//! Sequences.

use truetype::GlyphID;

table! {
    @write
    /// A sequence of substitutes.
    pub Record { // Sequence
        glyph_count (u16), // glyphCount

        glyph_ids (Vec<GlyphID>) |this, tape| { // substituteGlyphIDs
            tape.take_given(this.glyph_count as usize)
        },
    }
}
