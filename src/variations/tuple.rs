//! The tuple variation store.

use std::io::Cursor;

use truetype::{Result, q16};

use crate::tape::Read;
use crate::variations::region::Coordinates;

table! {
    @define
    /// A tuple record.
    pub struct Record { // Tuple
        coordinates: Vec<q16>, // coordinates
    }
}

impl crate::walue::Read<u16> for Record {
    fn read<T: crate::tape::Read>(tape: &mut T, axis_count: u16) -> Result<Self> {
        Ok(Self {
            coordinates: tape.take_given(axis_count as usize)?,
        })
    }
}

impl crate::value::Write for Record {
    #[inline]
    fn write<T: crate::tape::Write>(&self, tape: &mut T) -> Result<()> {
        tape.give(&*self.coordinates)
    }
}

/// A tuple variation.
///
/// The intermediate tuples are the start and end of the region, which are implied by the peak when
/// absent. The point indices tell which points the deltas apply to, which are all points when
/// absent.
#[derive(Clone, Debug, Default)]
#[rustfmt::skip]
pub struct Variation { // TupleVariationHeader
    pub peak: Record,                           // peakTuple
    pub intermediate: Option<(Record, Record)>, // intermediate{Start,End}Tuple
    pub point_indices: Option<Vec<u16>>,        // packed point numbers
    pub x_deltas: Vec<i16>,                     // packed deltas
    pub y_deltas: Vec<i16>,                     // packed deltas
}

impl Variation {
    /// Compute the scalar of the deltas given normalized coordinates.
    ///
    /// The coordinates are given per axis in the order of the font-variations table, and the
    /// missing ones are taken to be zero. The scalar is zero outside the region, one at the peak,
    /// and in between otherwise.
    pub fn scalar(&self, coordinates: &[f32]) -> f32 {
        let mut scalar = 1.0;
        for (i, peak) in self.peak.coordinates.iter().enumerate() {
            let bounds = self.intermediate.as_ref().and_then(|(start, end)| {
                Some((*start.coordinates.get(i)?, *end.coordinates.get(i)?))
            });
            let (start, end) = bounds.unwrap_or((q16(peak.0.min(0)), q16(peak.0.max(0))));
            let region = Coordinates {
                start,
                peak: *peak,
                end,
            };
            scalar *= region.scalar(coordinates.get(i).copied().unwrap_or(0.0));
            if scalar == 0.0 {
                break;
            }
        }
        scalar
    }
}

macro_rules! reject(() => (raise!("found a malformed tuple variation store")));

// Read tuple variations given the number of points that deltas apply to when no point numbers are
// given.
pub(crate) fn read(
    data: &[u8],
    axis_count: u16,
    shared_tuples: &[Record],
    point_count: usize,
) -> Result<Vec<Variation>> {
    const SHARED_POINT_NUMBERS: u16 = 0x8000;
    const EMBEDDED_PEAK_TUPLE: u16 = 0x8000;
    const INTERMEDIATE_REGION: u16 = 0x4000;
    const PRIVATE_POINT_NUMBERS: u16 = 0x2000;
    const MASK: u16 = 0x0fff;

    if data.is_empty() {
        return Ok(vec![]);
    }
    let mut tape = Cursor::new(data);
    let count = tape.take::<u16>()?; // tupleVariationCount
    let offset = tape.take::<u16>()? as usize; // dataOffset
    let mut records = Vec::with_capacity((count & MASK) as usize);
    let mut headers = Vec::with_capacity((count & MASK) as usize);
    for _ in 0..(count & MASK) {
        let size = tape.take::<u16>()? as usize; // variationDataSize
        let index = tape.take::<u16>()?; // tupleIndex
        let peak = if index & EMBEDDED_PEAK_TUPLE > 0 {
            tape.take_given(axis_count)?
        } else {
            match shared_tuples.get((index & MASK) as usize) {
                Some(value) => value.clone(),
                _ => reject!(),
            }
        };
        let intermediate = if index & INTERMEDIATE_REGION > 0 {
            Some((tape.take_given(axis_count)?, tape.take_given(axis_count)?))
        } else {
            None
        };
        headers.push((size, index & PRIVATE_POINT_NUMBERS > 0));
        records.push(Variation {
            peak,
            intermediate,
            ..Default::default()
        });
    }
    let data = match data.get(offset..) {
        Some(data) => data,
        _ => reject!(),
    };
    let mut tape = Cursor::new(data);
    let shared_point_indices = if count & SHARED_POINT_NUMBERS > 0 {
        read_point_indices(&mut tape)?
    } else {
        None
    };
    let mut start = tape.position() as usize;
    for (record, (size, has_point_indices)) in records.iter_mut().zip(headers) {
        let data = match data.get(start..start + size) {
            Some(data) => data,
            _ => reject!(),
        };
        start += size;
        let mut tape = Cursor::new(data);
        record.point_indices = if has_point_indices {
            read_point_indices(&mut tape)?
        } else {
            shared_point_indices.clone()
        };
        let count = match record.point_indices {
            Some(ref values) => values.len(),
            _ => point_count,
        };
        record.x_deltas = read_deltas(&mut tape, count)?;
        record.y_deltas = read_deltas(&mut tape, count)?;
    }
    Ok(records)
}

// Read packed deltas.
fn read_deltas<T: Read>(tape: &mut T, count: usize) -> Result<Vec<i16>> {
    const DELTAS_ARE_ZERO: u8 = 0x80;
    const DELTAS_ARE_WORDS: u8 = 0x40;
    const MASK: u8 = 0x3f;

    let mut values = Vec::with_capacity(count);
    while values.len() < count {
        let control = tape.take::<u8>()?;
        let size = (control & MASK) as usize + 1;
        if values.len() + size > count {
            reject!();
        }
        match (
            control & DELTAS_ARE_ZERO > 0,
            control & DELTAS_ARE_WORDS > 0,
        ) {
            (true, false) => values.resize(values.len() + size, 0),
            (false, true) => {
                for _ in 0..size {
                    values.push(tape.take::<i16>()?);
                }
            }
            (false, false) => {
                for _ in 0..size {
                    values.push(tape.take::<i8>()? as i16);
                }
            }
            _ => raise!("found 32-bit deltas, which are not supported yet"),
        }
    }
    Ok(values)
}

// Read packed point numbers, with none standing for all points.
fn read_point_indices<T: Read>(tape: &mut T) -> Result<Option<Vec<u16>>> {
    const POINTS_ARE_WORDS: u8 = 0x80;
    const MASK: u8 = 0x7f;

    let mut count = tape.take::<u8>()? as usize;
    if count == 0 {
        return Ok(None);
    }
    if count & POINTS_ARE_WORDS as usize > 0 {
        count = (count & MASK as usize) << 8 | tape.take::<u8>()? as usize;
    }
    let mut values = Vec::with_capacity(count);
    let mut value: u16 = 0;
    while values.len() < count {
        let control = tape.take::<u8>()?;
        let size = (control & MASK) as usize + 1;
        if values.len() + size > count {
            reject!();
        }
        for _ in 0..size {
            let delta = if control & POINTS_ARE_WORDS > 0 {
                tape.take::<u16>()?
            } else {
                tape.take::<u8>()? as u16
            };
            value = match value.checked_add(delta) {
                Some(value) => value,
                _ => reject!(),
            };
            values.push(value);
        }
    }
    Ok(Some(values))
}
