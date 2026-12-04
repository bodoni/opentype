//! Layers.

use truetype::GlyphID;

table! {
    @write
    /// A layer record.
    #[derive(Copy)]
    pub Record { // Layer
        glyph_id      (GlyphID), // glyphID
        palette_index (u16    ), // paletteIndex
    }
}
