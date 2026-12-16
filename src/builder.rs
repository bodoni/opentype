use truetype::Tag;

use crate::{Parser, Result, Table};

/// A builder of a font.
///
/// Unlike [`Parser`], which reads a table from a tape when asked for, the tables are owned as
/// they are stored, so that they can be changed and written as a font.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Builder {
    /// The version of the font.
    pub version: Tag,
    /// The tags and the data of the tables in the order they are written in.
    pub tables: Vec<(Tag, Vec<u8>)>,
}

impl Builder {
    /// Create an instance without tables.
    #[inline]
    pub fn new(version: Tag) -> Self {
        Self {
            version,
            tables: Default::default(),
        }
    }

    /// Read the tables of a font in the order of the table records.
    #[inline]
    pub fn read<T>(tape: &mut T) -> Result<Self>
    where
        T: crate::tape::Read,
    {
        Parser::read(tape)?.builder(tape)
    }

    /// Write the tables as a font.
    ///
    /// The table records are sorted by tag, and the checksums are computed.
    pub fn write<T>(&self, tape: &mut T) -> Result<()>
    where
        T: crate::tape::Read + crate::tape::Write,
    {
        truetype::write(
            tape,
            self.version,
            self.tables.iter().map(|(tag, data)| (*tag, data)),
        )
    }

    /// Return the data of the table with a tag.
    #[inline]
    pub fn get(&self, tag: &[u8; 4]) -> Option<&[u8]> {
        self.tables
            .iter()
            .find(|(other, _)| other == tag)
            .map(|(_, data)| data.as_slice())
    }

    /// Set the data of the table with a tag, and return the previous ones, if any. A new table
    /// goes last.
    pub fn insert(&mut self, tag: &[u8; 4], data: Vec<u8>) -> Option<Vec<u8>> {
        match self.tables.iter_mut().find(|(other, _)| other == tag) {
            Some((_, value)) => Some(std::mem::replace(value, data)),
            _ => {
                self.tables.push((Tag(*tag), data));
                None
            }
        }
    }

    /// Remove the table with a tag, and return its data, if any.
    pub fn remove(&mut self, tag: &[u8; 4]) -> Option<Vec<u8>> {
        let index = self.tables.iter().position(|(other, _)| other == tag)?;
        Some(self.tables.remove(index).1)
    }

    /// Read a table.
    #[inline]
    pub fn take<T>(&self) -> Result<Option<T>>
    where
        T: Table + crate::value::Read,
    {
        use crate::tape::Read;

        self.get(&T::tag().0)
            .map(|data| std::io::Cursor::new(data).take())
            .transpose()
    }

    /// Read a table given a parameter.
    #[inline]
    pub fn take_given<T, U>(&self, parameter: U) -> Result<Option<T>>
    where
        T: Table + crate::walue::Read<U>,
    {
        use crate::tape::Read;

        self.get(&T::tag().0)
            .map(|data| std::io::Cursor::new(data).take_given(parameter))
            .transpose()
    }

    /// Write a table, replacing the current one, if any.
    #[inline]
    pub fn set<T>(&mut self, table: &T) -> Result<()>
    where
        T: Table + crate::value::Write,
    {
        self.insert(&T::tag().0, table.to_bytes()?);
        Ok(())
    }
}
