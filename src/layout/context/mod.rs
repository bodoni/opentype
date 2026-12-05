//! The lookup context.

pub mod action;
pub mod rule;

use std::collections::BTreeSet;

use crate::Result;
use crate::layout::{class, coverage};

/// A contextual lookup.
#[derive(Clone, Debug)]
pub enum Record {
    /// Format 1.
    Format1(Format1),
    /// Format 2.
    Format2(Format2),
    /// Format 3.
    Format3(Format3),
}

table! {
    @read
    /// A contextual lookup in format 1.
    pub Format1 { // SequenceContextFormat1
        format          (u16     ),              // format
        coverage_offset (u16     ),              // coverageOffset
        rule_count      (u16     ),              // seqRuleSetCount
        rule_offsets    (Vec<u16>) [rule_count], // seqRuleSetOffsets

        coverage (coverage::Record) |this, tape, position| {
            tape.jump_take(position, this.coverage_offset)
        },

        rules (Vec<rule::Records>) |this, tape, position| {
            this.rule_offsets.iter().map(|offset| tape.jump_take(position, *offset)).collect()
        },
    }
}

table! {
    @read
    /// A contextual lookup in format 2.
    pub Format2 { // SequenceContextFormat2
        format          (u16     ),              // format
        coverage_offset (u16     ),              // coverageOffset
        class_offset    (u16     ),              // classDefOffset
        rule_count      (u16     ),              // classSeqRuleSetCount
        rule_offsets    (Vec<u16>) [rule_count], // classSeqRuleSetOffsets

        coverage (coverage::Record) |this, tape, position| {
            tape.jump_take(position, this.coverage_offset)
        },

        class (class::Record) |this, tape, position| {
            tape.jump_take(position, this.class_offset)
        },

        rules (Vec<Option<rule::ClassRecords>>) |this, tape, position| {
            this.rule_offsets.iter().map(|offset| tape.jump_take_maybe(position, *offset)).collect()
        },
    }
}

table! {
    @read
    /// A contextual lookup in format 3.
    pub Format3 { // SequenceContextFormat3
        format           (u16                ),                // format
        glyph_count      (u16                ),                // glyphCount
        action_count     (u16                ),                // seqLookupCount
        coverage_offsets (Vec<u16>           ) [glyph_count],  // coverageOffsets
        actions          (Vec<action::Record>) [action_count], // seqLookupRecords

        coverages (Vec<coverage::Record>) |this, tape, position| {
            this.coverage_offsets.iter().map(|offset| tape.jump_take(position, *offset)).collect()
        },
    }
}

/// A chained contextual lookup.
#[derive(Clone, Debug)]
pub enum ChainedRecord {
    /// Format 1.
    Format1(ChainedFormat1),
    /// Format 2.
    Format2(ChainedFormat2),
    /// Format 3.
    Format3(ChainedFormat3),
}

table! {
    @read
    /// A chained contextual lookup in format 1.
    pub ChainedFormat1 { // ChainedSequenceContextFormat1
        format          (u16     ),              // format
        coverage_offset (u16     ),              // coverageOffset
        rule_count      (u16     ),              // chainedSeqRuleSetCount
        rule_offsets    (Vec<u16>) [rule_count], // chainedSeqRuleSetOffsets

        coverage (coverage::Record) |this, tape, position| {
            tape.jump_take(position, this.coverage_offset)
        },

        rules (Vec<rule::ChainedRecords>) |this, tape, position| {
            this.rule_offsets.iter().map(|offset| tape.jump_take(position, *offset)).collect()
        },
    }
}

table! {
    @read
    /// A chained contextual lookup in format 2.
    pub ChainedFormat2 { // ChainedSequenceContextFormat2
        format                (u16     ),              // format
        coverage_offset       (u16     ),              // coverageOffset
        backward_class_offset (u16     ),              // backtrackClassDefOffset
        class_offset          (u16     ),              // inputClassDefOffset
        forward_class_offset  (u16     ),              // lookaheadClassDefOffset
        rule_count            (u16     ),              // chainedClassSeqRuleSetCount
        rule_offsets          (Vec<u16>) [rule_count], // chainedClassSeqRuleSetOffsets

        coverage (coverage::Record) |this, tape, position| {
            tape.jump_take(position, this.coverage_offset)
        },

        backward_class (class::Record) |this, tape, position| {
            tape.jump_take(position, this.backward_class_offset)
        },

        class (class::Record) |this, tape, position| {
            tape.jump_take(position, this.class_offset)
        },

        forward_class (class::Record) |this, tape, position| {
            tape.jump_take(position, this.forward_class_offset)
        },

        rules (Vec<Option<rule::ChainedClassRecords>>) |this, tape, position| {
            this.rule_offsets.iter().map(|offset| tape.jump_take_maybe(position, *offset)).collect()
        },
    }
}

table! {
    @read
    /// A chained contextual lookup in format 3.
    pub ChainedFormat3 { // ChainedSequenceContextFormat3
        format                    (u16                ), // format
        backward_glyph_count      (u16                ), // backtrackGlyphCount
        backward_coverage_offsets (Vec<u16>           )  // backtrackCoverageOffsets
                                  [backward_glyph_count],
        glyph_count               (u16                ), // inputGlyphCount
        coverage_offsets          (Vec<u16>           )  // inputCoverageOffsets
                                  [glyph_count],
        forward_glyph_count       (u16                ), // lookaheadGlyphCount
        forward_coverage_offsets  (Vec<u16>           )  // lookaheadCoverageOffsets
                                  [forward_glyph_count],
        action_count              (u16                ), // seqLookupCount
        actions                   (Vec<action::Record>)  // seqLookupRecords
                                  [action_count],

        backward_coverages (Vec<coverage::Record>) |this, tape, position| {
            this.backward_coverage_offsets
                .iter()
                .map(|offset| tape.jump_take(position, *offset))
                .collect()
        },

        coverages (Vec<coverage::Record>) |this, tape, position| {
            this.coverage_offsets.iter().map(|offset| tape.jump_take(position, *offset)).collect()
        },

        forward_coverages (Vec<coverage::Record>) |this, tape, position| {
            this.forward_coverage_offsets
                .iter()
                .map(|offset| tape.jump_take(position, *offset))
                .collect()
        },
    }
}

impl Record {
    /// Return the indices of the lookups referred to.
    pub fn lookup_indices(&self) -> BTreeSet<u16> {
        let actions = match self {
            Self::Format1(table) => table
                .rules
                .iter()
                .flat_map(|rules| rules.records.iter())
                .flat_map(|rule| rule.actions.iter())
                .collect::<Vec<_>>(),
            Self::Format2(table) => table
                .rules
                .iter()
                .flatten()
                .flat_map(|rules| rules.records.iter())
                .flat_map(|rule| rule.actions.iter())
                .collect(),
            Self::Format3(table) => table.actions.iter().collect(),
        };
        actions
            .into_iter()
            .map(|action| action.lookup_index)
            .collect()
    }
}

impl ChainedRecord {
    /// Return the indices of the lookups referred to.
    pub fn lookup_indices(&self) -> BTreeSet<u16> {
        let actions = match self {
            Self::Format1(table) => table
                .rules
                .iter()
                .flat_map(|rules| rules.records.iter())
                .flat_map(|rule| rule.actions.iter())
                .collect::<Vec<_>>(),
            Self::Format2(table) => table
                .rules
                .iter()
                .flatten()
                .flat_map(|rules| rules.records.iter())
                .flat_map(|rule| rule.actions.iter())
                .collect(),
            Self::Format3(table) => table.actions.iter().collect(),
        };
        actions
            .into_iter()
            .map(|action| action.lookup_index)
            .collect()
    }
}

impl crate::value::Read for Record {
    fn read<T: crate::tape::Read>(tape: &mut T) -> Result<Self> {
        Ok(match tape.peek::<u16>()? {
            1 => Self::Format1(tape.take()?),
            2 => Self::Format2(tape.take()?),
            3 => Self::Format3(tape.take()?),
            value => raise!("found an unknown format of the context table ({value})"),
        })
    }
}

impl crate::value::Read for ChainedRecord {
    fn read<T: crate::tape::Read>(tape: &mut T) -> Result<Self> {
        Ok(match tape.peek::<u16>()? {
            1 => Self::Format1(tape.take()?),
            2 => Self::Format2(tape.take()?),
            3 => Self::Format3(tape.take()?),
            value => {
                raise!("found an unknown format of the chained context table ({value})")
            }
        })
    }
}

impl crate::value::Write for Record {
    fn write<T: crate::tape::Write>(&self, tape: &mut T) -> Result<()> {
        match self {
            Self::Format1(value) => tape.give(value),
            Self::Format2(value) => tape.give(value),
            Self::Format3(value) => tape.give(value),
        }
    }
}

impl crate::value::Write for ChainedRecord {
    fn write<T: crate::tape::Write>(&self, tape: &mut T) -> Result<()> {
        match self {
            Self::Format1(value) => tape.give(value),
            Self::Format2(value) => tape.give(value),
            Self::Format3(value) => tape.give(value),
        }
    }
}

impl crate::value::Write for Format1 {
    fn write<T: crate::tape::Write>(&self, tape: &mut T) -> Result<()> {
        // The count and the offsets are computed, and the coverage and the rules follow the
        // offsets in this order.
        let mut chunks = vec![crate::value::Write::to_bytes(&self.coverage)?];
        chunks.extend(crate::offset::serialize(&self.rules)?);
        let (offsets, chunks) = crate::offset::arrange(6 + 2 * self.rules.len(), chunks);
        tape.give(&self.format)?;
        give_offsets(tape, &offsets[..1])?;
        tape.give(&crate::offset::narrow(self.rules.len())?)?;
        give_offsets(tape, &offsets[1..])?;
        give_chunks(tape, chunks)
    }
}

impl crate::value::Write for Format2 {
    fn write<T: crate::tape::Write>(&self, tape: &mut T) -> Result<()> {
        // The count and the offsets are computed, and the coverage, the classes, and the rules
        // follow the offsets in this order.
        let mut chunks = vec![
            crate::value::Write::to_bytes(&self.coverage)?,
            crate::value::Write::to_bytes(&self.class)?,
        ];
        chunks.extend(crate::offset::serialize(self.rules.iter().flatten())?);
        let (offsets, chunks) = crate::offset::arrange(8 + 2 * self.rules.len(), chunks);
        tape.give(&self.format)?;
        give_offsets(tape, &offsets[..2])?;
        tape.give(&crate::offset::narrow(self.rules.len())?)?;
        give_optional_offsets(tape, &self.rules, &offsets[2..])?;
        give_chunks(tape, chunks)
    }
}

impl crate::value::Write for Format3 {
    fn write<T: crate::tape::Write>(&self, tape: &mut T) -> Result<()> {
        // The counts and the offsets are computed, and the coverages follow the actions.
        let chunks = crate::offset::serialize(&self.coverages)?;
        let start = 6 + 2 * self.coverages.len() + 4 * self.actions.len();
        let (offsets, chunks) = crate::offset::arrange(start, chunks);
        tape.give(&self.format)?;
        tape.give(&crate::offset::narrow(self.coverages.len())?)?;
        tape.give(&crate::offset::narrow(self.actions.len())?)?;
        give_offsets(tape, &offsets)?;
        tape.give(&*self.actions)?;
        give_chunks(tape, chunks)
    }
}

impl crate::value::Write for ChainedFormat1 {
    fn write<T: crate::tape::Write>(&self, tape: &mut T) -> Result<()> {
        // The count and the offsets are computed, and the coverage and the rules follow the
        // offsets in this order.
        let mut chunks = vec![crate::value::Write::to_bytes(&self.coverage)?];
        chunks.extend(crate::offset::serialize(&self.rules)?);
        let (offsets, chunks) = crate::offset::arrange(6 + 2 * self.rules.len(), chunks);
        tape.give(&self.format)?;
        give_offsets(tape, &offsets[..1])?;
        tape.give(&crate::offset::narrow(self.rules.len())?)?;
        give_offsets(tape, &offsets[1..])?;
        give_chunks(tape, chunks)
    }
}

impl crate::value::Write for ChainedFormat2 {
    fn write<T: crate::tape::Write>(&self, tape: &mut T) -> Result<()> {
        // The count and the offsets are computed, and the coverage, the classes, and the rules
        // follow the offsets in this order.
        let mut chunks = vec![
            crate::value::Write::to_bytes(&self.coverage)?,
            crate::value::Write::to_bytes(&self.backward_class)?,
            crate::value::Write::to_bytes(&self.class)?,
            crate::value::Write::to_bytes(&self.forward_class)?,
        ];
        chunks.extend(crate::offset::serialize(self.rules.iter().flatten())?);
        let (offsets, chunks) = crate::offset::arrange(12 + 2 * self.rules.len(), chunks);
        tape.give(&self.format)?;
        give_offsets(tape, &offsets[..4])?;
        tape.give(&crate::offset::narrow(self.rules.len())?)?;
        give_optional_offsets(tape, &self.rules, &offsets[4..])?;
        give_chunks(tape, chunks)
    }
}

impl crate::value::Write for ChainedFormat3 {
    fn write<T: crate::tape::Write>(&self, tape: &mut T) -> Result<()> {
        // The counts and the offsets are computed, and the coverages follow the actions.
        let (backward, input, forward) = (
            self.backward_coverages.len(),
            self.coverages.len(),
            self.forward_coverages.len(),
        );
        let mut chunks = crate::offset::serialize(&self.backward_coverages)?;
        chunks.extend(crate::offset::serialize(&self.coverages)?);
        chunks.extend(crate::offset::serialize(&self.forward_coverages)?);
        let start = 10 + 2 * (backward + input + forward) + 4 * self.actions.len();
        let (offsets, chunks) = crate::offset::arrange(start, chunks);
        tape.give(&self.format)?;
        tape.give(&crate::offset::narrow(backward)?)?;
        give_offsets(tape, &offsets[..backward])?;
        tape.give(&crate::offset::narrow(input)?)?;
        give_offsets(tape, &offsets[backward..(backward + input)])?;
        tape.give(&crate::offset::narrow(forward)?)?;
        give_offsets(tape, &offsets[(backward + input)..])?;
        tape.give(&crate::offset::narrow(self.actions.len())?)?;
        tape.give(&*self.actions)?;
        give_chunks(tape, chunks)
    }
}

fn give_chunks<T: crate::tape::Write>(tape: &mut T, chunks: Vec<Vec<u8>>) -> Result<()> {
    for chunk in chunks {
        tape.give_bytes(&chunk)?;
    }
    Ok(())
}

fn give_offsets<T: crate::tape::Write>(tape: &mut T, offsets: &[usize]) -> Result<()> {
    for offset in offsets {
        tape.give(&crate::offset::narrow(*offset)?)?;
    }
    Ok(())
}

// Write the offsets of optional values, with absent ones being zero.
fn give_optional_offsets<T: crate::tape::Write, U>(
    tape: &mut T,
    values: &[Option<U>],
    offsets: &[usize],
) -> Result<()> {
    let mut offsets = offsets.iter();
    for value in values {
        match value {
            Some(_) => tape.give(&crate::offset::narrow(*offsets.next().unwrap_or(&0))?)?,
            _ => tape.give(&0u16)?,
        }
    }
    Ok(())
}

graph! { @write Record, ChainedRecord }
