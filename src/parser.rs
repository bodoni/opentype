use truetype::tables::Offsets;

use crate::tape::Read;
use crate::{Builder, Result, Table};

/// A parser of a font.
pub struct Parser {
    /// The offset table.
    pub offsets: Offsets,
}

impl Parser {
    /// Read a font.
    #[inline]
    pub fn read<T>(tape: &mut T) -> Result<Self>
    where
        T: crate::tape::Read,
    {
        Read::take(tape)
    }

    /// Check if the table exists.
    #[inline]
    pub fn exists<T: Table>(&self) -> bool {
        let tag = T::tag();
        self.offsets.records.iter().any(|record| record.tag == tag)
    }

    /// Jump to the position of the table.
    pub fn position<T, U>(&self, tape: &mut T) -> Result<Option<()>>
    where
        T: crate::tape::Read,
        U: Table,
    {
        let tag = U::tag();
        for record in &self.offsets.records {
            if record.tag == tag {
                #[cfg(not(feature = "ignore-invalid-checksums"))]
                if record.checksum != record.checksum(tape)? {
                    raise!("found a malformed font table with {:?}", record.tag);
                }
                Read::jump(tape, record.offset as u64)?;
                return Ok(Some(()));
            }
        }
        Ok(None)
    }

    /// Read all the tables into a builder.
    pub fn builder<T>(&self, tape: &mut T) -> Result<Builder>
    where
        T: crate::tape::Read,
    {
        let mut builder = Builder::new(self.offsets.version.into());
        for record in &self.offsets.records {
            #[cfg(not(feature = "ignore-invalid-checksums"))]
            if record.checksum != record.checksum(tape)? {
                raise!("found a malformed font table with {:?}", record.tag);
            }
            Read::jump(tape, record.offset as u64)?;
            builder.insert(&record.tag.0, tape.take_bytes(record.size as usize)?);
        }
        Ok(builder)
    }

    /// Read a table.
    #[inline]
    pub fn take<T, U>(&self, tape: &mut T) -> Result<Option<U>>
    where
        T: crate::tape::Read,
        U: Table + crate::value::Read,
    {
        self.position::<T, U>(tape)?
            .map(|_| tape.take::<U>())
            .transpose()
    }

    /// Read a table given a parameter.
    pub fn take_given<T, U, V>(&self, tape: &mut T, parameter: V) -> Result<Option<U>>
    where
        T: crate::tape::Read,
        U: Table + crate::walue::Read<V>,
    {
        self.position::<T, U>(tape)?
            .map(|_| tape.take_given(parameter))
            .transpose()
    }
}

impl crate::value::Read for Parser {
    #[inline]
    fn read<T: crate::tape::Read>(tape: &mut T) -> Result<Self> {
        Ok(Self {
            offsets: tape.take()?,
        })
    }
}
