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
    pub Single1 { // SingleSubstFormat1
        format         (u16                       ), // substFormat
        coverage       (Offset16<coverage::Record>), // coverageOffset
        delta_glyph_id (i16                       ), // deltaGlyphID
    }
}

table! {
    /// A single substitution in format 2.
    pub Single2 { // SingleSubstFormat2
        format      (u16                       ),               // substFormat
        coverage    (Offset16<coverage::Record>),               // coverageOffset
        glyph_count (u16                       ),               // glyphCount
        glyph_ids   (Vec<GlyphID>              ) [glyph_count], // substituteGlyphIDs
    }
}

table! {
    /// A multiple substitution.
    pub Multiple { // MultipleSubstFormat1
        format       (u16                            ) = { 1 },        // substFormat
        coverage     (Offset16<coverage::Record>     ),                // coverageOffset
        record_count (u16                            ),                // sequenceCount
        records      (Vec<Offset16<sequence::Record>>) [record_count], // sequenceOffsets
    }
}

table! {
    /// An alternate substitution.
    pub Alternate { // AlternateSubstFormat1
        format       (u16                             ) = { 1 },        // substFormat
        coverage     (Offset16<coverage::Record>      ),                // coverageOffset
        record_count (u16                             ),                // alternateSetCount
        records      (Vec<Offset16<alternate::Record>>) [record_count], // alternateSetOffsets
    }
}

table! {
    /// A ligature substitution.
    pub Ligature { // LigatureSubstFormat1
        format       (u16                             ) = { 1 },        // substFormat
        coverage     (Offset16<coverage::Record>      ),                // coverageOffset
        record_count (u16                             ),                // ligatureSetCount
        records      (Vec<Offset16<ligature::Records>>) [record_count], // ligatureSetOffsets
    }
}

table! {
    /// An extension substitution.
    pub Extension { // ExtensionSubstFormat1
        format (u16                ) = { 1 }, // substFormat
        r#type (u16                ),         // extensionLookupType
        table  (Offset32<Box<Type>>)          // extensionOffset
               @given |this| this.r#type,
    }
}

table! {
    /// A reversed chained contextual substitution.
    pub ReverseChainedContextual { // ReverseChainSingleSubstFormat1
        format               (u16                            ), // substFormat
        coverage             (Offset16<coverage::Record>     ), // coverageOffset
        backward_glyph_count (u16                            ), // backtrackGlyphCount
        backward_coverages   (Vec<Offset16<coverage::Record>>)  // backtrackCoverageOffsets
                             [backward_glyph_count],
        forward_glyph_count  (u16                            ), // lookaheadGlyphCount
        forward_coverages    (Vec<Offset16<coverage::Record>>)  // lookaheadCoverageOffsets
                             [forward_glyph_count],
        glyph_count          (u16                            ), // glyphCount
        glyph_ids            (Vec<GlyphID>                   )  // substituteGlyphIDs
                             [glyph_count],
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
