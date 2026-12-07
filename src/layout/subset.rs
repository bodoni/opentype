use std::collections::{BTreeMap, BTreeSet};

use bytewise::offset::Offset16;
use truetype::GlyphID;
use truetype::glyph::{Mapping, Remap};

use crate::layout::context::{self, rule};
use crate::layout::{class, coverage, directory};

impl coverage::Record {
    // Remap the glyphs and return the original coverage indices of the glyphs kept, in order.
    pub(crate) fn remap_indices(&mut self, mapping: &Mapping) -> Vec<usize> {
        let (glyph_ids, indices): (Vec<_>, Vec<_>) = self
            .iter()
            .filter_map(|(glyph_id, index)| {
                mapping
                    .get(glyph_id)
                    .map(|glyph_id| (glyph_id, index as usize))
            })
            .unzip();
        *self = Self::from_glyph_ids(&glyph_ids);
        indices
    }
}

impl Remap for coverage::Record {
    #[inline]
    fn remap(&mut self, mapping: &Mapping) -> bool {
        !self.remap_indices(mapping).is_empty()
    }
}

// A mapping from original classes to new ones.
pub(crate) type Classes = BTreeMap<u16, u16>;

impl class::Record {
    // Return the classes of the given glyphs, class zero included, numbered anew consecutively
    // in their order, as a mapping from the original classes to the new ones.
    pub(crate) fn renumber<T: IntoIterator<Item = GlyphID>>(&self, glyph_ids: T) -> Classes {
        let classes = glyph_ids
            .into_iter()
            .map(|glyph_id| self.get(glyph_id))
            .chain([0])
            .collect::<BTreeSet<_>>();
        classes.into_iter().zip(0..).collect()
    }

    // Remap the glyphs and the classes, with the glyphs of the classes that are dropped moved to
    // class zero.
    pub(crate) fn remap_classes<F>(&mut self, mapping: &Mapping, class: F)
    where
        F: Fn(u16) -> Option<u16>,
    {
        // The glyphs not kept can be in any class, and hence ranges extend over them, joining
        // the kept glyphs of the same class that follow one another.
        let mut ranges: Vec<class::range::Record> = vec![];
        let mut previous = 0;
        for (glyph_id, other_glyph_id) in mapping.iter() {
            let index = class(self.get(glyph_id)).unwrap_or(0);
            if index != 0 {
                match ranges.last_mut() {
                    Some(record) if previous == index && record.index == index => {
                        record.end_glyph_id = other_glyph_id;
                    }
                    _ => ranges.push(class::range::Record {
                        start_glyph_id: other_glyph_id,
                        end_glyph_id: other_glyph_id,
                        index,
                    }),
                }
            }
            previous = index;
        }
        *self = Self::from_ranges(ranges);
    }
}

impl Remap for class::Record {
    #[inline]
    fn remap(&mut self, mapping: &Mapping) -> bool {
        self.remap_classes(mapping, Some);
        true
    }
}

impl Remap for context::Record {
    fn remap(&mut self, mapping: &Mapping) -> bool {
        match self {
            Self::Format1(table) => {
                aligned(&mut table.coverage, &mut table.rules, mapping, |rules| {
                    rules.remap(mapping)
                });
                table.rule_count = count(table.rules.len());
                !table.rules.is_empty()
            }
            Self::Format2(table) => {
                // The classes of no glyph kept are dropped together with the rules referring to
                // them, and so are the rule sets of the classes of no glyph covered.
                let glyph_ids = mapping.iter().map(|(glyph_id, _)| glyph_id);
                let classes = table.class.renumber(glyph_ids);
                let covered = covered(&table.coverage, &table.class, mapping);
                table.rules = rules(
                    std::mem::take(&mut table.rules),
                    &classes,
                    &covered,
                    |rules| rules.remap_classes(&classes),
                );
                table.rule_count = count(table.rules.len());
                table
                    .class
                    .remap_classes(mapping, |index| classes.get(&index).copied());
                table.coverage.remap(mapping) && !table.rules.is_empty()
            }
            Self::Format3(table) => coverages(&mut table.coverages, mapping),
        }
    }
}

impl Remap for context::ChainedRecord {
    fn remap(&mut self, mapping: &Mapping) -> bool {
        match self {
            Self::Format1(table) => {
                aligned(&mut table.coverage, &mut table.rules, mapping, |rules| {
                    rules.remap(mapping)
                });
                table.rule_count = count(table.rules.len());
                !table.rules.is_empty()
            }
            Self::Format2(table) => {
                // The classes of no glyph kept are dropped together with the rules referring to
                // them, and so are the rule sets of the classes of no glyph covered, with the
                // backtrack and lookahead classes treated likewise.
                let glyph_ids = || mapping.iter().map(|(glyph_id, _)| glyph_id);
                let renumber = |class: &Option<Offset16<class::Record>>| match class {
                    Some(class) => class.renumber(glyph_ids()),
                    _ => Classes::from([(0, 0)]),
                };
                let backward = renumber(&table.backward_class);
                let classes = table.class.renumber(glyph_ids());
                let forward = renumber(&table.forward_class);
                let covered = covered(&table.coverage, &table.class, mapping);
                table.rules = rules(
                    std::mem::take(&mut table.rules),
                    &classes,
                    &covered,
                    |rules| rules.remap_classes(&backward, &classes, &forward),
                );
                table.rule_count = count(table.rules.len());
                for (class, classes) in [
                    (&mut table.backward_class, &backward),
                    (&mut table.forward_class, &forward),
                ] {
                    if let Some(class) = class.as_mut() {
                        class.remap_classes(mapping, |index| classes.get(&index).copied());
                    }
                }
                table
                    .class
                    .remap_classes(mapping, |index| classes.get(&index).copied());
                table.coverage.remap(mapping) && !table.rules.is_empty()
            }
            Self::Format3(table) => {
                coverages(&mut table.backward_coverages, mapping)
                    & coverages(&mut table.coverages, mapping)
                    & coverages(&mut table.forward_coverages, mapping)
            }
        }
    }
}

impl Remap for rule::Record {
    #[inline]
    fn remap(&mut self, mapping: &Mapping) -> bool {
        // The rule is dropped if any of its glyphs is dropped.
        sequence(&mut self.glyph_ids, mapping)
    }
}

impl Remap for rule::Records {
    fn remap(&mut self, mapping: &Mapping) -> bool {
        self.records.retain_mut(|record| record.remap(mapping));
        self.record_count = count(self.records.len());
        !self.records.is_empty()
    }
}

impl Remap for rule::ChainedRecord {
    fn remap(&mut self, mapping: &Mapping) -> bool {
        // The rule is dropped if any of its glyphs is dropped.
        sequence(&mut self.backward_glyph_ids, mapping)
            && sequence(&mut self.glyph_ids, mapping)
            && sequence(&mut self.forward_glyph_ids, mapping)
    }
}

impl Remap for rule::ChainedRecords {
    fn remap(&mut self, mapping: &Mapping) -> bool {
        self.records.retain_mut(|record| record.remap(mapping));
        self.record_count = count(self.records.len());
        !self.records.is_empty()
    }
}

impl rule::ClassRecords {
    // Renumber the classes of the rules, dropping those referring to dropped classes, and
    // return whether any rule remains.
    pub(crate) fn remap_classes(&mut self, classes: &Classes) -> bool {
        self.records
            .retain_mut(|record| renumber(&mut record.indices, classes));
        self.record_count = count(self.records.len());
        !self.records.is_empty()
    }
}

impl rule::ChainedClassRecords {
    // Renumber the classes of the rules, dropping those referring to dropped classes, and
    // return whether any rule remains.
    pub(crate) fn remap_classes(
        &mut self,
        backward: &Classes,
        classes: &Classes,
        forward: &Classes,
    ) -> bool {
        self.records.retain_mut(|record| {
            renumber(&mut record.backward_indices, backward)
                && renumber(&mut record.indices, classes)
                && renumber(&mut record.forward_indices, forward)
        });
        self.record_count = count(self.records.len());
        !self.records.is_empty()
    }
}

impl<T: Remap> Remap for directory::Table<T> {
    fn remap(&mut self, mapping: &Mapping) -> bool {
        // Subtables are dropped when nothing remains, whereas lookups stay, even if empty, so that
        // their indices stay too.
        for record in self.lookups_mut().records.iter_mut() {
            record.tables.retain_mut(|table| table.remap(mapping));
            record.table_count = count(record.tables.len());
        }
        true
    }
}

// Remap a coverage together with the values aligned with it, dropping the values of dropped
// glyphs and those for which the given function returns false, which is called on each value of
// a kept glyph and can remap the value.
pub(crate) fn aligned<T, F>(
    coverage: &mut crate::layout::coverage::Record,
    values: &mut Vec<T>,
    mapping: &Mapping,
    mut keep: F,
) where
    F: FnMut(&mut T) -> bool,
{
    let indices = coverage.remap_indices(mapping);
    retain(values, &indices);
    let mut glyph_ids = coverage
        .iter()
        .map(|(glyph_id, _)| glyph_id)
        .collect::<Vec<_>>()
        .into_iter();
    let mut kept = Vec::with_capacity(values.len());
    values.retain_mut(|value| {
        let glyph_id = glyph_ids.next();
        let keep = keep(value);
        if keep {
            kept.extend(glyph_id);
        }
        keep
    });
    *coverage = crate::layout::coverage::Record::from_glyph_ids(&kept);
}

// Convert a count, which cannot overflow when values are dropped.
#[inline]
pub(crate) fn count<T: TryFrom<usize> + Default>(value: usize) -> T {
    T::try_from(value).unwrap_or_default()
}

// Keep the values at the given indices, which are increasing, as with the data aligned with a
// coverage.
pub(crate) fn retain<T>(values: &mut Vec<T>, indices: &[usize]) {
    let mut indices = indices.iter().copied().peekable();
    let mut index = 0;
    values.retain(|_| {
        let keep = indices.peek() == Some(&index);
        if keep {
            indices.next();
        }
        index += 1;
        keep
    });
}

// Remap coverages, and return whether none of them becomes empty.
fn coverages(values: &mut [Offset16<coverage::Record>], mapping: &Mapping) -> bool {
    values
        .iter_mut()
        .fold(true, |result, value| value.remap(mapping) & result)
}

// Return the original classes of the glyphs covered and kept.
fn covered(coverage: &coverage::Record, class: &class::Record, mapping: &Mapping) -> BTreeSet<u16> {
    coverage
        .iter()
        .filter(|(glyph_id, _)| mapping.get(*glyph_id).is_some())
        .map(|(glyph_id, _)| class.get(glyph_id))
        .collect()
}

// Move the rule sets of the classes covered to their new classes, dropping those for which the
// given function returns false, which renumbers the classes within the rules.
fn rules<T, F>(
    values: Vec<Option<Offset16<T>>>,
    classes: &Classes,
    covered: &BTreeSet<u16>,
    mut keep: F,
) -> Vec<Option<Offset16<T>>>
where
    F: FnMut(&mut T) -> bool,
{
    let mut result = Vec::new();
    for (index, value) in values.into_iter().enumerate() {
        let index = index as u16;
        let (Some(mut value), Some(other)) = (value, classes.get(&index)) else {
            continue;
        };
        if !covered.contains(&index) || !keep(&mut value) {
            continue;
        }
        let other = *other as usize;
        if result.len() <= other {
            result.resize_with(other + 1, || None);
        }
        result[other] = Some(value);
    }
    result
}

// Renumber classes unless any of them is dropped.
fn renumber(indices: &mut Vec<u16>, classes: &Classes) -> bool {
    match indices
        .iter()
        .map(|index| classes.get(index).copied())
        .collect::<Option<Vec<_>>>()
    {
        Some(values) => {
            *indices = values;
            true
        }
        _ => false,
    }
}

// Remap a sequence of glyphs unless any of them is dropped.
fn sequence(glyph_ids: &mut Vec<GlyphID>, mapping: &Mapping) -> bool {
    match glyph_ids
        .iter()
        .map(|glyph_id| mapping.get(*glyph_id))
        .collect::<Option<Vec<_>>>()
    {
        Some(values) => {
            *glyph_ids = values;
            true
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::retain;

    #[test]
    fn retain_indices() {
        let mut values = vec![10, 11, 12, 13, 14];
        retain(&mut values, &[0, 2, 3]);
        assert_eq!(values, [10, 12, 13]);
    }
}
