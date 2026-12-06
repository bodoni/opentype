//! Attachments.

use bytewise::offset::Offset16;

use crate::layout::coverage;

table! {
    /// An attachment record.
    pub struct Record { // AttachPoint
        index_count: u16,  // pointCount
        #[count(index_count)]
        indices: Vec<u16>, // pointIndices
    }
}

table! {
    /// Attachment records.
    pub struct Records { // AttachList
        coverage: Offset16<coverage::Record>, // coverageOffset
        record_count: u16,                    // glyphCount
        #[count(record_count)]
        records: Vec<Offset16<Record>>,       // attachPointOffsets
    }
}
