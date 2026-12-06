//! Substitutions.

use bytewise::offset::{Offset16, Offset32};
use truetype::GlyphID;
use truetype::glyph::{Mapping, Remap};

use crate::Result;
use crate::layout::coverage;
use crate::layout::mapping::{aligned, count};
use crate::tables::glyph_substitution::{Type, alternate, ligature, sequence};

/// A single substitution.
#[derive(Clone, Debug)]
pub enum Single {
    /// Format 1.
    Format1(Single1),
    /// Format 2.
    Format2(Single2),
}

table! {
    /// A single substitution in format 1.
    pub struct Single1 { // SingleSubstFormat1
        format: u16,                          // substFormat
        coverage: Offset16<coverage::Record>, // coverageOffset
        delta_glyph_id: i16,                  // deltaGlyphID
    }
}

table! {
    /// A single substitution in format 2.
    pub struct Single2 { // SingleSubstFormat2
        format: u16,                          // substFormat
        coverage: Offset16<coverage::Record>, // coverageOffset
        glyph_count: u16,                     // glyphCount
        #[count(glyph_count)]
        glyph_ids: Vec<GlyphID>,              // substituteGlyphIDs
    }
}

table! {
    /// A multiple substitution.
    pub struct Multiple { // MultipleSubstFormat1
        format: u16 = 1,                          // substFormat
        coverage: Offset16<coverage::Record>,     // coverageOffset
        record_count: u16,                        // sequenceCount
        #[count(record_count)]
        records: Vec<Offset16<sequence::Record>>, // sequenceOffsets
    }
}

table! {
    /// An alternate substitution.
    pub struct Alternate { // AlternateSubstFormat1
        format: u16 = 1,                           // substFormat
        coverage: Offset16<coverage::Record>,      // coverageOffset
        record_count: u16,                         // alternateSetCount
        #[count(record_count)]
        records: Vec<Offset16<alternate::Record>>, // alternateSetOffsets
    }
}

table! {
    /// A ligature substitution.
    pub struct Ligature { // LigatureSubstFormat1
        format: u16 = 1,                           // substFormat
        coverage: Offset16<coverage::Record>,      // coverageOffset
        record_count: u16,                         // ligatureSetCount
        #[count(record_count)]
        records: Vec<Offset16<ligature::Records>>, // ligatureSetOffsets
    }
}

table! {
    /// An extension substitution.
    pub struct Extension { // ExtensionSubstFormat1
        format: u16 = 1,            // substFormat
        r#type: u16,                // extensionLookupType
        #[given(|this| this.r#type)]
        table: Offset32<Box<Type>>, // extensionOffset
    }
}

table! {
    /// A reversed chained contextual substitution.
    pub struct ReverseChainedContextual { // ReverseChainSingleSubstFormat1
        format: u16,                                         // substFormat
        coverage: Offset16<coverage::Record>,                // coverageOffset
        backward_glyph_count: u16,                           // backtrackGlyphCount
        #[count(backward_glyph_count)]
        backward_coverages: Vec<Offset16<coverage::Record>>, // backtrackCoverageOffsets
        forward_glyph_count: u16,                            // lookaheadGlyphCount
        #[count(forward_glyph_count)]
        forward_coverages: Vec<Offset16<coverage::Record>>,  // lookaheadCoverageOffsets
        glyph_count: u16,                                    // glyphCount
        #[count(glyph_count)]
        glyph_ids: Vec<GlyphID>,                             // substituteGlyphIDs
    }
}

impl crate::value::Read for Single {
    fn read<T: crate::tape::Read>(tape: &mut T) -> Result<Self> {
        Ok(match tape.peek::<u16>()? {
            1 => Self::Format1(tape.take()?),
            2 => Self::Format2(tape.take()?),
            value => raise!("found an unknown format of the single substitution ({value})"),
        })
    }
}

impl Remap for Single {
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
                Self::Format1(Single1 {
                    format: 1,
                    coverage,
                    delta_glyph_id: value as i16,
                })
            }
            _ => Self::Format2(Single2 {
                format: 2,
                coverage,
                glyph_count: count(pairs.len()),
                glyph_ids: pairs.into_iter().map(|(_, other)| other).collect(),
            }),
        };
        !glyph_ids.is_empty()
    }
}

impl Remap for Multiple {
    fn remap(&mut self, mapping: &Mapping) -> bool {
        // A sequence is dropped if any of its substitutes is dropped.
        aligned(&mut self.coverage, &mut self.records, mapping, |record| {
            record.remap(mapping)
        });
        self.record_count = count(self.records.len());
        !self.records.is_empty()
    }
}

impl Remap for Alternate {
    fn remap(&mut self, mapping: &Mapping) -> bool {
        aligned(&mut self.coverage, &mut self.records, mapping, |record| {
            record.remap(mapping)
        });
        self.record_count = count(self.records.len());
        !self.records.is_empty()
    }
}

impl Remap for Ligature {
    fn remap(&mut self, mapping: &Mapping) -> bool {
        aligned(&mut self.coverage, &mut self.records, mapping, |record| {
            record.remap(mapping)
        });
        self.record_count = count(self.records.len());
        !self.records.is_empty()
    }
}

impl Remap for Extension {
    #[inline]
    fn remap(&mut self, mapping: &Mapping) -> bool {
        self.table.remap(mapping)
    }
}

impl Remap for ReverseChainedContextual {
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

graph! { @read Single }

variants! { Single { Format1, Format2 } }
