//! The substitutions.

use truetype::GlyphID;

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
    @position
    /// A single substitution in format 1.
    pub Single1 { // SingleSubstFormat1
        format          (u16), // SubstFormat
        coverage_offset (u16), // Coverage
        delta_glyph_id  (i16), // DeltaGlyphID

        coverage (coverage::Record) |this, tape, position| {
            jump_take!(tape, position, this.coverage_offset)
        },
    }
}

table! {
    @position
    /// A single substitution in format 2.
    pub Single2 { // SingleSubstFormat2
        format          (u16), // SubstFormat
        coverage_offset (u16), // Coverage
        glyph_count     (u16), // GlyphCount

        glyph_ids (Vec<GlyphID>) |this, tape, _| { // Substitute
            tape.take_given(this.glyph_count as usize)
        },

        coverage (coverage::Record) |this, tape, position| {
            jump_take!(tape, position, this.coverage_offset)
        },
    }
}

table! {
    @position
    /// A multiple substitution.
    pub Multiple { // MultipleSubstFormat1
        format          (u16) = { 1 }, // SubstFormat
        coverage_offset (u16), // Coverage
        record_count    (u16), // SequenceCount

        record_offsets (Vec<u16>) |this, tape, _| { // Sequence
            tape.take_given(this.record_count as usize)
        },

        coverage (coverage::Record) |this, tape, position| {
            jump_take!(tape, position, this.coverage_offset)
        },

        records (Vec<sequence::Record>) |this, tape, position| {
            jump_take!(tape, position, this.record_count, this.record_offsets)
        },
    }
}

table! {
    @position
    /// An alternate substitution.
    pub Alternate { // AlternateSubstFormat1
        format          (u16) = { 1 }, // SubstFormat
        coverage_offset (u16), // Coverage
        record_count    (u16), // AlternateSetCount

        record_offsets (Vec<u16>) |this, tape, _| { // AlternateSet
            tape.take_given(this.record_count as usize)
        },

        coverage (coverage::Record) |this, tape, position| {
            jump_take!(tape, position, this.coverage_offset)
        },

        records (Vec<alternate::Record>) |this, tape, position| {
            jump_take!(tape, position, this.record_count, this.record_offsets)
        },
    }
}

table! {
    @position
    /// A ligature substitution.
    pub Ligature { // LigatureSubstFormat1
        format          (u16) = { 1 }, // substFormat
        coverage_offset (u16), // coverageOffset
        record_count    (u16), // ligatureSetCount

        record_offsets (Vec<u16>) |this, tape, _| { // ligatureSetOffsets
            tape.take_given(this.record_count as usize)
        },

        coverage (coverage::Record) |this, tape, position| {
            jump_take!(tape, position, this.coverage_offset)
        },

        records (Vec<ligature::Records>) |this, tape, position| {
            jump_take!(tape, position, this.record_count, this.record_offsets)
        },
    }
}

/// An extension substitution.
#[derive(Clone, Debug)]
#[rustfmt::skip]
pub struct Extension { // ExtensionSubstFormat1
    pub format: u16, // SubstFormat
    pub r#type: u16, // ExtensionLookupType
    pub offset: u32, // ExtensionOffset

    pub table: Box<Type>,
}

table! {
    @position
    /// A reversed chained contextual substitution.
    pub ReverseChainedContextual { // ReverseChainSingleSubstFormat1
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

        coverage (coverage::Record) |this, tape, position| {
            jump_take!(tape, position, this.coverage_offset)
        },

        backward_coverages (Vec<coverage::Record>) |this, tape, position| {
            jump_take!(tape, position, this.backward_glyph_count, this.backward_coverage_offsets)
        },

        forward_coverages (Vec<coverage::Record>) |this, tape, position| {
            jump_take!(tape, position, this.forward_glyph_count, this.forward_coverage_offsets)
        },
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

impl crate::value::Read for Extension {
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
