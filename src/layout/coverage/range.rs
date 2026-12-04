//! Ranges.

use truetype::GlyphID;

table! {
    @write
    /// A range record of a glyph coverage.
    #[derive(Copy)]
    pub Record { // RangeRecord
        start_glyph_id (GlyphID), // startGlyphID
        end_glyph_id   (GlyphID), // endGlyphID
        index          (u16    ), // startCoverageIndex
    }
}
