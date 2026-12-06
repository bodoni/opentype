//! Marks.

use bytewise::offset::Offset32;

use crate::layout::coverage;

table! {
    /// Sets of marks.
    pub struct Records { // MarkGlyphSets
        format: u16 = 1,                            // format
        coverage_count: u16,                        // markGlyphSetCount
        #[count(coverage_count)]
        coverages: Vec<Offset32<coverage::Record>>, // coverageOffsets
    }
}
