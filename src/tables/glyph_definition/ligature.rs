//! Ligatures.

use bytewise::offset::Offset16;

use crate::layout::coverage;
use crate::tables::glyph_definition::caret;

table! {
    /// A ligature record.
    pub Record { // LigGlyph
        caret_count (u16                         ),               // caretCount
        carets      (Vec<Offset16<caret::Record>>) [caret_count], // caretValueOffsets
    }
}

table! {
    /// Ligature records.
    pub Records { // LigCaretList
        coverage (Offset16<coverage::Record>),         // coverageOffset
        count    (u16                       ),         // ligGlyphCount
        records  (Vec<Offset16<Record>>     ) [count], // ligGlyphOffsets
    }
}
