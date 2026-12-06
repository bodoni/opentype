//! Substitutions.

use truetype::GlyphID;

use bytewise::offset::{Offset16, Offset32};

use crate::Result;
use crate::layout::coverage;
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

graph! { @read Single }

variants! { Single { Format1, Format2 } }
