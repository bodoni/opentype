//! Bases.

use crate::Result;
use crate::tables::glyph_positioning::anchor;

table! {
    @define
    /// A base record.
    pub Record { // BaseRecord
        anchor_offsets (Vec<u16>), // baseAnchorOffsets

        anchors (Vec<Option<anchor::Record>>),
    }
}

table! {
    @define
    /// Base records.
    pub Records { // BaseArray
        count   (u16        ), // baseCount
        records (Vec<Record>), // baseRecords
    }
}

impl crate::walue::Read<'static> for Record {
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

impl crate::walue::Read<'static> for Records {
    type Parameter = u16;

    fn read<T: crate::tape::Read>(tape: &mut T, mark_class_count: Self::Parameter) -> Result<Self> {
        let position = tape.position()?;
        let count = tape.take()?;
        let records = (0..count)
            .map(|_| tape.take_given((position, mark_class_count)))
            .collect::<Result<Vec<_>>>()?;
        Ok(Self { count, records })
    }
}

impl crate::value::Write for Records {
    #[inline]
    fn write<T: crate::tape::Write>(&self, tape: &mut T) -> Result<()> {
        let records = self
            .records
            .iter()
            .map(|record| &record.anchors[..])
            .collect::<Vec<_>>();
        anchor::give_records(tape, &records)
    }
}
