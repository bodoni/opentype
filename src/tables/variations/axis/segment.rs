//! Segment maps.

use truetype::q16;

table! {
    /// A segment map of an axis.
    pub struct Records { // SegmentMaps
        record_count: u16,    // positionMapCount
        #[count(record_count)]
        records: Vec<Record>, // axisValueMaps
    }
}

table! {
    /// A record of a segment map.
    #[derive(Copy)]
    pub struct Record { // AxisValueMap
        from_coordinate: q16, // fromCoordinate
        to_coordinate: q16,   // toCoordinate
    }
}

impl Records {
    /// Map a normalized coordinate.
    ///
    /// The coordinate is interpolated linearly between the two records enclosing it. A coordinate
    /// outside the records is shifted as the nearest one is, and it is left intact when there are
    /// no records.
    pub fn apply(&self, coordinate: f32) -> f32 {
        let (Some(first), Some(last)) = (self.records.first(), self.records.last()) else {
            return coordinate;
        };
        let (from, to) = (
            f32::from(first.from_coordinate),
            f32::from(first.to_coordinate),
        );
        if coordinate <= from {
            return coordinate - from + to;
        }
        let (from, to) = (
            f32::from(last.from_coordinate),
            f32::from(last.to_coordinate),
        );
        if coordinate >= from {
            return coordinate - from + to;
        }
        for pair in self.records.windows(2) {
            let end = f32::from(pair[1].from_coordinate);
            if coordinate > end {
                continue;
            }
            let start = f32::from(pair[0].from_coordinate);
            let (from, to) = (
                f32::from(pair[0].to_coordinate),
                f32::from(pair[1].to_coordinate),
            );
            if coordinate == end || start >= end {
                return to;
            }
            return from + (to - from) * (coordinate - start) / (end - start);
        }
        coordinate
    }
}
