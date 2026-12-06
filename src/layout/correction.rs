//! The adjustment correction.

use crate::Result;

/// An adjustment correction.
#[derive(Clone, Debug)]
pub enum Record {
    /// A device correction.
    Device(Device),
    /// A variation correction.
    Variation(Variation),
}

/// A type whose corrections can be visited.
pub trait Visit {
    /// Call a function on each correction held, recursively.
    fn visit(&mut self, function: &mut dyn FnMut(&mut Record));
}

table! {
    @define
    /// A device correction.
    pub struct Device { // Device
        start_size: u16,  // startSize
        end_size: u16,    // endSize
        format: u16,      // deltaFormat
        deltas: Vec<u16>, // deltaValue
    }
}

table! {
    /// A variation correction.
    pub struct Variation { // VariationIndex
        outer_index: u16, // deltaSetOuterIndex
        inner_index: u16, // deltaSetInnerIndex
        format: u16,      // deltaFormat
    }
}

impl crate::value::Read for Record {
    fn read<T: crate::tape::Read>(tape: &mut T) -> Result<Self> {
        Ok(match tape.peek::<(u32, u16)>()?.1 {
            1..=3 => Record::Device(tape.take()?),
            0x8000 => Record::Variation(tape.take()?),
            value => raise!("found an unknown format of the adjustment correction ({value})"),
        })
    }
}

impl crate::value::Write for Record {
    fn write<T: crate::tape::Write>(&self, tape: &mut T) -> Result<()> {
        match self {
            Record::Device(value) => tape.give(value),
            Record::Variation(value) => tape.give(value),
        }
    }
}

graph! { Record }

impl Visit for Record {
    #[inline]
    fn visit(&mut self, function: &mut dyn FnMut(&mut Record)) {
        function(self)
    }
}

impl<T: Visit> Visit for Option<T> {
    #[inline]
    fn visit(&mut self, function: &mut dyn FnMut(&mut Record)) {
        if let Some(value) = self {
            value.visit(function);
        }
    }
}

impl<T: Visit> Visit for Vec<T> {
    #[inline]
    fn visit(&mut self, function: &mut dyn FnMut(&mut Record)) {
        for value in self.iter_mut() {
            value.visit(function);
        }
    }
}

impl<T: Visit> Visit for Box<T> {
    #[inline]
    fn visit(&mut self, function: &mut dyn FnMut(&mut Record)) {
        (**self).visit(function)
    }
}

impl<T: Visit> Visit for bytewise::offset::Offset16<T> {
    #[inline]
    fn visit(&mut self, function: &mut dyn FnMut(&mut Record)) {
        self.0.visit(function)
    }
}

impl<T: Visit> Visit for bytewise::offset::Offset32<T> {
    #[inline]
    fn visit(&mut self, function: &mut dyn FnMut(&mut Record)) {
        self.0.visit(function)
    }
}

impl Default for Record {
    #[inline]
    fn default() -> Self {
        Record::Device(Device::default())
    }
}

impl crate::value::Read for Device {
    fn read<T: crate::tape::Read>(tape: &mut T) -> Result<Self> {
        let start_size = tape.take()?;
        let end_size = tape.take()?;
        if start_size > end_size {
            raise!("found a malformed device correction");
        }
        let format = tape.take()?;
        if format == 0 || format > 3 {
            raise!("found an unknown format of the device correction ({format})");
        }
        let count = (end_size - start_size) as usize + 1;
        let bit_count = (1 << format as usize) * count;
        let short_count = bit_count.div_ceil(16);
        let deltas = tape.take_given(short_count)?;
        Ok(Device {
            start_size,
            end_size,
            format,
            deltas,
        })
    }
}

impl crate::value::Write for Device {
    fn write<T: crate::tape::Write>(&self, tape: &mut T) -> Result<()> {
        tape.give(&self.start_size)?;
        tape.give(&self.end_size)?;
        tape.give(&self.format)?;
        tape.give(&*self.deltas)
    }
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use super::Device;
    use crate::value::{Read, Write};

    macro_rules! ok(($result:expr) => ($result.unwrap()));

    #[test]
    fn device() {
        // Four deltas of four bits fill exactly one word.
        let data = vec![0, 12, 0, 15, 0, 2, 0x12, 0x34, 0xFF, 0xFF];
        let table = ok!(Device::read(&mut Cursor::new(&data)));
        assert_eq!(table.deltas, [0x1234]);
        assert_eq!(ok!(table.to_bytes()), &data[..8]);

        // Five deltas of four bits take two words.
        let data = vec![0, 12, 0, 16, 0, 2, 0x12, 0x34, 0x50, 0x00];
        let table = ok!(Device::read(&mut Cursor::new(&data)));
        assert_eq!(table.deltas, [0x1234, 0x5000]);
        assert_eq!(ok!(table.to_bytes()), data);
    }
}
