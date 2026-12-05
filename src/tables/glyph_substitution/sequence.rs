//! Sequences.

use truetype::GlyphID;

table! {
    /// A sequence of substitutes.
    pub Record { // Sequence
        glyph_count (u16         ),               // glyphCount
        glyph_ids   (Vec<GlyphID>) [glyph_count], // substituteGlyphIDs
    }
}
