//! The [glyph substitution][1].
//!
//! [1]: https://learn.microsoft.com/en-gb/typography/opentype/spec/gsub

mod element;

use std::collections::BTreeSet;

use truetype::GlyphID;

use crate::Result;
use crate::layout::{ChainedContext, Context, Coverage, Directory};

pub use element::*;

/// A glyph substitution.
pub type GlyphSubstitution = Directory<Type>;

/// A glyph-substitution type.
#[derive(Clone, Debug)]
pub enum Type {
    SingleSubstitution(SingleSubstitution),
    MultipleSubstitution(MultipleSubstitution),
    AlternateSubstitution(AlternateSubstitution),
    LigatureSubstitution(LigatureSubstitution),
    ContextualSubstitution(Context),
    ChainedContextualSubstitution(ChainedContext),
    ExtensionSubstitution(ExtensionSubstitution),
    ReverseChainedContextualSubstibution(ReverseChainedContextualSubstibution),
}

/// A single substitution.
#[derive(Clone, Debug)]
pub enum SingleSubstitution {
    /// Format 1.
    Format1(SingleSubstitution1),
    /// Format 2.
    Format2(SingleSubstitution2),
}

table! {
    @position
    /// A single substitution in format 1.
    pub SingleSubstitution1 { // SingleSubstFormat1
        format          (u16), // SubstFormat
        coverage_offset (u16), // Coverage
        delta_glyph_id  (i16), // DeltaGlyphID

        coverage (Coverage) |this, tape, position| {
            jump_take!(tape, position, this.coverage_offset)
        },
    }
}

table! {
    @position
    /// A single substitution in format 2.
    pub SingleSubstitution2 { // SingleSubstFormat2
        format          (u16), // SubstFormat
        coverage_offset (u16), // Coverage
        glyph_count     (u16), // GlyphCount

        glyph_ids (Vec<GlyphID>) |this, tape, _| { // Substitute
            tape.take_given(this.glyph_count as usize)
        },

        coverage (Coverage) |this, tape, position| {
            jump_take!(tape, position, this.coverage_offset)
        },
    }
}

table! {
    @position
    /// A multiple substitution.
    pub MultipleSubstitution { // MultipleSubstFormat1
        format          (u16) = { 1 }, // SubstFormat
        coverage_offset (u16), // Coverage
        record_count    (u16), // SequenceCount

        record_offsets (Vec<u16>) |this, tape, _| { // Sequence
            tape.take_given(this.record_count as usize)
        },

        coverage (Coverage) |this, tape, position| {
            jump_take!(tape, position, this.coverage_offset)
        },

        records (Vec<Sequence>) |this, tape, position| {
            jump_take!(tape, position, this.record_count, this.record_offsets)
        },
    }
}

table! {
    @position
    /// An alternate substitution.
    pub AlternateSubstitution { // AlternateSubstFormat1
        format          (u16) = { 1 }, // SubstFormat
        coverage_offset (u16), // Coverage
        record_count    (u16), // AlternateSetCount

        record_offsets (Vec<u16>) |this, tape, _| { // AlternateSet
            tape.take_given(this.record_count as usize)
        },

        coverage (Coverage) |this, tape, position| {
            jump_take!(tape, position, this.coverage_offset)
        },

        records (Vec<Alternates>) |this, tape, position| {
            jump_take!(tape, position, this.record_count, this.record_offsets)
        },
    }
}

table! {
    @position
    /// A ligature substitution.
    pub LigatureSubstitution { // LigatureSubstFormat1
        format          (u16) = { 1 }, // substFormat
        coverage_offset (u16), // coverageOffset
        record_count    (u16), // ligatureSetCount

        record_offsets (Vec<u16>) |this, tape, _| { // ligatureSetOffsets
            tape.take_given(this.record_count as usize)
        },

        coverage (Coverage) |this, tape, position| {
            jump_take!(tape, position, this.coverage_offset)
        },

        records (Vec<Ligatures>) |this, tape, position| {
            jump_take!(tape, position, this.record_count, this.record_offsets)
        },
    }
}

/// An extension substitution.
#[derive(Clone, Debug)]
#[rustfmt::skip]
pub struct ExtensionSubstitution { // ExtensionSubstFormat1
    pub format: u16, // SubstFormat
    pub r#type: u16, // ExtensionLookupType
    pub offset: u32, // ExtensionOffset

    pub table: Box<Type>,
}

table! {
    @position
    /// A reversed chained contextual substitution.
    pub ReverseChainedContextualSubstibution { // ReverseChainSingleSubstFormat1
        format               (u16), // substFormat
        coverage_offset      (u16), // coverageOffset
        backward_glyph_count (u16), // backtrackGlyphCount

        backward_coverage_offsets (Vec<u16>) |this, tape, _| { // backtrackCoverageOffsets
            tape.take_given(this.backward_glyph_count as usize)
        },

        forward_glyph_count (u16), // lookaheadGlyphCount

        forward_coverage_offsets (Vec<u16>) |this, tape, _| { // lookaheadCoverageOffsets
            tape.take_given(this.forward_glyph_count as usize)
        },

        glyph_count (u16), // glyphCount

        glyph_ids (Vec<GlyphID>) |this, tape, _| { // substituteGlyphIDs
            tape.take_given(this.glyph_count as usize)
        },

        coverage (Coverage) |this, tape, position| {
            jump_take!(tape, position, this.coverage_offset)
        },

        backward_coverages (Vec<Coverage>) |this, tape, position| {
            jump_take!(tape, position, this.backward_glyph_count, this.backward_coverage_offsets)
        },

        forward_coverages (Vec<Coverage>) |this, tape, position| {
            jump_take!(tape, position, this.forward_glyph_count, this.forward_coverage_offsets)
        },
    }
}

impl Directory<Type> {
    /// Compute the closure of a set of glyphs.
    ///
    /// The result contains the given glyphs and all the glyphs that can be reached from them via
    /// substitutions. All lookups are applied to all glyphs regardless of the scripts, languages,
    /// features, and contexts they are used in, and hence the result is a superset of what can
    /// actually be reached.
    pub fn closure(&self, glyph_ids: &BTreeSet<GlyphID>) -> BTreeSet<GlyphID> {
        let mut glyph_ids = glyph_ids.clone();
        let mut values = vec![];
        loop {
            let count = glyph_ids.len();
            for record in self.lookups.records.iter() {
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
            coverage: &'l Coverage,
            glyph_ids: &'l BTreeSet<GlyphID>,
        ) -> impl Iterator<Item = usize> + 'l {
            coverage
                .iter()
                .filter(|(glyph_id, _)| glyph_ids.contains(glyph_id))
                .map(|(_, index)| index as usize)
        }

        match self {
            Self::SingleSubstitution(SingleSubstitution::Format1(table)) => {
                values.extend(
                    table
                        .coverage
                        .iter()
                        .filter(|(glyph_id, _)| glyph_ids.contains(glyph_id))
                        .map(|(glyph_id, _)| glyph_id.wrapping_add_signed(table.delta_glyph_id)),
                );
            }
            Self::SingleSubstitution(SingleSubstitution::Format2(table)) => {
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
            Self::ReverseChainedContextualSubstibution(table) => {
                values.extend(
                    cover(&table.coverage, glyph_ids)
                        .filter_map(|index| table.glyph_ids.get(index)),
                );
            }
        }
    }
}

impl crate::walue::Read<'static> for Type {
    type Parameter = u16;

    fn read<T: crate::tape::Read>(tape: &mut T, r#type: u16) -> Result<Self> {
        Ok(match r#type {
            1 => Self::SingleSubstitution(tape.take()?),
            2 => Self::MultipleSubstitution(tape.take()?),
            3 => Self::AlternateSubstitution(tape.take()?),
            4 => Self::LigatureSubstitution(tape.take()?),
            5 => Self::ContextualSubstitution(tape.take()?),
            6 => Self::ChainedContextualSubstitution(tape.take()?),
            7 => Self::ExtensionSubstitution(tape.take()?),
            8 => Self::ReverseChainedContextualSubstibution(tape.take()?),
            value => raise!("found an unknown type of glyph substitution ({value})"),
        })
    }
}

impl crate::value::Read for ExtensionSubstitution {
    fn read<T: crate::tape::Read>(tape: &mut T) -> Result<Self> {
        let position = tape.position()?;
        let format = tape.take()?;
        if format != 1 {
            raise!("found an unknown format of the extension substitution ({format})");
        }
        let r#type = tape.take()?;
        if r#type == 7 {
            raise!("found a malformed extension substitution");
        }
        let offset = tape.take()?;
        let table = jump_take_given!(@unwrap tape, position, offset, r#type);
        Ok(Self {
            format,
            r#type,
            offset,
            table: Box::new(table),
        })
    }
}

impl crate::value::Read for SingleSubstitution {
    fn read<T: crate::tape::Read>(tape: &mut T) -> Result<Self> {
        Ok(match tape.peek::<u16>()? {
            1 => Self::Format1(tape.take()?),
            2 => Self::Format2(tape.take()?),
            value => raise!("found an unknown format of the single substitution ({value})"),
        })
    }
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use super::{
        AlternateSubstitution, Alternates, ExtensionSubstitution, GlyphSubstitution, Ligature,
        LigatureSubstitution, Ligatures, MultipleSubstitution,
        ReverseChainedContextualSubstibution, Sequence, SingleSubstitution, SingleSubstitution1,
        SingleSubstitution2, Type,
    };
    use crate::layout::Coverage;
    use crate::layout::coverage::Coverage1;
    use crate::layout::lookup::{Lookups, Record};
    use crate::walue::Read;

    macro_rules! ok(($result:expr) => ($result.unwrap()));

    #[test]
    fn closure() {
        // The lookups are given in the order opposite to the one they are triggered in.
        let tables = vec![
            Type::ReverseChainedContextualSubstibution(ReverseChainedContextualSubstibution {
                coverage: cover(&[5]),
                glyph_ids: vec![50],
                ..Default::default()
            }),
            Type::ExtensionSubstitution(ExtensionSubstitution {
                format: 1,
                r#type: 1,
                offset: 0,
                table: Box::new(Type::SingleSubstitution(SingleSubstitution::Format1(
                    SingleSubstitution1 {
                        coverage: cover(&[40]),
                        delta_glyph_id: -35,
                        ..Default::default()
                    },
                ))),
            }),
            Type::LigatureSubstitution(LigatureSubstitution {
                coverage: cover(&[21]),
                records: vec![Ligatures {
                    records: vec![
                        Ligature {
                            glyph_id: 40,
                            glyph_ids: vec![22],
                            ..Default::default()
                        },
                        Ligature {
                            glyph_id: 41,
                            glyph_ids: vec![22, 99],
                            ..Default::default()
                        },
                    ],
                    ..Default::default()
                }],
                ..Default::default()
            }),
            Type::AlternateSubstitution(AlternateSubstitution {
                coverage: cover(&[3]),
                records: vec![Alternates {
                    glyph_ids: vec![30, 31],
                    ..Default::default()
                }],
                ..Default::default()
            }),
            Type::MultipleSubstitution(MultipleSubstitution {
                coverage: cover(&[20]),
                records: vec![Sequence {
                    glyph_ids: vec![21, 22],
                    ..Default::default()
                }],
                ..Default::default()
            }),
            Type::SingleSubstitution(SingleSubstitution::Format2(SingleSubstitution2 {
                coverage: cover(&[11, 13]),
                glyph_ids: vec![20, 23],
                ..Default::default()
            })),
            Type::SingleSubstitution(SingleSubstitution::Format1(SingleSubstitution1 {
                coverage: cover(&[1, 2]),
                delta_glyph_id: 10,
                ..Default::default()
            })),
        ];
        let table = GlyphSubstitution {
            major_version: 1,
            minor_version: 0,
            script_offset: 0,
            feature_offset: 0,
            lookup_offset: 0,
            variation_offset: 0,
            scripts: Default::default(),
            features: Default::default(),
            lookups: Lookups {
                count: tables.len() as u16,
                offsets: vec![],
                records: tables
                    .into_iter()
                    .map(|table| Record {
                        r#type: 0,
                        flags: Default::default(),
                        table_count: 1,
                        table_offsets: vec![],
                        mark_filtering_set: None,
                        tables: vec![table],
                    })
                    .collect(),
            },
            variations: None,
        };

        assert!(table.closure(&[].into()).is_empty());
        assert_eq!(
            table.closure(&[1].into()),
            [1, 5, 11, 20, 21, 22, 40, 50].into(),
        );
        assert_eq!(table.closure(&[3, 4].into()), [3, 4, 30, 31].into());
        assert_eq!(table.closure(&[13, 99].into()), [13, 23, 99].into());

        fn cover(glyph_ids: &[u16]) -> Coverage {
            Coverage::Format1(Coverage1 {
                format: 1,
                glyph_count: glyph_ids.len() as u16,
                glyph_ids: glyph_ids.to_vec(),
            })
        }
    }

    #[test]
    fn extension_substitution() {
        #[rustfmt::skip]
        let data: &[u8] = &[
            0xff, 0xff, // padding
            0, 1, 0, 1, 0, 0, 0, 10, // ExtensionSubstFormat1
            0xff, 0xff, // padding
            0, 1, 0, 6, 0, 5, // SingleSubstFormat1
            0, 1, 0, 2, 0, 10, 0, 11, // CoverageFormat1
        ];
        let mut tape = Cursor::new(data);
        tape.set_position(2);
        let table = match ok!(Type::read(&mut tape, 7)) {
            Type::ExtensionSubstitution(table) => table,
            _ => unreachable!(),
        };
        assert_eq!(table.format, 1);
        assert_eq!(table.r#type, 1);
        assert_eq!(table.offset, 10);
        match &*table.table {
            Type::SingleSubstitution(SingleSubstitution::Format1(table)) => {
                assert_eq!(table.delta_glyph_id, 5);
                match &table.coverage {
                    Coverage::Format1(coverage) => assert_eq!(coverage.glyph_ids, [10, 11]),
                    _ => unreachable!(),
                }
            }
            _ => unreachable!(),
        }

        #[rustfmt::skip]
        let data: &[u8] = &[
            0, 1, 0, 7, 0, 0, 0, 8, // ExtensionSubstFormat1
            0, 1, 0, 1, 0, 0, 0, 8, // ExtensionSubstFormat1
            0, 1, 0, 6, 0, 5, // SingleSubstFormat1
            0, 1, 0, 2, 0, 10, 0, 11, // CoverageFormat1
        ];
        assert!(Type::read(&mut Cursor::new(data), 7).is_err());
    }
}
