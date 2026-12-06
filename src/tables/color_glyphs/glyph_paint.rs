//! Glyph paints.

use truetype::GlyphID;

table! {
    /// A glyph-paint record.
    #[derive(Copy)]
    pub struct Record { // BaseGlyphPaintRecord
        glyph_id: GlyphID, // glyphID
        paint_offset: u32, // paintOffset
    }
}

table! {
    @read
    /// Glyph-paint records.
    pub struct Records { // BaseGlyphList
        count: u32, // numBaseGlyphPaintRecords

        records: Vec<Record> |this, tape| { // baseGlyphPaintRecords
            (0..this.count).map(|_| tape.take()).collect()
        },
    }
}
