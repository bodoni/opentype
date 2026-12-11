//! Bases.

use bytewise::offset::Offset16;

use crate::Result;
use crate::tables::glyph::positioning::anchor;

table! {
    @define
    /// A base record.
    pub struct Record { // BaseRecord
        anchors: Vec<Option<Offset16<anchor::Record>>>, // baseAnchorOffsets
    }
}

table! {
    #[given(mark_class_count: u16)]
    /// Base records.
    pub struct Records { // BaseArray
        record_count: u16,    // baseCount
        #[count(record_count)]
        #[given(|_| mark_class_count)]
        records: Vec<Record>, // baseRecords
    }
}

impl crate::graph::Read<u16> for Record {
    fn read<T: crate::tape::Read>(tape: &mut T, base: u64, mark_class_count: u16) -> Result<Self> {
        let anchors = (0..mark_class_count)
            .map(|_| crate::graph::Read::read(tape, base, ()))
            .collect::<Result<_>>()?;
        Ok(Self { anchors })
    }
}

impl crate::graph::Write<u16> for Record {
    #[inline]
    fn write(&self, graph: &mut crate::graph::Graph, _: u16) -> Result<()> {
        graph.put(&self.anchors)
    }
}
