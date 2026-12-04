//! Marks.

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

impl crate::value::Write for Records1 {
    fn write<T: crate::tape::Write>(&self, tape: &mut T) -> Result<()> {
        // The count and the offsets are computed, and the anchors follow the records, with
        // identical ones placed once.
        let anchors = self
            .records
            .iter()
            .map(|record| crate::value::Write::to_bytes(&record.anchor))
            .collect::<Result<Vec<_>>>()?;
        let (offsets, anchors) = crate::offset::arrange(2 + 4 * self.records.len(), anchors);
        tape.give(&crate::offset::narrow(self.records.len())?)?;
        for (record, offset) in self.records.iter().zip(offsets) {
            tape.give(&record.class_id)?;
            tape.give(&crate::offset::narrow(offset)?)?;
        }
        for anchor in anchors {
            tape.give_bytes(&anchor)?;
        }
        Ok(())
    }
}

impl crate::value::Write for Records2 {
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
