//! The [glyph-variations table][1].
//!
//! [1]: https://learn.microsoft.com/en-us/typography/opentype/spec/gvar

pub mod tuple;

use truetype::Result;
use truetype::glyph::{Mapping, Remap};

table! {
    @define
    /// A glyph-variations table.
    pub struct Table {
        header: Header,
        shared_tuples: Vec<tuple::Record>, // sharedTuples
        data: Vec<Vec<u8>>,                // glyphVariationData
    }
}

table! {
    /// The header of a glyph-variations table.
    #[derive(Copy)]
    pub struct Header {
        major_version: u16 = 1,    // majorVersion
        minor_version: u16 = 0,    // minorVersion
        axis_count: u16,           // axisCount
        shared_tuple_count: u16,   // sharedTupleCount
        shared_tuples_offset: u32, // sharedTuplesOffset
        glyph_count: u16,          // glyphCount
        flags: Flags,              // flags
        data_offset: u32,          // glyphVariationDataArrayOffset
    }
}

flags! {
    /// Glyph-variations flags.
    pub struct Flags(u16) {
        0b0000_0000_0000_0001 => has_long_offsets,
        0b1111_1111_1111_1110 => is_invalid,
    }
}

impl crate::value::Read for Table {
    fn read<T: crate::tape::Read>(tape: &mut T) -> Result<Self> {
        let position = tape.position()?;
        let header: Header = tape.take()?;
        let glyph_count = header.glyph_count as usize;
        let offsets: Vec<u32> = if header.flags.has_long_offsets() {
            tape.take_given(glyph_count + 1)?
        } else {
            tape.take_given::<Vec<u16>, _>(glyph_count + 1)?
                .into_iter()
                .map(|offset| 2 * offset as u32)
                .collect()
        };
        tape.jump(position + header.shared_tuples_offset as u64)?;
        let shared_tuples = (0..header.shared_tuple_count)
            .map(|_| tape.take_given(header.axis_count))
            .collect::<Result<Vec<_>>>()?;
        let mut data = Vec::with_capacity(glyph_count);
        for i in 0..glyph_count {
            if offsets[i] > offsets[i + 1] {
                raise!("found a malformed glyph-variations table");
            }
            tape.jump(position + header.data_offset as u64 + offsets[i] as u64)?;
            data.push(tape.take_bytes((offsets[i + 1] - offsets[i]) as usize)?);
        }
        Ok(Self {
            header,
            shared_tuples,
            data,
        })
    }
}

impl Remap for Table {
    fn remap(&mut self, mapping: &Mapping) -> bool {
        // The data of each glyph kept moves to its new identifier, and the identifiers that no
        // glyph is mapped to get no data, whereas the shared tuples stay.
        let count = mapping
            .iter()
            .map(|(_, glyph_id)| glyph_id as usize + 1)
            .max()
            .unwrap_or(0);
        let mut data = vec![vec![]; count];
        for (glyph_id, other_glyph_id) in mapping.iter() {
            if let Some(value) = self.data.get_mut(glyph_id as usize) {
                data[other_glyph_id as usize] = std::mem::take(value);
            }
        }
        self.data = data;
        self.header.glyph_count = count as u16;
        count > 0
    }
}

impl crate::value::Write for Table {
    fn write<T: crate::tape::Write>(&self, tape: &mut T) -> Result<()> {
        let glyph_count = match u16::try_from(self.data.len()) {
            Ok(value) => value,
            _ => raise!("found too many glyphs in the glyph-variations table"),
        };
        let shared_tuple_count = match u16::try_from(self.shared_tuples.len()) {
            Ok(value) => value,
            _ => raise!("found too many shared tuples in the glyph-variations table"),
        };
        let mut offsets = Vec::with_capacity(self.data.len() + 1);
        let mut offset: u32 = 0;
        offsets.push(offset);
        for data in self.data.iter() {
            offset = match u32::try_from(data.len())
                .ok()
                .and_then(|size| offset.checked_add(size))
            {
                Some(value) => value,
                _ => raise!("found too large a glyph-variations table"),
            };
            offsets.push(offset);
        }
        // The stored offset format is retained if it suffices, for the sake of reproducibility,
        // and the long one is used otherwise.
        let has_long_offsets = self.header.flags.has_long_offsets()
            || offsets
                .iter()
                .any(|offset| offset % 2 != 0 || offset / 2 > u16::MAX as u32);
        let offset_size = if has_long_offsets { 4 } else { 2 };
        let shared_tuples_offset = 20 + (glyph_count as u32 + 1) * offset_size;
        let data_offset =
            shared_tuples_offset + shared_tuple_count as u32 * self.header.axis_count as u32 * 2;

        let mut header = self.header;
        header.shared_tuple_count = shared_tuple_count;
        header.shared_tuples_offset = shared_tuples_offset;
        header.glyph_count = glyph_count;
        header.flags = Flags(if has_long_offsets {
            self.header.flags.0 | 1
        } else {
            self.header.flags.0 & !1
        });
        header.data_offset = data_offset;
        tape.give(&header)?;
        for offset in offsets {
            if has_long_offsets {
                tape.give(&offset)?;
            } else {
                tape.give(&((offset / 2) as u16))?;
            }
        }
        for tuple in self.shared_tuples.iter() {
            if tuple.coordinates.len() != self.header.axis_count as usize {
                raise!("found a malformed tuple record in the glyph-variations table");
            }
            tape.give(tuple)?;
        }
        for data in self.data.iter() {
            tape.give_bytes(data)?;
        }
        Ok(())
    }
}
