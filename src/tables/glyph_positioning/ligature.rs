//! Ligatures.

use crate::Result;
use crate::tables::glyph_positioning::anchor;

table! {
    @define
    /// Ligature records.
    pub Records { // LigatureArray
        count   (u16     ), // ligatureCount
        offsets (Vec<u16>), // ligatureAttachOffsets

        records (Vec<Record>),
    }
}

table! {
    @define
    /// A ligature record.
    pub Record { // LigatureAttach
        count      (u16           ), // componentCount
        components (Vec<Component>), // componentRecords
    }
}

table! {
    @define
    /// A component record of a ligature.
    pub Component { // ComponentRecord
        anchor_offsets (Vec<u16>), // ligatureAnchorOffsets

        anchors (Vec<Option<anchor::Record>>),
    }
}

impl crate::walue::Read<'static> for Records {
    type Parameter = u16;

    fn read<T: crate::tape::Read>(tape: &mut T, mark_class_count: Self::Parameter) -> Result<Self> {
        let position = tape.position()?;
        let count = tape.take()?;
        let offsets: Vec<u16> = tape.take_given(count as usize)?;
        let records =
            tape.stay(|tape| jump_take_given!(tape, position, count, offsets, mark_class_count))?;
        Ok(Self {
            count,
            offsets,
            records,
        })
    }
}

impl crate::walue::Read<'static> for Record {
    type Parameter = u16;

    fn read<T: crate::tape::Read>(tape: &mut T, mark_class_count: Self::Parameter) -> Result<Self> {
        let position = tape.position()?;
        let count = tape.take()?;
        let components = (0..count)
            .map(|_| tape.take_given((position, mark_class_count)))
            .collect::<Result<Vec<_>>>()?;
        Ok(Self { count, components })
    }
}

impl crate::walue::Read<'static> for Component {
    type Parameter = (u64, u16);

    fn read<T: crate::tape::Read>(
        tape: &mut T,
        (position, mark_class_count): Self::Parameter,
    ) -> Result<Self> {
        let anchor_offsets: Vec<u16> = tape.take_given(mark_class_count as usize)?;
        let anchors =
            tape.stay(|tape| jump_take_maybe!(tape, position, mark_class_count, anchor_offsets))?;
        Ok(Self {
            anchor_offsets,
            anchors,
        })
    }
}

impl crate::value::Write for Records {
    fn write<T: crate::tape::Write>(&self, tape: &mut T) -> Result<()> {
        // The count and the offsets are computed, and the records follow the offsets, followed
        // by the anchors of all the records, with identical ones placed once, so that they are
        // shared across the records as compilers do.
        let mut record_offsets = Vec::with_capacity(self.records.len());
        let mut offset = 2 + 2 * self.records.len();
        for record in self.records.iter() {
            record_offsets.push(offset);
            offset += 2 + 2 * record
                .components
                .iter()
                .map(|component| component.anchors.len())
                .sum::<usize>();
        }
        let anchors = self
            .records
            .iter()
            .flat_map(|record| record.components.iter())
            .flat_map(|component| component.anchors.iter().flatten())
            .map(crate::value::Write::to_bytes)
            .collect::<Result<Vec<_>>>()?;
        let (anchor_offsets, anchors) = crate::offset::arrange(offset, anchors);
        let mut anchor_offsets = anchor_offsets.into_iter();
        tape.give(&crate::offset::narrow(self.records.len())?)?;
        for offset in record_offsets.iter() {
            tape.give(&crate::offset::narrow(*offset)?)?;
        }
        for (record, record_offset) in self.records.iter().zip(record_offsets) {
            tape.give(&crate::offset::narrow(record.components.len())?)?;
            for component in record.components.iter() {
                for anchor in component.anchors.iter() {
                    match anchor {
                        Some(_) => {
                            let offset = anchor_offsets.next().unwrap_or(0) - record_offset;
                            tape.give(&crate::offset::narrow(offset)?)?;
                        }
                        _ => tape.give(&0u16)?,
                    }
                }
            }
        }
        for anchor in anchors {
            tape.give_bytes(&anchor)?;
        }
        Ok(())
    }
}

impl crate::value::Write for Record {
    #[inline]
    fn write<T: crate::tape::Write>(&self, tape: &mut T) -> Result<()> {
        let components = self
            .components
            .iter()
            .map(|component| &component.anchors[..])
            .collect::<Vec<_>>();
        anchor::give_records(tape, &components)
    }
}
