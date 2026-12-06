//! Ranges.

use truetype::GlyphID;

table! {
    /// A range record of a glyph coverage.
    #[derive(Copy)]
    pub struct Record { // RangeRecord
        start_glyph_id: GlyphID, // startGlyphID
        end_glyph_id: GlyphID,   // endGlyphID
        index: u16,              // startCoverageIndex
    }
}
