//! The marks.

use crate::Result;
use crate::tables::glyph_positioning::anchor;

table! {
    @define
    /// A mark record in format 1.
    pub Record1 { // MarkRecord
        class_id      (u16), // markClass
        anchor_offset (u16), // markAnchorOffset

        anchor (anchor::Record),
    }
}

table! {
    @position
    /// Mark records in format 1.
    pub Records1 { // MarkArray
        count (u16), // markCount

        records (Vec<Record1>) |this, tape, position| { // markRecords
            (0..this.count).map(|_| tape.take_given(position)).collect()
        },
    }
}

table! {
    @define
    /// A mark record in format 2.
    pub Record2 { // Mark2Record
        anchor_offsets (Vec<u16>), // mark2AnchorOffsets

        anchors (Vec<Option<anchor::Record>>),
    }
}

table! {
    @define
    /// Mark records in format 2.
    pub Records2 { // Mark2Array
        count   (u16         ), // mark2Count
        records (Vec<Record2>), // mark2Records
    }
}

impl crate::walue::Read<'static> for Record1 {
    type Parameter = u64;

    fn read<T: crate::tape::Read>(tape: &mut T, position: Self::Parameter) -> Result<Self> {
        let class_id = tape.take()?;
        let anchor_offset = tape.take()?;
        #[cfg(not(feature = "ignore-incomplete-marks"))]
        let anchor = tape.stay(|tape| jump_take!(tape, position, anchor_offset))?;
        #[cfg(feature = "ignore-incomplete-marks")]
        let anchor = tape
            .stay(|tape| jump_take_maybe!(tape, position, anchor_offset))?
            .unwrap_or_default();
        Ok(Self {
            class_id,
            anchor_offset,
            anchor,
        })
    }
}

impl crate::walue::Read<'static> for Record2 {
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

impl crate::walue::Read<'static> for Records2 {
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
