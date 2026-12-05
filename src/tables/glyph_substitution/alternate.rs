//! Alternates.

use truetype::GlyphID;

table! {
    /// A set of alternates.
    pub Record { // AlternateSet
        glyph_count (u16         ),               // glyphCount
        glyph_ids   (Vec<GlyphID>) [glyph_count], // alternateGlyphIDs
    }
}
