//! Sequences.

use truetype::GlyphID;

table! {
    /// A sequence of substitutes.
    pub struct Record { // Sequence
        glyph_count: u16,        // glyphCount
        #[count(glyph_count)]
        glyph_ids: Vec<GlyphID>, // substituteGlyphIDs
    }
}
