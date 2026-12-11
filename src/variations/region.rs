//! Variation regions.

use truetype::q16;

use crate::Result;

table! {
    /// Variation regions.
    pub struct Records { // VariationRegionList
        axis_count: u16,   // axisCount
        record_count: u16, // regionCount

        records: Vec<Record> |this, tape| { // variationRegions
            (0..this.record_count)
                .map(|_| {
                    Ok(Record {
                        coordinates: tape.take_given(this.axis_count as usize)?,
                    })
                })
                .collect::<Result<Vec<_>>>()
        },
    }
}

table! {
    @define
    /// A variation region.
    pub struct Record { // VariationRegion
        coordinates: Vec<Coordinates>, // regionAxes
    }
}

table! {
    /// Coordinates of a variation region along an axis.
    #[derive(Copy)]
    pub struct Coordinates { // RegionAxisCoordinates
        start: q16, // startCoord
        peak: q16,  // peakCoord
        end: q16,   // endCoord
    }
}

impl Record {
    /// Compute the scalar of the region given normalized coordinates.
    ///
    /// The coordinates are given per axis in the order of the font-variations table, and the
    /// missing ones are taken to be zero. The scalar is zero outside the region, one at the peak,
    /// and in between otherwise.
    pub fn scalar(&self, coordinates: &[f32]) -> f32 {
        let mut scalar = 1.0;
        for (i, value) in self.coordinates.iter().enumerate() {
            scalar *= value.scalar(coordinates.get(i).copied().unwrap_or(0.0));
            if scalar == 0.0 {
                break;
            }
        }
        scalar
    }
}

impl Coordinates {
    /// Compute the scalar along the axis given a normalized coordinate.
    ///
    /// An axis whose peak is zero or whose coordinates are malformed does not take part and gives
    /// one.
    pub fn scalar(&self, coordinate: f32) -> f32 {
        let (start, peak, end) = (
            f32::from(self.start),
            f32::from(self.peak),
            f32::from(self.end),
        );
        if peak == 0.0 || start > peak || peak > end || start < 0.0 && end > 0.0 {
            1.0
        } else if coordinate < start || coordinate > end {
            0.0
        } else if coordinate == peak {
            1.0
        } else if coordinate < peak {
            (coordinate - start) / (peak - start)
        } else {
            (end - coordinate) / (end - peak)
        }
    }
}

impl crate::value::Write for Record {
    #[inline]
    fn write<T: crate::tape::Write>(&self, tape: &mut T) -> Result<()> {
        tape.give(&*self.coordinates)
    }
}

graph! { @write Record }

#[cfg(test)]
mod tests {
    use truetype::q16;

    use super::{Coordinates, Record};

    #[test]
    fn scalar() {
        let coordinates = |start: f32, peak: f32, end: f32| Coordinates {
            start: q16((start * 16384.0) as i16),
            peak: q16((peak * 16384.0) as i16),
            end: q16((end * 16384.0) as i16),
        };

        let value = coordinates(0.0, 1.0, 1.0);
        for (coordinate, scalar) in [(-0.5, 0.0), (0.0, 0.0), (0.25, 0.25), (1.0, 1.0)] {
            assert_eq!(value.scalar(coordinate), scalar);
        }
        let value = coordinates(-1.0, -1.0, 0.0);
        for (coordinate, scalar) in [(-1.0, 1.0), (-0.25, 0.25), (0.0, 0.0), (0.5, 0.0)] {
            assert_eq!(value.scalar(coordinate), scalar);
        }
        let value = coordinates(0.25, 0.5, 1.0);
        for (coordinate, scalar) in [(0.25, 0.0), (0.375, 0.5), (0.5, 1.0), (0.75, 0.5)] {
            assert_eq!(value.scalar(coordinate), scalar);
        }
        // An axis with a zero peak or malformed coordinates does not take part.
        assert_eq!(coordinates(0.0, 0.0, 0.0).scalar(0.5), 1.0);
        assert_eq!(coordinates(-1.0, 0.5, 1.0).scalar(-0.5), 1.0);
        assert_eq!(coordinates(0.5, 0.25, 1.0).scalar(0.0), 1.0);

        let record = Record {
            coordinates: vec![coordinates(0.0, 1.0, 1.0), coordinates(-1.0, -1.0, 0.0)],
        };
        assert_eq!(record.scalar(&[0.5, -0.5]), 0.25);
        assert_eq!(record.scalar(&[0.5, 0.5]), 0.0);
        assert_eq!(record.scalar(&[0.5]), 0.0);
    }
}
