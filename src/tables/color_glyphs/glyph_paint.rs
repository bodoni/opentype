//! Glyph paints.

use truetype::GlyphID;

table! {
    @write
    /// A glyph-paint record.
    #[derive(Copy)]
    pub Record { // BaseGlyphPaintRecord
        glyph_id     (GlyphID), // glyphID
        paint_offset (u32    ), // paintOffset
    }
}

table! {
    /// Glyph-paint records.
    pub Records { // BaseGlyphList
        count (u32), // numBaseGlyphPaintRecords

        records (Vec<Record>) |this, tape| { // baseGlyphPaintRecords
            (0..this.count).map(|_| tape.take()).collect()
        },
    }
}
