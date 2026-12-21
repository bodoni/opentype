//! The [font-variations table][1].
//!
//! [1]: https://learn.microsoft.com/en-us/typography/opentype/spec/fvar

pub mod axis;
pub mod instance;

#[cfg(test)]
mod tests;

use truetype::Result;

table! {
    @define
    /// A font-variations table.
    pub struct Table {
        header: Header,                          // Font variations header
        axis_records: Vec<axis::Record>,         // axes
        instance_records: Vec<instance::Record>, // instances
    }
}

table! {
    @read
    /// The header of a font-variations table.
    #[derive(Copy)]
    pub struct Header { // Font variations header
        major_version: u16,  // majorVersion
        minor_version: u16,  // minorVersion
        axis_offset: u16,    // axesArrayOffset
        reserved: u16 = 2,   // reserved
        axis_count: u16,     // axisCount
        axis_size: u16,      // axisSize
        instance_count: u16, // instanceCount
        instance_size: u16,  // instanceSize
    }
}

impl crate::value::Read for Table {
    fn read<T: crate::tape::Read>(tape: &mut T) -> Result<Self> {
        let mut position = tape.position()?;
        let header: Header = tape.take()?;
        position += header.axis_offset as u64;
        let axis_records = (0..header.axis_count as u64)
            .map(|i| {
                tape.jump(position + i * header.axis_size as u64)?;
                tape.take()
            })
            .collect::<Result<Vec<_>>>()?;
        position += header.axis_count as u64 * header.axis_size as u64;
        let instance_records = (0..header.instance_count as u64)
            .map(|i| {
                tape.jump(position + i * header.instance_size as u64)?;
                tape.take_given((header.axis_count, header.instance_size))
            })
            .collect::<Result<Vec<_>>>()?;
        Ok(Self {
            header,
            axis_records,
            instance_records,
        })
    }
}
