//! The [glyph substitution][1].
//!
//! [1]: https://learn.microsoft.com/en-gb/typography/opentype/spec/gsub

pub mod alternate;
pub mod ligature;
pub mod sequence;
pub mod substitution;

#[cfg(test)]
mod tests;

use std::collections::BTreeSet;

use bytewise::offset::Offset32;
use truetype::GlyphID;

use crate::Result;
use crate::layout::{Directory, context, coverage};

/// A glyph-substitution table.
pub type Table = Directory<Type>;

/// A glyph-substitution type.
#[derive(Clone, Debug)]
pub enum Type {
    SingleSubstitution(substitution::Single),
    MultipleSubstitution(substitution::Multiple),
    AlternateSubstitution(substitution::Alternate),
    LigatureSubstitution(substitution::Ligature),
    ContextualSubstitution(context::Record),
    ChainedContextualSubstitution(context::ChainedRecord),
    ExtensionSubstitution(substitution::Extension),
    ReverseChainedContextualSubstitution(substitution::ReverseChainedContextual),
}

impl Directory<Type> {
    /// Compute the closure of a set of glyphs.
    ///
    /// The result contains the given glyphs and all the glyphs that can be reached from them via
    /// substitutions. All lookups are applied to all glyphs regardless of the scripts, languages,
    /// features, and contexts they are used in, and hence the result is a superset of what can
    /// actually be reached.
    pub fn closure(&self, glyph_ids: &BTreeSet<GlyphID>) -> BTreeSet<GlyphID> {
        self.close(glyph_ids, |_| true)
    }

    /// Compute the closure of a set of glyphs given feature tags.
    ///
    /// The result is the same as the one of [`Self::closure`] except that only the lookups
    /// given by [`Self::lookup_indices`] are applied.
    pub fn closure_given(
        &self,
        glyph_ids: &BTreeSet<GlyphID>,
        tags: &BTreeSet<truetype::Tag>,
    ) -> BTreeSet<GlyphID> {
        let lookup_indices = self.lookup_indices(tags);
        self.close(glyph_ids, |index| lookup_indices.contains(&(index as u16)))
    }

    fn close<F: Fn(usize) -> bool>(
        &self,
        glyph_ids: &BTreeSet<GlyphID>,
        filter: F,
    ) -> BTreeSet<GlyphID> {
        let mut glyph_ids = glyph_ids.clone();
        let mut values = vec![];
        loop {
            let count = glyph_ids.len();
            for (index, record) in self.lookups().records.iter().enumerate() {
                if !filter(index) {
                    continue;
                }
                for table in record.tables.iter() {
                    table.close(&glyph_ids, &mut values);
                    glyph_ids.extend(values.drain(..));
                }
            }
            if glyph_ids.len() == count {
                break;
            }
        }
        glyph_ids
    }
}

impl Type {
    fn close(&self, glyph_ids: &BTreeSet<GlyphID>, values: &mut Vec<GlyphID>) {
        fn cover<'l>(
            coverage: &'l coverage::Record,
            glyph_ids: &'l BTreeSet<GlyphID>,
        ) -> impl Iterator<Item = usize> + 'l {
            coverage
                .iter()
                .filter(|(glyph_id, _)| glyph_ids.contains(glyph_id))
                .map(|(_, index)| index as usize)
        }

        match self {
            Self::SingleSubstitution(substitution::Single::Format1(table)) => {
                values.extend(
                    table
                        .coverage
                        .iter()
                        .filter(|(glyph_id, _)| glyph_ids.contains(glyph_id))
                        .map(|(glyph_id, _)| glyph_id.wrapping_add_signed(table.delta_glyph_id)),
                );
            }
            Self::SingleSubstitution(substitution::Single::Format2(table)) => {
                values.extend(
                    cover(&table.coverage, glyph_ids)
                        .filter_map(|index| table.glyph_ids.get(index)),
                );
            }
            Self::MultipleSubstitution(table) => {
                values.extend(
                    cover(&table.coverage, glyph_ids)
                        .filter_map(|index| table.records.get(index))
                        .flat_map(|record| record.glyph_ids.iter()),
                );
            }
            Self::AlternateSubstitution(table) => {
                values.extend(
                    cover(&table.coverage, glyph_ids)
                        .filter_map(|index| table.records.get(index))
                        .flat_map(|record| record.glyph_ids.iter()),
                );
            }
            Self::LigatureSubstitution(table) => {
                values.extend(
                    cover(&table.coverage, glyph_ids)
                        .filter_map(|index| table.records.get(index))
                        .flat_map(|record| record.records.iter())
                        .filter(|record| {
                            record
                                .glyph_ids
                                .iter()
                                .all(|glyph_id| glyph_ids.contains(glyph_id))
                        })
                        .map(|record| record.glyph_id),
                );
            }
            // The lookups referenced by contextual substitutions are applied to all glyphs as any
            // other lookups, and hence there is nothing to do.
            Self::ContextualSubstitution(_) | Self::ChainedContextualSubstitution(_) => {}
            Self::ExtensionSubstitution(table) => table.table.close(glyph_ids, values),
            Self::ReverseChainedContextualSubstitution(table) => {
                values.extend(
                    cover(&table.coverage, glyph_ids)
                        .filter_map(|index| table.glyph_ids.get(index)),
                );
            }
        }
    }
}

impl crate::layout::lookup::Type for Type {
    fn lookup_indices(&self) -> BTreeSet<u16> {
        match self {
            Self::ContextualSubstitution(table) => table.lookup_indices(),
            Self::ChainedContextualSubstitution(table) => table.lookup_indices(),
            Self::ExtensionSubstitution(table) => table.table.lookup_indices(),
            _ => Default::default(),
        }
    }

    fn extension(&self) -> Option<(u16, &Self)> {
        match self {
            Self::ExtensionSubstitution(table) => Some((table.r#type, &**table.table)),
            _ => None,
        }
    }

    fn wrap(r#type: u16, table: Self) -> (u16, Self) {
        let table = substitution::Extension {
            format: 1,
            r#type,
            table: Offset32(Box::new(table)),
        };
        (7, Self::ExtensionSubstitution(table))
    }
}

impl crate::layout::mapping::Remap for Type {
    fn remap(&mut self, mapping: &crate::layout::mapping::Mapping) -> bool {
        match self {
            Self::SingleSubstitution(table) => table.remap(mapping),
            Self::MultipleSubstitution(table) => table.remap(mapping),
            Self::AlternateSubstitution(table) => table.remap(mapping),
            Self::LigatureSubstitution(table) => table.remap(mapping),
            Self::ContextualSubstitution(table) => table.remap(mapping),
            Self::ChainedContextualSubstitution(table) => table.remap(mapping),
            Self::ExtensionSubstitution(table) => table.remap(mapping),
            Self::ReverseChainedContextualSubstitution(table) => table.remap(mapping),
        }
    }
}

impl Default for Type {
    #[inline]
    fn default() -> Self {
        Self::SingleSubstitution(substitution::Single::Format1(Default::default()))
    }
}

impl crate::graph::Read<u16> for Type {
    fn read<T: crate::tape::Read>(tape: &mut T, _: u64, r#type: u16) -> Result<Self> {
        Ok(match r#type {
            1 => Self::SingleSubstitution(tape.take()?),
            2 => Self::MultipleSubstitution(tape.take()?),
            3 => Self::AlternateSubstitution(tape.take()?),
            4 => Self::LigatureSubstitution(tape.take()?),
            5 => Self::ContextualSubstitution(tape.take()?),
            6 => Self::ChainedContextualSubstitution(tape.take()?),
            7 => {
                // An extension cannot refer to another extension.
                if tape.stay(|tape| tape.take::<[u8; 4]>())?[2..] == [0, 7] {
                    raise!("found a malformed extension substitution");
                }
                Self::ExtensionSubstitution(tape.take()?)
            }
            8 => Self::ReverseChainedContextualSubstitution(tape.take()?),
            value => raise!("found an unknown type of glyph substitution ({value})"),
        })
    }
}

variants! {
    Type {
        SingleSubstitution,
        MultipleSubstitution,
        AlternateSubstitution,
        LigatureSubstitution,
        ContextualSubstitution,
        ChainedContextualSubstitution,
        ExtensionSubstitution,
        ReverseChainedContextualSubstitution,
    }
}

impl crate::graph::Write<u16> for Type {
    #[inline]
    fn write(&self, graph: &mut crate::graph::Graph, _: u16) -> Result<()> {
        graph.put(self)
    }
}
