//! The lookup context.

pub mod action;
pub mod rule;

use std::collections::BTreeSet;

use bytewise::offset::Offset16;

use crate::Result;
use crate::layout::mapping::{Mapping, Remap, aligned, count};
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
    /// A contextual lookup in format 1.
    pub struct Format1 { // SequenceContextFormat1
        format: u16 = 1,                      // format
        coverage: Offset16<coverage::Record>, // coverageOffset
        rule_count: u16,                      // seqRuleSetCount
        #[count(rule_count)]
        rules: Vec<Offset16<rule::Records>>,  // seqRuleSetOffsets
    }
}

table! {
    /// A contextual lookup in format 2.
    pub struct Format2 { // SequenceContextFormat2
        format: u16 = 2,                                   // format
        coverage: Offset16<coverage::Record>,              // coverageOffset
        class: Offset16<class::Record>,                    // classDefOffset
        rule_count: u16,                                   // classSeqRuleSetCount
        #[count(rule_count)]
        rules: Vec<Option<Offset16<rule::ClassRecords>>>, // classSeqRuleSetOffsets
    }
}

table! {
    /// A contextual lookup in format 3.
    pub struct Format3 { // SequenceContextFormat3
        format: u16 = 3,                            // format
        glyph_count: u16,                           // glyphCount
        action_count: u16,                          // seqLookupCount
        #[count(glyph_count)]
        coverages: Vec<Offset16<coverage::Record>>, // coverageOffsets
        #[count(action_count)]
        actions: Vec<action::Record>,               // seqLookupRecords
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
    /// A chained contextual lookup in format 1.
    pub struct ChainedFormat1 { // ChainedSequenceContextFormat1
        format: u16 = 1,                            // format
        coverage: Offset16<coverage::Record>,       // coverageOffset
        rule_count: u16,                            // chainedSeqRuleSetCount
        #[count(rule_count)]
        rules: Vec<Offset16<rule::ChainedRecords>>, // chainedSeqRuleSetOffsets
    }
}

table! {
    /// A chained contextual lookup in format 2.
    pub struct ChainedFormat2 { // ChainedSequenceContextFormat2
        format: u16 = 2,                                         // format
        coverage: Offset16<coverage::Record>,                    // coverageOffset
        backward_class: Option<Offset16<class::Record>>,         // backtrackClassDefOffset
        class: Offset16<class::Record>,                          // inputClassDefOffset
        forward_class: Option<Offset16<class::Record>>,          // lookaheadClassDefOffset
        rule_count: u16,                                         // chainedClassSeqRuleSetCount
        #[count(rule_count)]
        rules: Vec<Option<Offset16<rule::ChainedClassRecords>>>, // chainedClassSeqRuleSetOffsets
    }
}

table! {
    /// A chained contextual lookup in format 3.
    pub struct ChainedFormat3 { // ChainedSequenceContextFormat3
        format: u16 = 3,                                     // format
        backward_glyph_count: u16,                           // backtrackGlyphCount
        #[count(backward_glyph_count)]
        backward_coverages: Vec<Offset16<coverage::Record>>, // backtrackCoverageOffsets
        glyph_count: u16,                                    // inputGlyphCount
        #[count(glyph_count)]
        coverages: Vec<Offset16<coverage::Record>>,          // inputCoverageOffsets
        forward_glyph_count: u16,                            // lookaheadGlyphCount
        #[count(forward_glyph_count)]
        forward_coverages: Vec<Offset16<coverage::Record>>,  // lookaheadCoverageOffsets
        action_count: u16,                                   // seqLookupCount
        #[count(action_count)]
        actions: Vec<action::Record>,                        // seqLookupRecords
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

impl Remap for Record {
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
                // The rules are indexed by class and stay.
                table.class.remap(mapping);
                table.coverage.remap(mapping)
            }
            Self::Format3(table) => coverages(&mut table.coverages, mapping),
        }
    }
}

impl Remap for ChainedRecord {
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
                // The rules are indexed by class and stay.
                for class in [&mut table.backward_class, &mut table.forward_class]
                    .into_iter()
                    .flatten()
                {
                    class.remap(mapping);
                }
                table.class.remap(mapping);
                table.coverage.remap(mapping)
            }
            Self::Format3(table) => {
                coverages(&mut table.backward_coverages, mapping)
                    & coverages(&mut table.coverages, mapping)
                    & coverages(&mut table.forward_coverages, mapping)
            }
        }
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

graph! { @read Record, ChainedRecord }

variants! { Record { Format1, Format2, Format3 } }

variants! { ChainedRecord { Format1, Format2, Format3 } }

// Remap coverages, and return whether none of them becomes empty.
fn coverages(values: &mut [Offset16<coverage::Record>], mapping: &Mapping) -> bool {
    values
        .iter_mut()
        .fold(true, |result, value| value.remap(mapping) & result)
}
