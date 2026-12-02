//! The alternates.

use truetype::GlyphID;

table! {
    /// A set of alternates.
    pub Set { // AlternateSet
        glyph_count (u16), // glyphCount

        glyph_ids (Vec<GlyphID>) |this, tape| { // alternateGlyphIDs
            tape.take_given(this.glyph_count as usize)
        },
    }
}
