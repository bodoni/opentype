//! Marks.

use bytewise::offset::Offset16;

use crate::Result;
use crate::tables::glyph_positioning::anchor;

table! {
    @define
    /// A mark record in format 1.
    pub struct Record1 { // MarkRecord
        class_id: u16,                    // markClass
        anchor: Offset16<anchor::Record>, // markAnchorOffset
    }
}

table! {
    /// Mark records in format 1.
    pub struct Records1 { // MarkArray
        record_count: u16,     // markCount
        #[count(record_count)]
        records: Vec<Record1>, // markRecords
    }
}

table! {
    @define
    /// A mark record in format 2.
    pub struct Record2 { // Mark2Record
        anchors: Vec<Option<Offset16<anchor::Record>>>, // mark2AnchorOffsets
    }
}

table! {
    #[given(mark_class_count: u16)]
    /// Mark records in format 2.
    pub struct Records2 { // Mark2Array
        record_count: u16,     // mark2Count
        #[count(record_count)]
        #[given(|_| mark_class_count)]
        records: Vec<Record2>, // mark2Records
    }
}

impl crate::graph::Read for Record1 {
    fn read<T: crate::tape::Read>(tape: &mut T, base: u64, _: ()) -> Result<Self> {
        let class_id = tape.take()?;
        #[cfg(not(feature = "ignore-incomplete-marks"))]
        let anchor = crate::graph::Read::read(tape, base, ())?;
        #[cfg(feature = "ignore-incomplete-marks")]
        let anchor =
            <Option<Offset16<anchor::Record>> as crate::graph::Read>::read(tape, base, ())?
                .unwrap_or_default();
        Ok(Self { class_id, anchor })
    }
}

impl crate::graph::Write for Record1 {
    fn write(&self, graph: &mut crate::graph::Graph, _: ()) -> Result<()> {
        graph.give(&self.class_id)?;
        graph.put(&self.anchor)
    }
}

impl crate::graph::Read<u16> for Record2 {
    fn read<T: crate::tape::Read>(tape: &mut T, base: u64, mark_class_count: u16) -> Result<Self> {
        let anchors = (0..mark_class_count)
            .map(|_| crate::graph::Read::read(tape, base, ()))
            .collect::<Result<_>>()?;
        Ok(Self { anchors })
    }
}

impl crate::graph::Write<u16> for Record2 {
    #[inline]
    fn write(&self, graph: &mut crate::graph::Graph, _: u16) -> Result<()> {
        graph.put(&self.anchors)
    }
}
