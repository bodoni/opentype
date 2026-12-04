//! Ranges.

use truetype::GlyphID;

table! {
    @write
    /// A range record of a glyph class.
    #[derive(Copy)]
    pub Record { // ClassRangeRecord
        start_glyph_id (GlyphID), // startGlyphID
        end_glyph_id   (GlyphID), // endGlyphID
        index          (u16    ), // class
    }
}
