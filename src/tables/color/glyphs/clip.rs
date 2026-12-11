//! Clips.

use bytewise::offset::Offset24;
use truetype::GlyphID;

use crate::tables::color::glyphs::clip_box;

table! {
    /// Clip records.
    pub struct Records { // ClipList
        format: u8 = 1,       // format
        record_count: u32,    // numClips
        #[count(record_count)]
        records: Vec<Record>, // clips
    }
}

table! {
    /// A clip record.
    #[derive(Copy)]
    pub struct Record { // Clip
        start_glyph_id: GlyphID,              // startGlyphID
        end_glyph_id: GlyphID,                // endGlyphID
        clip_box: Offset24<clip_box::Record>, // clipBoxOffset
    }
}
