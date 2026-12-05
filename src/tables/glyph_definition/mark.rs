//! Marks.

use bytewise::offset::Offset32;

use crate::layout::coverage;

table! {
    /// Sets of marks.
    pub Records { // MarkGlyphSets
        format    (u16                            ) = { 1 }, // format
        count     (u16                            ),         // markGlyphSetCount
        coverages (Vec<Offset32<coverage::Record>>) [count], // coverageOffsets
    }
}
