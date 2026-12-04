//! Glyphs.

use truetype::GlyphID;

table! {
    @write
    /// A glyph record.
    #[derive(Copy)]
    pub Record { // BaseGlyph
        glyph_id    (GlyphID), // glyphID
        layer_index (u16    ), // firstLayerIndex
        layer_count (u16    ), // numLayers
    }
}
