//! The delta-set index map.

use crate::Result;

/// A delta-set index map.
#[derive(Clone, Debug, Default)]
#[rustfmt::skip]
pub struct Map { // DeltaSetIndexMap
    pub format: u8,       // format
    pub entry_format: u8, // entryFormat
    pub entry_count: u32, // mapCount
    pub data: Vec<u8>,    // mapData
}

impl Map {
    /// Return the outer and inner indices of a delta set.
    ///
    /// An index past the end is mapped to the last entry.
    pub fn get(&self, index: u32) -> Option<(u16, u16)> {
        let size = self.entry_size();
        let index = index.min(self.entry_count.checked_sub(1)?) as usize;
        let entry = self
            .data
            .get(index * size..(index + 1) * size)?
            .iter()
            .fold(0u32, |value, byte| (value << 8) | *byte as u32);
        let bit_count = (self.entry_format & 0x0f) as u32 + 1;
        Some((
            (entry >> bit_count) as u16,
            (entry & ((1 << bit_count) - 1)) as u16,
        ))
    }

    #[inline]
    fn entry_size(&self) -> usize {
        ((self.entry_format & 0x30) >> 4) as usize + 1
    }
}

impl crate::value::Read for Map {
    fn read<T: crate::tape::Read>(tape: &mut T) -> Result<Self> {
        let format = tape.take()?;
        let entry_format = tape.take()?;
        let count = match format {
            0 => tape.take::<u16>()? as u32,
            1 => tape.take::<u32>()?,
            value => raise!("found an unknown format of the delta-set index map ({value})"),
        };
        let mut table = Self {
            format,
            entry_format,
            entry_count: count,
            data: vec![],
        };
        let size = count as u64 * table.entry_size() as u64;
        std::io::Read::read_to_end(&mut std::io::Read::take(&mut *tape, size), &mut table.data)?;
        if table.data.len() as u64 != size {
            raise!("found a malformed delta-set index map");
        }
        Ok(table)
    }
}

impl crate::value::Write for Map {
    fn write<T: crate::tape::Write>(&self, tape: &mut T) -> Result<()> {
        tape.give(&self.format)?;
        tape.give(&self.entry_format)?;
        match self.format {
            0 => match u16::try_from(self.entry_count) {
                Ok(count) => tape.give(&count)?,
                _ => raise!("found too many entries in a delta-set index map"),
            },
            _ => tape.give(&self.entry_count)?,
        }
        tape.give_bytes(&self.data)
    }
}

graph! { @write Map }

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use super::Map;
    use crate::value::Read;

    macro_rules! ok(($result:expr) => ($result.unwrap()));

    #[test]
    fn read() {
        let table = ok!(Map::read(&mut Cursor::new(vec![
            0, 0x13, 0, 3, 0x00, 0x00, 0x00, 0x13, 0xff, 0xff,
        ])));
        assert_eq!(table.entry_count, 3);
        assert_eq!(table.get(0), Some((0, 0)));
        assert_eq!(table.get(1), Some((1, 3)));
        assert_eq!(table.get(2), Some((0x0fff, 0x0f)));
        assert_eq!(table.get(3), Some((0x0fff, 0x0f)));

        let table = ok!(Map::read(&mut Cursor::new(vec![1, 0x00, 0, 0, 0, 2, 2, 3])));
        assert_eq!(table.entry_count, 2);
        assert_eq!(table.get(0), Some((1, 0)));
        assert_eq!(table.get(1), Some((1, 1)));

        let table = ok!(Map::read(&mut Cursor::new(vec![0, 0x00, 0, 0])));
        assert_eq!(table.get(0), None);

        assert!(Map::read(&mut Cursor::new(vec![0, 0x10, 0, 2, 1, 2, 3])).is_err());
        assert!(Map::read(&mut Cursor::new(vec![2, 0x00, 0, 0])).is_err());
    }
}
