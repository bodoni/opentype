//! Ligatures.

use truetype::GlyphID;

use bytewise::offset::Offset16;

table! {
    /// A ligature record.
    pub struct Record { // Ligature
        glyph_id: GlyphID, // ligatureGlyph
        glyph_count: u16,  // componentCount

        glyph_ids: Vec<GlyphID> |this, tape| { // componentGlyphIDs
            if this.glyph_count == 0 {
                raise!("found a malformed ligature substitution");
            }
            tape.take_given(this.glyph_count as usize - 1)
        },
    }
}

table! {
    /// Ligature records.
    pub struct Records { // LigatureSet
        count: u16,                     // ligatureCount
        #[count(count)]
        records: Vec<Offset16<Record>>, // ligatureOffsets
    }
}
