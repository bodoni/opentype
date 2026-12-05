//! Pairs.

use truetype::GlyphID;

use crate::Result;
use crate::tables::glyph_positioning::value;

table! {
    @given |flags: (value::Flags, value::Flags)|
    /// A pair record in format 1.
    pub Record1 { // PairValueRecord
        glyph2_id (GlyphID      ),                    // secondGlyph
        value1    (value::Record) @given |_| flags.0, // valueRecord1
        value2    (value::Record) @given |_| flags.1, // valueRecord2
    }
}

table! {
    @given |flags: (value::Flags, value::Flags)|
    /// Pair records in format 1.
    pub Records1 { // PairSet
        count   (u16         ),                          // pairValueCount
        records (Vec<Record1>) [count] @given |_| flags, // pairValueRecords
    }
}

table! {
    @given |flags: (value::Flags, value::Flags)|
    /// A pair record in format 2.
    pub Record2 { // Class2Record
        value1 (value::Record) @given |_| flags.0, // valueRecord1
        value2 (value::Record) @given |_| flags.1, // valueRecord2
    }
}

table! {
    @define
    /// Pair records in format 2.
    pub Records2 { // Class1Record
        records (Vec<Record2>), // class2Records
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
