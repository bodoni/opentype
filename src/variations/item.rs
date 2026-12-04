//! The item variation store.

use crate::Result;
use crate::variations::region;

table! {
    @position
    /// An item variation store.
    pub Store { // ItemVariationStore
        format        (u16) = { 1 }, // format
        region_offset (u32), // offsetToVariationRegionList
        count         (u16), // itemVariationDataCount

        offsets (Vec<u32>) |this, tape, _| { // itemVariationDataOffsets
            tape.take_given(this.count as usize)
        },

        regions (region::Records) |this, tape, position| { // variationRegionList
            jump_take!(tape, position, this.region_offset)
        },

        records (Vec<Record>) |this, tape, position| { // itemVariationData
            jump_take!(tape, position, this.count, this.offsets)
        },
    }
}

table! {
    @write
    /// A record of an item variation store.
    pub Record { // ItemVariationData
        item_count        (u16), // itemCount
        short_delta_count (u16), // shortDeltaCount
        region_count      (u16), // regionCount

        region_indices (Vec<u16>) |this, tape| { // regionIndices
            tape.take_given(this.region_count as usize)
        },

        deltas (Vec<u8>) |this, tape| { // deltaSets
            // The high bit of the count of word deltas indicates that words are 32 bits and other
            // deltas 16 bits long instead of 16 and 8, respectively.
            let word_count = (this.short_delta_count & 0x7FFF) as usize;
            let factor = if this.short_delta_count & 0x8000 > 0 { 2 } else { 1 };
            let size = factor * (word_count + this.region_count as usize);
            tape.take_given(this.item_count as usize * size)
        },
    }
}

impl crate::value::Write for Store {
    fn write<T: crate::tape::Write>(&self, tape: &mut T) -> Result<()> {
        // The count and the offsets are computed, and the regions and the records follow the
        // header in this order.
        let count = match u16::try_from(self.records.len()) {
            Ok(value) => value,
            _ => raise!("found too many records in an item variation store"),
        };
        let regions = crate::value::Write::to_bytes(&self.regions)?;
        let records = self
            .records
            .iter()
            .map(crate::value::Write::to_bytes)
            .collect::<Result<Vec<_>>>()?;
        let start = 2 + 4 + 2 + 4 * records.len();
        let (offsets, records) = crate::offset::arrange(start + regions.len(), records);
        tape.give(&self.format)?;
        tape.give(&crate::offset::widen(start)?)?;
        tape.give(&count)?;
        for offset in offsets {
            tape.give(&crate::offset::widen(offset)?)?;
        }
        tape.give_bytes(&regions)?;
        for record in records {
            tape.give_bytes(&record)?;
        }
        Ok(())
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
            0, 0, 0, 0, // offsetToVariationRegionList
            0, 2, // itemVariationDataCount
            0, 0, 0, 16, 0, 0, 0, 38, // itemVariationDataOffsets
            // Long words: two items with one 32-bit and one 16-bit delta each.
            0, 2, 0x80, 1, 0, 2, 0, 0, 0, 1,
            0xFF, 0xFF, 0xFF, 0xFF, 0, 1,
            0, 0, 0, 2, 0xFF, 0xFE,
            // Short words: one item with one 16-bit and one 8-bit delta.
            0, 1, 0, 1, 0, 2, 0, 0, 0, 1,
            0xFF, 0xFF, 3,
        ])));
        assert_eq!(table.records.len(), 2);
        assert_eq!(table.records[0].short_delta_count, 0x8001);
        assert_eq!(table.records[0].deltas.len(), 12);
        assert_eq!(table.records[1].deltas.len(), 3);
    }
}
