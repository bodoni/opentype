//! Ligatures.

use truetype::GlyphID;

use bytewise::offset::Offset16;

table! {
    /// A ligature record.
    pub struct Record { // Ligature
        glyph_id: GlyphID,       // ligatureGlyph
        glyph_count: u16,        // componentCount
        #[count(glyph_count - 1)]
        glyph_ids: Vec<GlyphID>, // componentGlyphIDs
    }
}

table! {
    /// Ligature records.
    pub struct Records { // LigatureSet
        record_count: u16,              // ligatureCount
        #[count(record_count)]
        records: Vec<Offset16<Record>>, // ligatureOffsets
    }
}
