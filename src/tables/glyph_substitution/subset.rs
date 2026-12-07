use bytewise::offset::Offset16;
use truetype::GlyphID;
use truetype::glyph::{Mapping, Remap};

use crate::layout::coverage;
use crate::layout::subset::{aligned, count};
use crate::tables::glyph_substitution::{Type, alternate, ligature, sequence, substitution};

impl Remap for substitution::Single {
    fn remap(&mut self, mapping: &Mapping) -> bool {
        // A glyph is kept along with its substitute, both of which are to be kept, and the delta
        // is kept if it is the same for all glyphs.
        let pairs = match self {
            Self::Format1(table) => table
                .coverage
                .iter()
                .map(|(glyph_id, _)| (glyph_id, glyph_id.wrapping_add(table.delta_glyph_id as u16)))
                .collect::<Vec<_>>(),
            Self::Format2(table) => table
                .coverage
                .iter()
                .filter_map(|(glyph_id, index)| {
                    table
                        .glyph_ids
                        .get(index as usize)
                        .map(|other| (glyph_id, *other))
                })
                .collect(),
        };
        let pairs = pairs
            .into_iter()
            .filter_map(|(glyph_id, other)| Some((mapping.get(glyph_id)?, mapping.get(other)?)))
            .collect::<Vec<_>>();
        let glyph_ids = pairs
            .iter()
            .map(|(glyph_id, _)| *glyph_id)
            .collect::<Vec<_>>();
        let coverage = Offset16(coverage::Record::from_glyph_ids(&glyph_ids));
        let delta = |(glyph_id, other): &(GlyphID, GlyphID)| other.wrapping_sub(*glyph_id);
        *self = match pairs.first().map(delta) {
            Some(value) if pairs.iter().all(|pair| delta(pair) == value) => {
                Self::Format1(substitution::Single1 {
                    format: 1,
                    coverage,
                    delta_glyph_id: value as i16,
                })
            }
            _ => Self::Format2(substitution::Single2 {
                format: 2,
                coverage,
                glyph_count: count(pairs.len()),
                glyph_ids: pairs.into_iter().map(|(_, other)| other).collect(),
            }),
        };
        !glyph_ids.is_empty()
    }
}

impl Remap for substitution::Multiple {
    fn remap(&mut self, mapping: &Mapping) -> bool {
        // A sequence is dropped if any of its substitutes is dropped.
        aligned(&mut self.coverage, &mut self.records, mapping, |record| {
            record.remap(mapping)
        });
        self.record_count = count(self.records.len());
        !self.records.is_empty()
    }
}

impl Remap for substitution::Alternate {
    fn remap(&mut self, mapping: &Mapping) -> bool {
        aligned(&mut self.coverage, &mut self.records, mapping, |record| {
            record.remap(mapping)
        });
        self.record_count = count(self.records.len());
        !self.records.is_empty()
    }
}

impl Remap for substitution::Ligature {
    fn remap(&mut self, mapping: &Mapping) -> bool {
        aligned(&mut self.coverage, &mut self.records, mapping, |record| {
            record.remap(mapping)
        });
        self.record_count = count(self.records.len());
        !self.records.is_empty()
    }
}

impl Remap for substitution::Extension {
    #[inline]
    fn remap(&mut self, mapping: &Mapping) -> bool {
        self.table.remap(mapping)
    }
}

impl Remap for substitution::ReverseChainedContextual {
    fn remap(&mut self, mapping: &Mapping) -> bool {
        // A glyph is kept along with its substitute, both of which are to be kept, and the
        // substitution is dropped if any context becomes empty.
        let pairs = self
            .coverage
            .iter()
            .filter_map(|(glyph_id, index)| {
                let other = *self.glyph_ids.get(index as usize)?;
                Some((mapping.get(glyph_id)?, mapping.get(other)?))
            })
            .collect::<Vec<_>>();
        let glyph_ids = pairs
            .iter()
            .map(|(glyph_id, _)| *glyph_id)
            .collect::<Vec<_>>();
        self.coverage = Offset16(coverage::Record::from_glyph_ids(&glyph_ids));
        self.glyph_count = count(pairs.len());
        self.glyph_ids = pairs.into_iter().map(|(_, other)| other).collect();
        let backward = self
            .backward_coverages
            .iter_mut()
            .all(|value| value.remap(mapping));
        let forward = self
            .forward_coverages
            .iter_mut()
            .all(|value| value.remap(mapping));
        !self.glyph_ids.is_empty() && backward && forward
    }
}

impl Remap for sequence::Record {
    fn remap(&mut self, mapping: &Mapping) -> bool {
        // The sequence is dropped if any of its substitutes is dropped.
        match self
            .glyph_ids
            .iter()
            .map(|glyph_id| mapping.get(*glyph_id))
            .collect::<Option<Vec<_>>>()
        {
            Some(glyph_ids) => {
                self.glyph_ids = glyph_ids;
                true
            }
            _ => false,
        }
    }
}

impl Remap for alternate::Record {
    fn remap(&mut self, mapping: &Mapping) -> bool {
        self.glyph_ids = self
            .glyph_ids
            .iter()
            .filter_map(|glyph_id| mapping.get(*glyph_id))
            .collect();
        self.glyph_count = count(self.glyph_ids.len());
        !self.glyph_ids.is_empty()
    }
}

impl Remap for ligature::Record {
    fn remap(&mut self, mapping: &Mapping) -> bool {
        // The ligature is dropped if it or any of its components is dropped.
        let glyph_id = match mapping.get(self.glyph_id) {
            Some(value) => value,
            _ => return false,
        };
        match self
            .glyph_ids
            .iter()
            .map(|glyph_id| mapping.get(*glyph_id))
            .collect::<Option<Vec<_>>>()
        {
            Some(glyph_ids) => {
                self.glyph_id = glyph_id;
                self.glyph_ids = glyph_ids;
                true
            }
            _ => false,
        }
    }
}

impl Remap for ligature::Records {
    fn remap(&mut self, mapping: &Mapping) -> bool {
        self.records.retain_mut(|record| record.remap(mapping));
        self.record_count = count(self.records.len());
        !self.records.is_empty()
    }
}

impl Remap for Type {
    fn remap(&mut self, mapping: &truetype::glyph::Mapping) -> bool {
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
