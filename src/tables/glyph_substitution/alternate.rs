//! Alternates.

use truetype::GlyphID;

table! {
    @write
    /// A set of alternates.
    pub Record { // AlternateSet
        glyph_count (u16), // glyphCount

        glyph_ids (Vec<GlyphID>) |this, tape| { // alternateGlyphIDs
            tape.take_given(this.glyph_count as usize)
        },
    }
}
