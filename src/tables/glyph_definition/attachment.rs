//! Attachments.

use bytewise::offset::Offset16;

use crate::layout::coverage;

table! {
    /// An attachment record.
    pub Record { // AttachPoint
        index_count (u16     ),               // pointCount
        indices     (Vec<u16>) [index_count], // pointIndices
    }
}

table! {
    /// Attachment records.
    pub Records { // AttachList
        coverage (Offset16<coverage::Record>),         // coverageOffset
        count    (u16                       ),         // glyphCount
        records  (Vec<Offset16<Record>>     ) [count], // attachPointOffsets
    }
}
