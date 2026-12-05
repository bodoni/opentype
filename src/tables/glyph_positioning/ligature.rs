//! Ligatures.

use bytewise::offset::Offset16;

use crate::Result;
use crate::tables::glyph_positioning::anchor;

table! {
    @given |mark_class_count: u16|
    /// Ligature records.
    pub Records { // LigatureArray
        count   (u16                  ), // ligatureCount
        records (Vec<Offset16<Record>>)  // ligatureAttachOffsets
                [count] @given |_| mark_class_count,
    }
}

table! {
    @given |mark_class_count: u16|
    /// A ligature record.
    pub Record { // LigatureAttach
        count      (u16           ),                                     // componentCount
        components (Vec<Component>) [count] @given |_| mark_class_count, // componentRecords
    }
}

table! {
    @define
    /// A component record of a ligature.
    pub Component { // ComponentRecord
        anchors (Vec<Option<Offset16<anchor::Record>>>), // ligatureAnchorOffsets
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
