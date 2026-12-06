//! Clips.

use truetype::{GlyphID, u24};

use crate::Result;
use crate::tables::color_glyphs::clip_box;

table! {
    @define
    /// A clip record.
    #[derive(Copy)]
    pub struct Record { // Clip
        start_glyph_id: GlyphID, // startGlyphID
        end_glyph_id: GlyphID,   // endGlyphID
        clip_box_offset: u24,    // clipBoxOffset

        clip_box: clip_box::Record,
    }
}

table! {
    @read
    /// Clip records.
    pub struct Records { // ClipList
        format: u8 = 1, // format
        count: u32,     // numClips

        records: Vec<Record> |this, tape, position| { // clips
            let mut values = (0..this.count)
                .map(|_| tape.take())
                .collect::<Result<Vec<Record>>>()?;
            for value in values.iter_mut() {
                tape.jump(position + value.clip_box_offset.0 as u64)?;
                value.clip_box = tape.take()?;
            }
            Ok(values)
        },
    }
}

impl crate::value::Read for Record {
    fn read<T: crate::tape::Read>(tape: &mut T) -> Result<Self> {
        Ok(Self {
            start_glyph_id: tape.take()?,
            end_glyph_id: tape.take()?,
            clip_box_offset: tape.take()?,
            clip_box: Default::default(),
        })
    }
}

impl crate::value::Write for Records {
    fn write<T: crate::tape::Write>(&self, tape: &mut T) -> Result<()> {
        // The count and the offsets are computed, and the clip boxes follow the records, with
        // identical ones placed once.
        let boxes = self
            .records
            .iter()
            .map(|record| crate::value::Write::to_bytes(&record.clip_box))
            .collect::<Result<Vec<_>>>()?;
        let (offsets, boxes) = crate::offset::arrange(5 + 7 * self.records.len(), boxes);
        tape.give(&self.format)?;
        tape.give(&crate::offset::widen(self.records.len())?)?;
        for (record, offset) in self.records.iter().zip(offsets) {
            if offset > 0xFFFFFF {
                raise!("found too large an offset");
            }
            tape.give(&record.start_glyph_id)?;
            tape.give(&record.end_glyph_id)?;
            tape.give(&u24(offset as u32))?;
        }
        for value in boxes {
            tape.give_bytes(&value)?;
        }
        Ok(())
    }
}

graph! { @write Records }
