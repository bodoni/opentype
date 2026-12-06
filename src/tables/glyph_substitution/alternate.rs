//! Alternates.

use truetype::GlyphID;

table! {
    /// A set of alternates.
    pub struct Record { // AlternateSet
        glyph_count: u16,        // glyphCount
        #[count(glyph_count)]
        glyph_ids: Vec<GlyphID>, // alternateGlyphIDs
    }
}
