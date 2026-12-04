//! The lookup list.

use std::collections::BTreeSet;

use crate::Result;

/// A lookup list.
#[derive(Clone, Debug)]
#[rustfmt::skip]
pub struct Records<T> { // LookupList
    pub count: u16, // lookupCount
    pub offsets: Vec<u16>, // lookupOffsets

    pub records: Vec<Record<T>>,
}

/// A lookup record.
#[derive(Clone, Debug)]
#[rustfmt::skip]
pub struct Record<T> { // Lookup
    pub r#type: u16, // lookupType
    pub flags: Flags, // lookupFlag
    pub table_count: u16, // subTableCount
    pub table_offsets: Vec<u16>, // subTableOffsets
    pub mark_filtering_set: Option<u16>, // markFilteringSet

    pub tables: Vec<T>,
}

/// A type of lookup.
pub trait Type {
    /// Return the indices of the lookups referred to.
    fn lookup_indices(&self) -> BTreeSet<u16>;

    /// Return the type and the table of an extension if it is one.
    fn extension(&self) -> Option<(u16, &Self)> {
        None
    }
}

flags! {
    /// Lookup flags.
    pub Flags(u16) {
        0b0000_0000_0000_0001 => is_right_to_left,
        0b0000_0000_0000_0010 => should_ignore_base_glyphs,
        0b0000_0000_0000_0100 => should_ignore_ligature,
        0b0000_0000_0000_1000 => should_ignore_marks,
        0b0000_0000_0001_0000 => has_mark_filtering,
        0b0000_0000_1110_0000 => is_invalid,
    }
}

impl<T> Default for Records<T> {
    #[inline]
    fn default() -> Self {
        Self {
            count: 0,
            offsets: vec![],
            records: vec![],
        }
    }
}

impl<U> crate::value::Read for Records<U>
where
    U: crate::walue::Read<'static, Parameter = u16>,
{
    fn read<T: crate::tape::Read>(tape: &mut T) -> Result<Self> {
        let position = tape.position()?;
        let count = tape.take::<u16>()?;
        let offsets: Vec<u16> = tape.take_given(count as usize)?;
        let records = jump_take!(@unwrap tape, position, count, offsets);
        Ok(Records {
            count,
            offsets,
            records,
        })
    }
}

impl<U> crate::value::Read for Record<U>
where
    U: crate::walue::Read<'static, Parameter = u16>,
{
    fn read<T: crate::tape::Read>(tape: &mut T) -> Result<Self> {
        let position = tape.position()?;
        let r#type = tape.take()?;
        let flags = tape.take::<Flags>()?;
        let table_count = tape.take::<u16>()?;
        let table_offsets: Vec<u16> = tape.take_given(table_count as usize)?;
        let mark_filtering_set = if flags.has_mark_filtering() {
            Some(tape.take()?)
        } else {
            None
        };
        let tables = jump_take_given!(@unwrap tape, position, table_count, table_offsets, r#type);
        Ok(Record {
            r#type,
            flags,
            table_count,
            table_offsets,
            mark_filtering_set,
            tables,
        })
    }
}

impl<U: crate::value::Write> crate::value::Write for Records<U> {
    fn write<T: crate::tape::Write>(&self, tape: &mut T) -> Result<()> {
        // The count and the offsets are computed, and the records follow the offsets.
        let records = self
            .records
            .iter()
            .map(crate::value::Write::to_bytes)
            .collect::<Result<Vec<_>>>()?;
        let (offsets, records) = crate::offset::arrange(2 + 2 * records.len(), records);
        tape.give(&crate::offset::narrow(offsets.len())?)?;
        for offset in offsets {
            tape.give(&crate::offset::narrow(offset)?)?;
        }
        for record in records {
            tape.give_bytes(&record)?;
        }
        Ok(())
    }
}

impl<U: crate::value::Write> crate::value::Write for Record<U> {
    fn write<T: crate::tape::Write>(&self, tape: &mut T) -> Result<()> {
        // The count and the offsets are computed, and the tables follow the offsets.
        let tables = self
            .tables
            .iter()
            .map(crate::value::Write::to_bytes)
            .collect::<Result<Vec<_>>>()?;
        let start = 6
            + 2 * tables.len()
            + if self.flags.has_mark_filtering() {
                2
            } else {
                0
            };
        let (offsets, tables) = crate::offset::arrange(start, tables);
        tape.give(&self.r#type)?;
        tape.give(&self.flags)?;
        tape.give(&crate::offset::narrow(offsets.len())?)?;
        for offset in offsets {
            tape.give(&crate::offset::narrow(offset)?)?;
        }
        if self.flags.has_mark_filtering() {
            match self.mark_filtering_set {
                Some(value) => tape.give(&value)?,
                _ => raise!("found no mark-filtering set in a lookup"),
            }
        }
        for table in tables {
            tape.give_bytes(&table)?;
        }
        Ok(())
    }
}
