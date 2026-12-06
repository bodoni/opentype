//! Pairs.

use truetype::GlyphID;
use truetype::glyph::{Mapping, Remap};

use crate::Result;
use crate::layout::mapping::count;
use crate::tables::glyph_positioning::value;

table! {
    #[given(flags: (value::Flags, value::Flags))]
    /// A pair record in format 1.
    pub struct Record1 { // PairValueRecord
        glyph2_id: GlyphID,    // secondGlyph
        #[given(|_| flags.0)]
        value1: value::Record, // valueRecord1
        #[given(|_| flags.1)]
        value2: value::Record, // valueRecord2
    }
}

table! {
    #[given(flags: (value::Flags, value::Flags))]
    /// Pair records in format 1.
    pub struct Records1 { // PairSet
        record_count: u16,     // pairValueCount
        #[count(record_count)]
        #[given(|_| flags)]
        records: Vec<Record1>, // pairValueRecords
    }
}

table! {
    #[given(flags: (value::Flags, value::Flags))]
    /// A pair record in format 2.
    pub struct Record2 { // Class2Record
        #[given(|_| flags.0)]
        value1: value::Record, // valueRecord1
        #[given(|_| flags.1)]
        value2: value::Record, // valueRecord2
    }
}

table! {
    @define
    /// Pair records in format 2.
    pub struct Records2 { // Class1Record
        records: Vec<Record2>, // class2Records
    }
}

impl crate::graph::Read<(u16, value::Flags, value::Flags)> for Records2 {
    fn read<T: crate::tape::Read>(
        tape: &mut T,
        base: u64,
        (count, value1_flags, value2_flags): (u16, value::Flags, value::Flags),
    ) -> Result<Self> {
        let records = (0..count)
            .map(|_| crate::graph::Read::read(tape, base, (value1_flags, value2_flags)))
            .collect::<Result<_>>()?;
        Ok(Self { records })
    }
}

impl crate::graph::Write<(u16, value::Flags, value::Flags)> for Records2 {
    #[inline]
    fn write(
        &self,
        graph: &mut crate::graph::Graph,
        (_, value1_flags, value2_flags): (u16, value::Flags, value::Flags),
    ) -> Result<()> {
        graph.put_given(&self.records, (value1_flags, value2_flags))
    }
}

impl Remap for Records1 {
    fn remap(&mut self, mapping: &Mapping) -> bool {
        self.records
            .retain_mut(|record| match mapping.get(record.glyph2_id) {
                Some(glyph_id) => {
                    record.glyph2_id = glyph_id;
                    true
                }
                _ => false,
            });
        self.record_count = count(self.records.len());
        !self.records.is_empty()
    }
}
