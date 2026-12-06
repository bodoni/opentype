//! The item variation store.

use std::collections::{BTreeMap, BTreeSet};

use bytewise::offset::Offset32;

use crate::layout::mapping::count;
use crate::variations::region;

table! {
    /// An item variation store.
    pub struct Store { // ItemVariationStore
        format: u16 = 1,                    // format
        regions: Offset32<region::Records>, // offsetToVariationRegionList
        record_count: u16,                  // itemVariationDataCount
        #[count(record_count)]
        records: Vec<Offset32<Record>>,     // itemVariationDataOffsets
    }
}

table! {
    /// A record of an item variation store.
    pub struct Record { // ItemVariationData
        item_count: u16,          // itemCount
        short_delta_count: u16,   // shortDeltaCount
        region_count: u16,        // regionCount
        #[count(region_count)]
        region_indices: Vec<u16>, // regionIndices

        deltas: Vec<u8> |this, tape| { // deltaSets
            tape.take_given(this.item_count as usize * this.size())
        },
    }
}

/// The index of a delta set referring to no variation.
pub const NO_VARIATION: (u16, u16) = (0xFFFF, 0xFFFF);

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

    /// Keep only the delta sets with the given outer and inner indices, and return a mapping from
    /// their original indices to the new ones.
    ///
    /// Records left with no delta sets are dropped. The index referring to no variation maps to
    /// itself.
    pub fn retain(&mut self, indices: &BTreeSet<(u16, u16)>) -> BTreeMap<(u16, u16), (u16, u16)> {
        let mut mapping = BTreeMap::from([(NO_VARIATION, NO_VARIATION)]);
        let mut records = Vec::with_capacity(self.records.len());
        for (outer, mut record) in std::mem::take(&mut self.records).into_iter().enumerate() {
            let size = record.size();
            let mut deltas = vec![];
            let mut inner_count = 0;
            for (outer, inner) in indices.range((outer as u16, 0)..=(outer as u16, u16::MAX)) {
                let start = *inner as usize * size;
                let Some(value) = record.deltas.get(start..start + size) else {
                    continue;
                };
                deltas.extend_from_slice(value);
                mapping.insert((*outer, *inner), (records.len() as u16, inner_count));
                inner_count += 1;
            }
            if inner_count > 0 {
                record.item_count = inner_count;
                record.deltas = deltas;
                records.push(record);
            }
        }
        self.record_count = count(records.len());
        self.records = records;
        mapping
    }
}

impl Record {
    // Return the size of a delta set in bytes. The high bit of the count of word deltas indicates
    // that words are 32 bits and other deltas 16 bits long instead of 16 and 8, respectively.
    fn size(&self) -> usize {
        let word_count = (self.short_delta_count & 0x7FFF) as usize;
        let factor = if self.short_delta_count & 0x8000 > 0 {
            2
        } else {
            1
        };
        factor * (word_count + self.region_count as usize)
    }
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use super::Store;
    use crate::value::Read;

    macro_rules! ok(($result:expr) => ($result.unwrap()));

    #[test]
    #[rustfmt::skip]
    fn read() {
        let table = ok!(Store::read(&mut Cursor::new(vec![
            0, 1, // format
            0, 0, 0, 51, // offsetToVariationRegionList
            0, 2, // itemVariationDataCount
            0, 0, 0, 16, 0, 0, 0, 38, // itemVariationDataOffsets
            // Long words: two items with one 32-bit and one 16-bit delta each.
            0, 2, 0x80, 1, 0, 2, 0, 0, 0, 1,
            0xFF, 0xFF, 0xFF, 0xFF, 0, 1,
            0, 0, 0, 2, 0xFF, 0xFE,
            // Short words: one item with one 16-bit and one 8-bit delta.
            0, 1, 0, 1, 0, 2, 0, 0, 0, 1,
            0xFF, 0xFF, 3,
            // No regions.
            0, 0, 0, 0,
        ])));
        assert_eq!(table.records.len(), 2);
        assert_eq!(table.records[0].short_delta_count, 0x8001);
        assert_eq!(table.records[0].deltas.len(), 12);
        assert_eq!(table.records[1].deltas.len(), 3);
    }

    #[test]
    #[rustfmt::skip]
    fn retain() {
        let table = ok!(Store::read(&mut Cursor::new(vec![
            0, 1, // format
            0, 0, 0, 48, // offsetToVariationRegionList
            0, 2, // itemVariationDataCount
            0, 0, 0, 16, 0, 0, 0, 35, // itemVariationDataOffsets
            // Three items with one 16-bit and one 8-bit delta each.
            0, 3, 0, 1, 0, 2, 0, 0, 0, 1,
            0, 1, 2,
            0, 3, 4,
            0, 5, 6,
            // One item with one 16-bit and one 8-bit delta.
            0, 1, 0, 1, 0, 2, 0, 0, 0, 1,
            0, 7, 8,
            // No regions.
            0, 0, 0, 0,
        ])));

        let mut other = table.clone();
        let mapping = other.retain(&[(0, 2), (1, 0), (0, 0)].into());
        assert_eq!(mapping[&(0, 0)], (0, 0));
        assert_eq!(mapping[&(0, 2)], (0, 1));
        assert_eq!(mapping[&(1, 0)], (1, 0));
        assert_eq!(mapping[&super::NO_VARIATION], super::NO_VARIATION);
        assert_eq!(other.records[0].item_count, 2);
        assert_eq!(other.get(0, 1).map(|(_, deltas)| deltas), Some(&[0, 5, 6][..]));

        let mut other = table.clone();
        let mapping = other.retain(&[(1, 0)].into());
        assert_eq!(mapping[&(1, 0)], (0, 0));
        assert_eq!(other.records.len(), 1);
        assert_eq!(other.get(0, 0).map(|(_, deltas)| deltas), Some(&[0, 7, 8][..]));
    }
}
