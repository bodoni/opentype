//! Attachments.

use crate::Result;
use crate::layout::coverage;
use crate::tables::glyph_positioning::anchor;
use crate::tables::glyph_positioning::{base, ligature, mark};

table! {
    @position
    /// A cursive attachment.
    pub Cursive { // CursivePosFormat1
        format           (u16) = { 1 }, // posFormat
        coverage_offset  (u16), // coverageOffset
        connection_count (u16), // entryExitCount

        connections (Vec<Connection>) |this, tape, position| { // entryExitRecords
            (0..this.connection_count)
                .map(|_| tape.take_given(position))
                .collect()
        },

        coverage (coverage::Record) |this, tape, position| {
            jump_take!(tape, position, this.coverage_offset)
        },
    }
}

table! {
    @define
    /// A connection of a cursive attachment.
    pub Connection { // EntryExitRecord
        start_anchor_offset (u16), // entryAnchorOffset
        end_anchor_offset   (u16), // exitAnchorOffset

        start_anchor (Option<anchor::Record>),
        end_anchor   (Option<anchor::Record>),
    }
}

table! {
    @position
    /// A mark-to-base attachment.
    pub MarkToBase { // MarkBasePosFormat1
        format               (u16) = { 1 }, // posFormat
        mark_coverage_offset (u16), // markCoverageOffset
        base_coverage_offset (u16), // baseCoverageOffset
        mark_class_count     (u16), // markClassCount
        marks_offset         (u16), // markArrayOffset
        bases_offset         (u16), // baseArrayOffset

        mark_coverage (coverage::Record) |this, tape, position| {
            jump_take!(tape, position, this.mark_coverage_offset)
        },

        base_coverage (coverage::Record) |this, tape, position| {
            jump_take!(tape, position, this.base_coverage_offset)
        },

        marks (mark::Records1) |this, tape, position| {
            jump_take!(tape, position, this.marks_offset)
        },

        bases (base::Records) |this, tape, position| {
            jump_take_given!(tape, position, this.bases_offset, this.mark_class_count)
        },
    }
}

table! {
    @position
    /// A mark-to-ligature attachment.
    pub MarkToLigature { // MarkLigPosFormat1
        format                   (u16) = { 1 }, // posFormat
        mark_coverage_offset     (u16), // markCoverageOffset
        ligature_coverage_offset (u16), // ligatureCoverageOffset
        mark_class_count         (u16), // markClassCount
        marks_offset             (u16), // markArrayOffset
        ligatures_offset         (u16), // ligatureArrayOffset

        mark_coverage (coverage::Record) |this, tape, position| {
            jump_take!(tape, position, this.mark_coverage_offset)
        },

        ligature_coverage (coverage::Record) |this, tape, position| {
            jump_take!(tape, position, this.ligature_coverage_offset)
        },

        marks (mark::Records1) |this, tape, position| {
            jump_take!(tape, position, this.marks_offset)
        },

        ligatures (ligature::Records) |this, tape, position| {
            jump_take_given!(tape, position, this.ligatures_offset, this.mark_class_count)
        },
    }
}

table! {
    @position
    /// A mark-to-mark attachment.
    pub MarkToMark { // MarkMarkPosFormat1
        format                (u16) = { 1 }, // posFormat
        mark1_coverage_offset (u16), // mark1CoverageOffset
        mark2_coverage_offset (u16), // mark2CoverageOffset
        mark_class_count      (u16), // markClassCount
        mark1s_offset         (u16), // mark1ArrayOffset
        mark2s_offset         (u16), // mark2ArrayOffset

        mark1_coverage (coverage::Record) |this, tape, position| {
            jump_take!(tape, position, this.mark1_coverage_offset)
        },

        mark2_coverage (coverage::Record) |this, tape, position| {
            jump_take!(tape, position, this.mark2_coverage_offset)
        },

        mark1s (mark::Records1) |this, tape, position| {
            jump_take!(tape, position, this.mark1s_offset)
        },

        mark2s (mark::Records2) |this, tape, position| {
            jump_take_given!(tape, position, this.mark2s_offset, this.mark_class_count)
        },
    }
}

impl crate::walue::Read<'static> for Connection {
    type Parameter = u64;

    fn read<T: crate::tape::Read>(tape: &mut T, position: u64) -> Result<Self> {
        let start_anchor_offset = tape.take()?;
        let end_anchor_offset = tape.take()?;
        let (start_anchor, end_anchor) = tape.stay(|tape| {
            Ok((
                jump_take_maybe!(@unwrap tape, position, start_anchor_offset),
                jump_take_maybe!(@unwrap tape, position, end_anchor_offset),
            ))
        })?;
        Ok(Self {
            start_anchor_offset,
            end_anchor_offset,
            start_anchor,
            end_anchor,
        })
    }
}

impl crate::value::Write for Cursive {
    fn write<T: crate::tape::Write>(&self, tape: &mut T) -> Result<()> {
        // The count and the offsets are computed, and the coverage and the anchors follow the
        // connections in this order, with identical anchors placed once.
        let fixed = 6 + 4 * self.connections.len();
        let mut chunks = vec![crate::value::Write::to_bytes(&self.coverage)?];
        for connection in self.connections.iter() {
            for anchor in [&connection.start_anchor, &connection.end_anchor]
                .into_iter()
                .flatten()
            {
                chunks.push(crate::value::Write::to_bytes(anchor)?);
            }
        }
        let (offsets, chunks) = crate::offset::arrange(fixed, chunks);
        let mut offsets = offsets.into_iter();
        let coverage_offset = offsets.next().unwrap_or(0);
        tape.give(&self.format)?;
        tape.give(&crate::offset::narrow(coverage_offset)?)?;
        tape.give(&crate::offset::narrow(self.connections.len())?)?;
        for connection in self.connections.iter() {
            for anchor in [&connection.start_anchor, &connection.end_anchor] {
                match anchor {
                    Some(_) => tape.give(&crate::offset::narrow(offsets.next().unwrap_or(0))?)?,
                    _ => tape.give(&0u16)?,
                }
            }
        }
        for chunk in chunks {
            tape.give_bytes(&chunk)?;
        }
        Ok(())
    }
}

impl crate::value::Write for MarkToBase {
    #[inline]
    fn write<T: crate::tape::Write>(&self, tape: &mut T) -> Result<()> {
        give_attachment(
            tape,
            (self.format, self.mark_class_count),
            [
                crate::value::Write::to_bytes(&self.mark_coverage)?,
                crate::value::Write::to_bytes(&self.base_coverage)?,
                crate::value::Write::to_bytes(&self.marks)?,
                crate::value::Write::to_bytes(&self.bases)?,
            ],
        )
    }
}

impl crate::value::Write for MarkToLigature {
    #[inline]
    fn write<T: crate::tape::Write>(&self, tape: &mut T) -> Result<()> {
        give_attachment(
            tape,
            (self.format, self.mark_class_count),
            [
                crate::value::Write::to_bytes(&self.mark_coverage)?,
                crate::value::Write::to_bytes(&self.ligature_coverage)?,
                crate::value::Write::to_bytes(&self.marks)?,
                crate::value::Write::to_bytes(&self.ligatures)?,
            ],
        )
    }
}

impl crate::value::Write for MarkToMark {
    #[inline]
    fn write<T: crate::tape::Write>(&self, tape: &mut T) -> Result<()> {
        give_attachment(
            tape,
            (self.format, self.mark_class_count),
            [
                crate::value::Write::to_bytes(&self.mark1_coverage)?,
                crate::value::Write::to_bytes(&self.mark2_coverage)?,
                crate::value::Write::to_bytes(&self.mark1s)?,
                crate::value::Write::to_bytes(&self.mark2s)?,
            ],
        )
    }
}

// Write an attachment given its format, its count of mark classes, and its two coverages and two
// arrays, which follow the fields in this order with their offsets computed.
fn give_attachment<T: crate::tape::Write>(
    tape: &mut T,
    (format, mark_class_count): (u16, u16),
    chunks: [Vec<u8>; 4],
) -> Result<()> {
    let (offsets, chunks) = crate::offset::arrange(12, chunks.to_vec());
    tape.give(&format)?;
    tape.give(&crate::offset::narrow(offsets[0])?)?;
    tape.give(&crate::offset::narrow(offsets[1])?)?;
    tape.give(&mark_class_count)?;
    tape.give(&crate::offset::narrow(offsets[2])?)?;
    tape.give(&crate::offset::narrow(offsets[3])?)?;
    for chunk in chunks {
        tape.give_bytes(&chunk)?;
    }
    Ok(())
}
