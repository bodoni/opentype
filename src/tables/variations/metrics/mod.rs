//! The [metrics-variations table][1].
//!
//! [1]: https://learn.microsoft.com/en-us/typography/opentype/spec/mvar

#[cfg(test)]
mod tests;

use bytewise::offset::Offset16;
use truetype::Tag;

use crate::variations::item::Store;

const RECORD_SIZE: u16 = 8;

table! {
    /// A metrics-variations table.
    pub struct Table { // 'MVAR' header
        major_version: u16 = 1,              // majorVersion
        minor_version: u16 = 0,              // minorVersion
        reserved: u16 = 0,                   // reserved
        record_size: u16,                    // valueRecordSize

        record_count: u16 |this, tape| { // valueRecordCount
            let value = tape.take()?;
            if !is_valid(this.record_size, value) {
                raise!(
                    "found a malformed metrics-variations table with record size {}",
                    this.record_size,
                );
            }
            Ok(value)
        },

        variations: Option<Offset16<Store>>, // itemVariationStoreOffset
        #[count(record_count)]
        records: Vec<Record>,                // valueRecords
    }
}

table! {
    /// A record of a metrics-variations table.
    #[derive(Copy)]
    pub struct Record { // ValueRecord
        tag: Tag,         // valueTag
        outer_index: u16, // deltaSetOuterIndex
        inner_index: u16, // deltaSetInnerIndex
    }
}

impl Table {
    /// Compute the delta of a metric given its tag and normalized coordinates.
    ///
    /// The result is none when the metric does not vary, that is, when it has no record, or when
    /// its record refers to no delta set.
    pub fn get<T: Into<Tag>>(&self, tag: T, coordinates: &[f32]) -> Option<f32> {
        let tag = tag.into();
        let record = self.records.iter().find(|record| record.tag == tag)?;
        self.variations
            .as_ref()?
            .evaluate(record.outer_index, record.inner_index, coordinates)
    }
}

// Check if the size of records is the one of this version of the table.
#[allow(unused_variables)]
fn is_valid(record_size: u16, record_count: u16) -> bool {
    #[cfg(feature = "ignore-invalid-record-sizes")]
    if record_size == 0 && record_count == 0 {
        return true;
    }
    record_size == RECORD_SIZE
}
