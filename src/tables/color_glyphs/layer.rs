//! The layers.

use truetype::GlyphID;

table! {
    /// A layer record.
    #[derive(Copy)]
    pub Record { // Layer
        glyph_id      (GlyphID), // glyphID
        palette_index (u16    ), // paletteIndex
    }
}
