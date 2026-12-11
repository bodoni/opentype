//! Ligatures.

use bytewise::offset::Offset16;

use crate::Result;
use crate::tables::glyph::positioning::anchor;

table! {
    #[given(mark_class_count: u16)]
    /// Ligature records.
    pub struct Records { // LigatureArray
        record_count: u16,              // ligatureCount
        #[count(record_count)]
        #[given(|_| mark_class_count)]
        records: Vec<Offset16<Record>>, // ligatureAttachOffsets
    }
}

table! {
    #[given(mark_class_count: u16)]
    /// A ligature record.
    pub struct Record { // LigatureAttach
        component_count: u16,       // componentCount
        #[count(component_count)]
        #[given(|_| mark_class_count)]
        components: Vec<Component>, // componentRecords
    }
}

table! {
    @define
    /// A component record of a ligature.
    pub struct Component { // ComponentRecord
        anchors: Vec<Option<Offset16<anchor::Record>>>, // ligatureAnchorOffsets
    }
}

impl crate::graph::Read<u16> for Component {
    fn read<T: crate::tape::Read>(tape: &mut T, base: u64, mark_class_count: u16) -> Result<Self> {
        let anchors = (0..mark_class_count)
            .map(|_| crate::graph::Read::read(tape, base, ()))
            .collect::<Result<_>>()?;
        Ok(Self { anchors })
    }
}

impl crate::graph::Write<u16> for Component {
    #[inline]
    fn write(&self, graph: &mut crate::graph::Graph, _: u16) -> Result<()> {
        graph.put(&self.anchors)
    }
}
