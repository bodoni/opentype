//! The [axis-variations table][1].
//!
//! [1]: https://learn.microsoft.com/en-us/typography/opentype/spec/avar

pub mod segment;

#[cfg(test)]
mod tests;

use bytewise::offset::Offset32;

use crate::Result;
use crate::variations::index::Map;
use crate::variations::item::Store;

/// An axis-variations table.
#[derive(Clone, Debug)]
pub enum Table {
    /// Version 1.
    Version1(Version1),
    /// Version 2.
    Version2(Version2),
}

table! {
    /// An axis-variations table of version 1.
    pub struct Version1 { // 'avar' header
        major_version: u16 = 1,          // majorVersion
        minor_version: u16 = 0,          // minorVersion
        reserved: u16 = 0,               // reserved
        axis_count: u16,                 // axisCount
        #[count(axis_count)]
        segments: Vec<segment::Records>, // axisSegmentMaps
    }
}

table! {
    /// An axis-variations table of version 2.
    pub struct Version2 { // 'avar' header
        major_version: u16 = 2,              // majorVersion
        minor_version: u16 = 0,              // minorVersion
        reserved: u16 = 0,                   // reserved
        axis_count: u16,                     // axisCount
        #[count(axis_count)]
        segments: Vec<segment::Records>,     // axisSegmentMaps
        map: Option<Offset32<Map>>,          // axisIndexMapOffset
        variations: Option<Offset32<Store>>, // varStoreOffset
    }
}

impl Table {
    /// Return the segment maps, one per axis in the order of the font-variations table.
    #[inline]
    pub fn segments(&self) -> &[segment::Records] {
        match self {
            Self::Version1(table) => &table.segments,
            Self::Version2(table) => &table.segments,
        }
    }

    /// Return the delta-set index map, which can be present as of version 2.
    pub fn map(&self) -> Option<&Map> {
        match self {
            Self::Version2(table) => table.map.as_deref(),
            _ => None,
        }
    }

    /// Return the item-variation store, which can be present as of version 2.
    pub fn variations(&self) -> Option<&Store> {
        match self {
            Self::Version2(table) => table.variations.as_deref(),
            _ => None,
        }
    }
}

impl crate::value::Read for Table {
    fn read<T: crate::tape::Read>(tape: &mut T) -> Result<Self> {
        Ok(match tape.peek::<u32>()? {
            0x0001_0000 => Self::Version1(tape.take()?),
            0x0002_0000 => Self::Version2(tape.take()?),
            value => raise!(
                "found an unknown version of the axis-variations table ({}.{})",
                value >> 16,
                value & 0xffff,
            ),
        })
    }
}

graph! { @read Table }

variants! { Table { Version1, Version2 } }
