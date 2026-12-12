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

macro_rules! reject(() => (raise!("found a malformed tuple variation store")));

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

    /// Compute the deltas of all points.
    ///
    /// The points are those of the glyph at the default position followed by the phantom ones, and
    /// the end points are the indices of the last points of the contours. In the case of a
    /// composite glyph, the points stand for the components, and there are no contours. The deltas
    /// of the points of a contour that are not mentioned are inferred from the mentioned ones, and
    /// they are zero elsewhere. The deltas are not scaled.
    pub fn deltas(&self, points: &[(f32, f32)], end_points: &[u16]) -> Result<Vec<(f32, f32)>> {
        let point_count = points.len();
        if self.x_deltas.len() != self.y_deltas.len() {
            reject!();
        }
        let values = self
            .x_deltas
            .iter()
            .zip(self.y_deltas.iter())
            .map(|(x, y)| (*x as f32, *y as f32));
        let point_indices = match self.point_indices {
            Some(ref point_indices) => point_indices,
            _ if self.x_deltas.len() == point_count => return Ok(values.collect()),
            _ => reject!(),
        };
        if point_indices.len() != self.x_deltas.len() {
            reject!();
        }
        let mut deltas = vec![(0.0, 0.0); point_count];
        let mut mentioned = vec![false; point_count];
        for (index, value) in point_indices.iter().zip(values) {
            let index = *index as usize;
            if index >= point_count {
                reject!();
            }
            deltas[index] = value;
            mentioned[index] = true;
        }
        let mut start = 0;
        for end in end_points.iter().map(|end| *end as usize + 1) {
            if end <= start || end > point_count {
                reject!();
            }
            infer(
                &mut deltas[start..end],
                &mentioned[start..end],
                &points[start..end],
            );
            start = end;
        }
        Ok(deltas)
    }
}

/// Move points to a position given by normalized coordinates.
///
/// The points and end points are as in `Variation::deltas`, and the coordinates are as in
/// `Variation::scalar`.
pub fn apply(
    variations: &[Variation],
    coordinates: &[f32],
    points: &[(f32, f32)],
    end_points: &[u16],
) -> Result<Vec<(f32, f32)>> {
    let mut values = points.to_vec();
    for variation in variations {
        let scalar = variation.scalar(coordinates);
        if scalar == 0.0 {
            continue;
        }
        for (value, delta) in values.iter_mut().zip(variation.deltas(points, end_points)?) {
            value.0 += scalar * delta.0;
            value.1 += scalar * delta.1;
        }
    }
    Ok(values)
}

// Infer the deltas of the points of a contour that are not mentioned from the ones that are.
fn infer(deltas: &mut [(f32, f32)], mentioned: &[bool], points: &[(f32, f32)]) {
    let count = points.len();
    let first = match mentioned.iter().position(|value| *value) {
        Some(first) => first,
        _ => return,
    };
    let mut previous = first;
    for offset in 1..=count {
        let next = (first + offset) % count;
        if !mentioned[next] {
            continue;
        }
        let mut i = (previous + 1) % count;
        while i != next {
            deltas[i] = (
                interpolate(
                    points[i].0,
                    (points[previous].0, deltas[previous].0),
                    (points[next].0, deltas[next].0),
                ),
                interpolate(
                    points[i].1,
                    (points[previous].1, deltas[previous].1),
                    (points[next].1, deltas[next].1),
                ),
            );
            i = (i + 1) % count;
        }
        previous = next;
    }
}

// Interpolate the delta of a coordinate given the coordinates and deltas of its neighbors.
fn interpolate(coordinate: f32, one: (f32, f32), other: (f32, f32)) -> f32 {
    let ((start, start_delta), (end, end_delta)) = if one.0 <= other.0 {
        (one, other)
    } else {
        (other, one)
    };
    if start == end {
        if start_delta == end_delta {
            start_delta
        } else {
            0.0
        }
    } else if coordinate <= start {
        start_delta
    } else if coordinate >= end {
        end_delta
    } else {
        start_delta + (coordinate - start) * (end_delta - start_delta) / (end - start)
    }
}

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

#[cfg(test)]
mod tests {
    use super::Variation;

    fn variation(point_indices: &[u16], deltas: &[(i16, i16)]) -> Variation {
        Variation {
            point_indices: Some(point_indices.to_vec()),
            x_deltas: deltas.iter().map(|delta| delta.0).collect(),
            y_deltas: deltas.iter().map(|delta| delta.1).collect(),
            ..Default::default()
        }
    }

    #[test]
    fn deltas() {
        let points = [
            (0.0, 0.0),
            (50.0, 0.0),
            (100.0, 0.0),
            (150.0, 100.0),
            (100.0, 100.0),
            (0.0, 100.0),
            (10.0, 10.0),
            (20.0, 10.0),
            (20.0, 20.0),
            (0.0, 0.0),
            (200.0, 0.0),
            (0.0, 0.0),
            (0.0, 0.0),
        ];
        let end_points = [5, 8];

        // The first contour has two points mentioned, and the second has none.
        let deltas = variation(&[0, 2, 10], &[(10, 4), (30, 8), (7, 0)])
            .deltas(&points, &end_points)
            .unwrap();
        assert_eq!(
            deltas,
            [
                (10.0, 4.0),
                (20.0, 0.0),
                (30.0, 8.0),
                (30.0, 0.0),
                (30.0, 0.0),
                (10.0, 0.0),
                (0.0, 0.0),
                (0.0, 0.0),
                (0.0, 0.0),
                (0.0, 0.0),
                (7.0, 0.0),
                (0.0, 0.0),
                (0.0, 0.0),
            ],
        );

        // A single point mentioned moves the whole contour.
        let deltas = variation(&[7], &[(3, -2)])
            .deltas(&points, &end_points)
            .unwrap();
        assert!(deltas[..6].iter().all(|delta| *delta == (0.0, 0.0)));
        assert!(deltas[6..9].iter().all(|delta| *delta == (3.0, -2.0)));
        assert!(deltas[9..].iter().all(|delta| *delta == (0.0, 0.0)));

        // The components of a composite glyph are not inferred.
        let deltas = variation(&[1], &[(3, -2)])
            .deltas(&points[..6], &[])
            .unwrap();
        assert_eq!(deltas[1], (3.0, -2.0));
        assert_eq!(
            deltas.iter().filter(|delta| **delta != (0.0, 0.0)).count(),
            1
        );

        assert!(
            variation(&[13], &[(1, 1)])
                .deltas(&points, &end_points)
                .is_err()
        );
        assert!(
            variation(&[0], &[(1, 1)])
                .deltas(&points, &[5, 13])
                .is_err()
        );
        assert!(variation(&[0], &[(1, 1)]).deltas(&points, &[5, 5]).is_err());
        let mut all = variation(&[], &[(1, 1); 12]);
        all.point_indices = None;
        assert!(all.deltas(&points, &end_points).is_err());
    }

    #[test]
    fn apply() {
        let points = [(0.0, 0.0), (50.0, 0.0), (100.0, 0.0), (0.0, 0.0)];
        let mut one = variation(&[0, 2], &[(10, 0), (30, 0)]);
        one.peak.coordinates = vec![truetype::q16::from(1.0)];
        let mut other = variation(&[], &[(0, 8); 4]);
        other.point_indices = None;
        other.peak.coordinates = vec![truetype::q16::from(-1.0)];
        let variations = [one, other];
        assert_eq!(
            super::apply(&variations, &[0.5], &points, &[2]).unwrap(),
            [(5.0, 0.0), (60.0, 0.0), (115.0, 0.0), (0.0, 0.0)],
        );
        assert_eq!(
            super::apply(&variations, &[-1.0], &points, &[2]).unwrap(),
            [(0.0, 8.0), (50.0, 8.0), (100.0, 8.0), (0.0, 8.0)],
        );
        assert_eq!(
            super::apply(&variations, &[0.0], &points, &[2]).unwrap(),
            points
        );
    }
}
