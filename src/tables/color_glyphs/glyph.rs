//! The glyphs.

use truetype::GlyphID;

table! {
    /// A glyph record.
    #[derive(Copy)]
    pub Record { // BaseGlyph
        glyph_id    (GlyphID), // glyphID
        layer_index (u16    ), // firstLayerIndex
        layer_count (u16    ), // numLayers
    }
}
