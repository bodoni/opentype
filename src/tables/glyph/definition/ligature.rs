//! Ligatures.

use bytewise::offset::Offset16;

use crate::layout::coverage;
use crate::tables::glyph::definition::caret;

table! {
    /// A ligature record.
    pub struct Record { // LigGlyph
        caret_count: u16,                     // caretCount
        #[count(caret_count)]
        carets: Vec<Offset16<caret::Record>>, // caretValueOffsets
    }
}

table! {
    /// Ligature records.
    pub struct Records { // LigCaretList
        coverage: Offset16<coverage::Record>, // coverageOffset
        record_count: u16,                    // ligGlyphCount
        #[count(record_count)]
        records: Vec<Offset16<Record>>,       // ligGlyphOffsets
    }
}
