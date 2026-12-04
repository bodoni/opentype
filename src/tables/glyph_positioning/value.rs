//! Values.

use crate::Result;
use crate::layout::correction;

table! {
    @define
    /// A value record.
    pub Record { // ValueRecord
        x_placement                   (Option<i16>), // xPlacement
        y_placement                   (Option<i16>), // yPlacement
        x_advance                     (Option<i16>), // xAdvance
        y_advance                     (Option<i16>), // yAdvance
        x_placement_correction_offset (Option<u16>), // xPlaDeviceOffset
        y_placement_correction_offset (Option<u16>), // yPlaDeviceOffset
        x_advance_correction_offset   (Option<u16>), // xAdvDeviceOffset
        y_advance_correction_offset   (Option<u16>), // yAdvDeviceOffset

        x_placement_correction (Option<correction::Record>),
        y_placement_correction (Option<correction::Record>),
        x_advance_correction   (Option<correction::Record>),
        y_advance_correction   (Option<correction::Record>),
    }
}

flags! {
    /// Value-record flags.
    pub Flags(u16) { // ValueFormat
        0b0000_0000_0000_0001 => has_x_placement,
        0b0000_0000_0000_0010 => has_y_placement,
        0b0000_0000_0000_0100 => has_x_advance,
        0b0000_0000_0000_1000 => has_y_advance,
        0b0000_0000_0001_0000 => has_x_placement_correction,
        0b0000_0000_0010_0000 => has_y_placement_correction,
        0b0000_0000_0100_0000 => has_x_advance_correction,
        0b0000_0000_1000_0000 => has_y_advance_correction,
        0b1111_1111_0000_0000 => is_invalid,
    }
}

// The bytes of value records and of their corrections.
pub(crate) struct Placement {
    pub values: Vec<Vec<u8>>,
    pub corrections: Vec<Vec<u8>>,
}

impl crate::walue::Read<'static> for Record {
    type Parameter = (u64, Flags);

    fn read<T: crate::tape::Read>(
        tape: &mut T,
        (position, flags): Self::Parameter,
    ) -> Result<Self> {
        macro_rules! take(
            ($flag:ident) => (if flags.$flag() { Some(tape.take()?) } else { None });
        );
        let x_placement = take!(has_x_placement);
        let y_placement = take!(has_y_placement);
        let x_advance = take!(has_x_advance);
        let y_advance = take!(has_y_advance);
        let x_placement_correction_offset = take!(has_x_placement_correction);
        let y_placement_correction_offset = take!(has_y_placement_correction);
        let x_advance_correction_offset = take!(has_x_advance_correction);
        let y_advance_correction_offset = take!(has_y_advance_correction);
        let (
            x_placement_correction,
            y_placement_correction,
            x_advance_correction,
            y_advance_correction,
        ) = tape.stay(|tape| {
            macro_rules! take(
                ($offset:ident) => (match $offset {
                    Some(offset) => jump_take_maybe!(@unwrap tape, position, offset),
                    _ => None,
                });
            );
            Ok((
                take!(x_placement_correction_offset),
                take!(y_placement_correction_offset),
                take!(x_advance_correction_offset),
                take!(y_advance_correction_offset),
            ))
        })?;
        Ok(Self {
            x_placement,
            y_placement,
            x_advance,
            y_advance,
            x_placement_correction_offset,
            y_placement_correction_offset,
            x_advance_correction_offset,
            y_advance_correction_offset,
            x_placement_correction,
            y_placement_correction,
            x_advance_correction,
            y_advance_correction,
        })
    }
}

// Return the bytes of value records given their flags, with their corrections placed one after
// another starting at a given offset from the start of the parent and identical ones placed once,
// together with the corrections to place.
pub(crate) fn place(values: &[(Option<&Record>, Flags)], start: usize) -> Result<Placement> {
    let mut chunks = vec![];
    for (record, flags) in values.iter() {
        if let Some(record) = record {
            for (present, correction) in corrections(record, *flags) {
                if let (true, Some(correction)) = (present, correction) {
                    chunks.push(crate::value::Write::to_bytes(correction)?);
                }
            }
        }
    }
    let (offsets, chunks) = crate::offset::arrange(start, chunks);
    let mut offsets = offsets.into_iter();
    let mut values_bytes = Vec::with_capacity(values.len());
    for (record, flags) in values.iter() {
        let mut bytes = vec![];
        let fields = record.map(|record| {
            [
                record.x_placement,
                record.y_placement,
                record.x_advance,
                record.y_advance,
            ]
        });
        for (index, present) in [
            flags.has_x_placement(),
            flags.has_y_placement(),
            flags.has_x_advance(),
            flags.has_y_advance(),
        ]
        .into_iter()
        .enumerate()
        {
            if present {
                let value = fields.and_then(|fields| fields[index]).unwrap_or(0);
                bytes.extend(value.to_be_bytes());
            }
        }
        let slots = match record {
            Some(record) => corrections(record, *flags).to_vec(),
            _ => vec![],
        };
        for (index, present) in [
            flags.has_x_placement_correction(),
            flags.has_y_placement_correction(),
            flags.has_x_advance_correction(),
            flags.has_y_advance_correction(),
        ]
        .into_iter()
        .enumerate()
        {
            if present {
                let offset = match slots.get(index) {
                    Some((_, Some(_))) => crate::offset::narrow(offsets.next().unwrap_or(0))?,
                    _ => 0,
                };
                bytes.extend(offset.to_be_bytes());
            }
        }
        values_bytes.push(bytes);
    }
    Ok(Placement {
        values: values_bytes,
        corrections: chunks,
    })
}

// Return the size of a value record given its flags.
pub(crate) fn size(flags: Flags) -> usize {
    2 * (flags.0 & 0x00FF).count_ones() as usize
}

fn corrections(record: &Record, flags: Flags) -> [(bool, Option<&correction::Record>); 4] {
    [
        (
            flags.has_x_placement_correction(),
            record.x_placement_correction.as_ref(),
        ),
        (
            flags.has_y_placement_correction(),
            record.y_placement_correction.as_ref(),
        ),
        (
            flags.has_x_advance_correction(),
            record.x_advance_correction.as_ref(),
        ),
        (
            flags.has_y_advance_correction(),
            record.y_advance_correction.as_ref(),
        ),
    ]
}
