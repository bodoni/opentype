//! The item variation store.

#[cfg(test)]
mod tests;

use bytewise::offset::Offset32;

use crate::variations::region;

/// The index of a delta set referring to no variation.
pub const NO_VARIATION: (u16, u16) = (0xffff, 0xffff);

table! {
    /// An item variation store.
    pub struct Store { // ItemVariationStore
        format: u16 = 1,                    // format
        regions: Offset32<region::Records>, // variationRegionListOffset
        record_count: u16,                  // itemVariationDataCount
        #[count(record_count)]
        records: Vec<Offset32<Record>>,     // itemVariationDataOffsets
    }
}

table! {
    /// A record of an item variation store.
    pub struct Record { // ItemVariationData
        item_count: u16,          // itemCount
        word_delta_count: u16,    // wordDeltaCount
        region_index_count: u16,  // regionIndexCount
        #[count(region_index_count)]
        region_indices: Vec<u16>, // regionIndexes

        deltas: Vec<u8> |this, tape| { // deltaSets
            tape.take_given(this.item_count as usize * this.size())
        },
    }
}

impl Store {
    /// Return the record and the deltas of a delta set given its outer and inner indices.
    pub fn get(&self, outer: u16, inner: u16) -> Option<(&Record, &[u8])> {
        let record = self.records.get(outer as usize)?;
        let size = record.size();
        let start = inner as usize * size;
        record
            .deltas
            .get(start..start + size)
            .map(|deltas| (&**record, deltas))
    }
}

impl Record {
    // Return the size of a delta set in bytes. With the high bit of the word count set, words take
    // 32 bits and other deltas 16 instead of 16 and 8.
    pub(crate) fn size(&self) -> usize {
        let word_count = (self.word_delta_count & 0x7fff) as usize;
        let factor = if self.word_delta_count & 0x8000 > 0 {
            2
        } else {
            1
        };
        factor * (word_count + self.region_index_count as usize)
    }
}
