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
        record_count: u32,    // numBaseGlyphPaintRecords
        #[count(record_count)]
        records: Vec<Record>, // baseGlyphPaintRecords
    }
}
