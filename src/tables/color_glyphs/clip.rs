//! The clips.

use truetype::{GlyphID, u24};

use crate::Result;
use crate::tables::color_glyphs::clip_box;

table! {
    @define
    /// A clip record.
    #[derive(Copy)]
    pub Record { // Clip
        start_glyph_id  (GlyphID), // startGlyphID
        end_glyph_id    (GlyphID), // endGlyphID
        clip_box_offset (u24    ), // clipBoxOffset

        clip_box (clip_box::Record),
    }
}

table! {
    @position
    /// Clip records.
    pub Records { // ClipList
        format (u8 ) = { 1 }, // format
        count  (u32), // numClips

        records (Vec<Record>) |this, tape, position| { // clips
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
