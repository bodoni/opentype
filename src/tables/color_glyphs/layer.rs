//! Layers.

use truetype::GlyphID;

table! {
    /// A layer record.
    #[derive(Copy)]
    pub struct Record { // Layer
        glyph_id: GlyphID,  // glyphID
        palette_index: u16, // paletteIndex
    }
}
