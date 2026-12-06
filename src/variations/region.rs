//! Variation regions.

use truetype::q16;

use crate::Result;

table! {
    /// Variation regions.
    pub struct Records { // VariationRegionList
        axis_count: u16,   // axisCount
        region_count: u16, // regionCount

        records: Vec<Record> |this, tape| { // variationRegions
            (0..this.region_count)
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

impl crate::value::Write for Record {
    #[inline]
    fn write<T: crate::tape::Write>(&self, tape: &mut T) -> Result<()> {
        tape.give(&*self.coordinates)
    }
}

graph! { @write Record }
