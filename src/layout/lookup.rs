//! The lookup list.

use std::collections::BTreeSet;

use bytewise::offset::Offset16;

use crate::Result;

/// A lookup list.
#[derive(Clone, Debug)]
#[rustfmt::skip]
pub struct Records<T> { // LookupList
    pub record_count: u16,                 // lookupCount
    pub records: Vec<Offset16<Record<T>>>, // lookupOffsets
}

/// A lookup record.
#[derive(Clone, Debug)]
#[rustfmt::skip]
pub struct Record<T> { // Lookup
    pub r#type: u16,                     // lookupType
    pub flags: Flags,                    // lookupFlag
    pub table_count: u16,                // subTableCount
    pub tables: Vec<Offset16<T>>,        // subtableOffsets
    pub mark_filtering_set: Option<u16>, // markFilteringSet
}

/// A type of lookup.
pub trait Type {
    /// Return the indices of the lookups referred to.
    fn lookup_indices(&self) -> BTreeSet<u16>;

    /// Return the type and the table of an extension if it is one.
    fn extension(&self) -> Option<(u16, &Self)> {
        None
    }

    /// Wrap a table of a type into an extension, and return the type of extensions together
    /// with the extension.
    fn wrap(r#type: u16, table: Self) -> (u16, Self)
    where
        Self: Sized;
}

flags! {
    /// Lookup flags.
    pub struct Flags(u16) {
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
            record_count: 0,
            records: vec![],
        }
    }
}

impl<T: Type> Records<T> {
    // Turn the last lookups of a count into extensions unless they are already.
    pub(crate) fn promote(&mut self, count: usize) {
        for record in self.records.iter_mut().rev().take(count) {
            record.promote();
        }
    }
}

impl<T: Type> Record<T> {
    // Turn the lookup into an extension unless it is already.
    fn promote(&mut self) {
        if self.tables.iter().any(|table| table.extension().is_some()) {
            return;
        }
        let mut r#type = self.r#type;
        self.tables = std::mem::take(&mut self.tables)
            .into_iter()
            .map(|table| {
                let (other, table) = T::wrap(self.r#type, table.0);
                r#type = other;
                Offset16(table)
            })
            .collect();
        self.r#type = r#type;
    }
}

impl<T: crate::graph::Read<u16>> crate::graph::Read for Records<T> {
    fn read<U: crate::tape::Read>(tape: &mut U, base: u64, _: ()) -> Result<Self> {
        let record_count = tape.take::<u16>()?;
        let records = (0..record_count)
            .map(|_| crate::graph::Read::read(tape, base, ()))
            .collect::<Result<_>>()?;
        Ok(Self {
            record_count,
            records,
        })
    }
}

impl<T: crate::graph::Read<u16>> crate::graph::Read for Record<T> {
    fn read<U: crate::tape::Read>(tape: &mut U, base: u64, _: ()) -> Result<Self> {
        let r#type = tape.take()?;
        let flags = tape.take::<Flags>()?;
        let table_count = tape.take::<u16>()?;
        let tables = (0..table_count)
            .map(|_| crate::graph::Read::read(tape, base, r#type))
            .collect::<Result<_>>()?;
        let mark_filtering_set = if flags.has_mark_filtering() {
            Some(tape.take()?)
        } else {
            None
        };
        Ok(Self {
            r#type,
            flags,
            table_count,
            tables,
            mark_filtering_set,
        })
    }
}

impl<T: crate::graph::Write> crate::graph::Write for Records<T> {
    fn write(&self, graph: &mut crate::graph::Graph, _: ()) -> Result<()> {
        // The count is computed.
        graph.give(&count(self.records.len())?)?;
        graph.put(&self.records)
    }
}

impl<T: crate::graph::Write> crate::graph::Write for Record<T> {
    fn write(&self, graph: &mut crate::graph::Graph, _: ()) -> Result<()> {
        // The count is computed, and the mark-filtering set is written as the flags require.
        graph.give(&self.r#type)?;
        graph.give(&self.flags)?;
        graph.give(&count(self.tables.len())?)?;
        graph.put(&self.tables)?;
        if self.flags.has_mark_filtering() {
            match self.mark_filtering_set {
                Some(value) => graph.give(&value)?,
                _ => raise!("found no mark-filtering set in a lookup"),
            }
        }
        Ok(())
    }
}

fn count(value: usize) -> Result<u16> {
    match u16::try_from(value) {
        Ok(value) => Ok(value),
        _ => raise!("found too many entries in a lookup list"),
    }
}
