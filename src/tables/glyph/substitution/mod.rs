//! The [glyph substitution][1].
//!
//! [1]: https://learn.microsoft.com/en-us/typography/opentype/spec/gsub

pub mod alternate;
pub mod ligature;
pub mod sequence;
#[allow(clippy::module_inception)]
pub mod substitution;

mod subset;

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
    /// The result includes the given glyphs and those reachable from them via substitutions. All
    /// lookups are applied regardless of scripts, languages, features, and contexts, and hence the
    /// result might be a superset of what is actually reachable.
    pub fn closure(&self, glyph_ids: &BTreeSet<GlyphID>) -> BTreeSet<GlyphID> {
        self.close(glyph_ids, |apply| {
            for record in self.lookups().records.iter() {
                record.tables.iter().for_each(|table| apply(table));
            }
        })
    }

    /// Compute the closure of a set of glyphs given feature tags.
    ///
    /// Only the lookups given by [`Self::lookup_indices`] are applied, unlike in
    /// [`Self::closure`].
    pub fn closure_given(
        &self,
        glyph_ids: &BTreeSet<GlyphID>,
        tags: &BTreeSet<truetype::Tag>,
    ) -> BTreeSet<GlyphID> {
        self.closure_with(glyph_ids, &self.lookup_indices(tags))
    }

    /// Compute the closure of a set of glyphs given lookup indices.
    ///
    /// Only the lookups given are applied, unlike in [`Self::closure`]. The indices can be
    /// obtained via [`Self::lookup_indices`] once and then used for any number of sets of glyphs,
    /// which gives what [`Self::closure_given`] does without finding the lookups anew.
    pub fn closure_with(
        &self,
        glyph_ids: &BTreeSet<GlyphID>,
        lookup_indices: &BTreeSet<u16>,
    ) -> BTreeSet<GlyphID> {
        self.close(glyph_ids, |apply| {
            for index in lookup_indices.iter() {
                if let Some(record) = self.lookups().records.get(*index as usize) {
                    record.tables.iter().for_each(|table| apply(table));
                }
            }
        })
    }

    // Compute the closure given a function going over the tables of the lookups to apply.
    fn close<F>(&self, glyph_ids: &BTreeSet<GlyphID>, each: F) -> BTreeSet<GlyphID>
    where
        F: Fn(&mut dyn FnMut(&Type)),
    {
        // The glyphs found so far, and the ones among them that the lookups have not been applied
        // to yet, both sorted.
        let mut glyph_ids = glyph_ids.iter().copied().collect::<Vec<_>>();
        let mut recent = glyph_ids.clone();
        let mut values = vec![];
        while !recent.is_empty() {
            each(&mut |table| table.close(&glyph_ids, &recent, &mut values));
            values.sort_unstable();
            values.dedup();
            values.retain(|glyph_id| glyph_ids.binary_search(glyph_id).is_err());
            if !values.is_empty() {
                glyph_ids.extend(values.iter().copied());
                glyph_ids.sort_unstable();
            }
            std::mem::swap(&mut recent, &mut values);
            values.clear();
        }
        glyph_ids.into_iter().collect()
    }
}

impl Type {
    // Find what the glyphs lead to, the glyphs being sorted. A substitution of one glyph is
    // applied to the recent glyphs only, as the other ones have been through it already, while a
    // ligature is looked for among all the glyphs, as any of its glyphs can be the one that
    // completes it.
    fn close(&self, glyph_ids: &[GlyphID], recent: &[GlyphID], values: &mut Vec<GlyphID>) {
        match self {
            Self::SingleSubstitution(substitution::Single::Format1(table)) => {
                values.extend(
                    cover(&table.coverage, recent)
                        .map(|(glyph_id, _)| glyph_id.wrapping_add_signed(table.delta_glyph_id)),
                );
            }
            Self::SingleSubstitution(substitution::Single::Format2(table)) => {
                values.extend(
                    cover(&table.coverage, recent)
                        .filter_map(|(_, index)| table.glyph_ids.get(index)),
                );
            }
            Self::MultipleSubstitution(table) => {
                values.extend(
                    cover(&table.coverage, recent)
                        .filter_map(|(_, index)| table.records.get(index))
                        .flat_map(|record| record.glyph_ids.iter()),
                );
            }
            Self::AlternateSubstitution(table) => {
                values.extend(
                    cover(&table.coverage, recent)
                        .filter_map(|(_, index)| table.records.get(index))
                        .flat_map(|record| record.glyph_ids.iter()),
                );
            }
            Self::LigatureSubstitution(table) => {
                values.extend(
                    cover(&table.coverage, glyph_ids)
                        .filter_map(|(_, index)| table.records.get(index))
                        .flat_map(|record| record.records.iter())
                        .filter(|record| {
                            record
                                .glyph_ids
                                .iter()
                                .all(|glyph_id| glyph_ids.binary_search(glyph_id).is_ok())
                        })
                        .map(|record| record.glyph_id),
                );
            }
            // The lookups referenced by contextual substitutions are applied to all glyphs as any
            // other lookups, and hence there is nothing to do.
            Self::ContextualSubstitution(_) | Self::ChainedContextualSubstitution(_) => {}
            Self::ExtensionSubstitution(table) => table.table.close(glyph_ids, recent, values),
            Self::ReverseChainedContextualSubstitution(table) => {
                values.extend(
                    cover(&table.coverage, recent)
                        .filter_map(|(_, index)| table.glyph_ids.get(index)),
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

// Return the glyphs that are both in a coverage and among the sorted ones given along with their
// coverage indices. The fewer of the two are gone over and looked up among the other ones.
fn cover<'l>(
    coverage: &'l coverage::Record,
    glyph_ids: &'l [GlyphID],
) -> impl Iterator<Item = (GlyphID, usize)> + 'l {
    let (one, two) = if glyph_ids.len() < coverage.count() {
        let values = glyph_ids
            .iter()
            .filter_map(|glyph_id| coverage.get(*glyph_id).map(|index| (*glyph_id, index)));
        (Some(values), None)
    } else {
        let values = coverage
            .iter()
            .filter(|(glyph_id, _)| glyph_ids.binary_search(glyph_id).is_ok());
        (None, Some(values))
    };
    one.into_iter()
        .flatten()
        .chain(two.into_iter().flatten())
        .map(|(glyph_id, index)| (glyph_id, index as usize))
}
