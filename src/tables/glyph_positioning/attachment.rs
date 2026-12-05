//! Attachments.

use bytewise::offset::Offset16;

use crate::layout::coverage;
use crate::tables::glyph_positioning::anchor;
use crate::tables::glyph_positioning::{base, ligature, mark};

table! {
    /// A cursive attachment.
    pub Cursive { // CursivePosFormat1
        format           (u16                       ) = { 1 },              // posFormat
        coverage         (Offset16<coverage::Record>),                      // coverageOffset
        connection_count (u16                       ),                      // entryExitCount
        connections      (Vec<Connection>           ) [connection_count], // entryExitRecords
    }
}

table! {
    /// A connection of a cursive attachment.
    pub Connection { // EntryExitRecord
        start_anchor (Option<Offset16<anchor::Record>>), // entryAnchorOffset
        end_anchor   (Option<Offset16<anchor::Record>>), // exitAnchorOffset
    }
}

table! {
    /// A mark-to-base attachment.
    pub MarkToBase { // MarkBasePosFormat1
        format           (u16                       ) = { 1 }, // posFormat
        mark_coverage    (Offset16<coverage::Record>),         // markCoverageOffset
        base_coverage    (Offset16<coverage::Record>),         // baseCoverageOffset
        mark_class_count (u16                       ),         // markClassCount
        marks            (Offset16<mark::Records1>  ),         // markArrayOffset
        bases            (Offset16<base::Records>   )          // baseArrayOffset
                         @given |this| this.mark_class_count,
    }
}

table! {
    /// A mark-to-ligature attachment.
    pub MarkToLigature { // MarkLigPosFormat1
        format            (u16                        ) = { 1 }, // posFormat
        mark_coverage     (Offset16<coverage::Record> ),         // markCoverageOffset
        ligature_coverage (Offset16<coverage::Record> ),         // ligatureCoverageOffset
        mark_class_count  (u16                        ),         // markClassCount
        marks             (Offset16<mark::Records1>   ),         // markArrayOffset
        ligatures         (Offset16<ligature::Records>)          // ligatureArrayOffset
                          @given |this| this.mark_class_count,
    }
}

table! {
    /// A mark-to-mark attachment.
    pub MarkToMark { // MarkMarkPosFormat1
        format           (u16                       ) = { 1 }, // posFormat
        mark1_coverage   (Offset16<coverage::Record>),         // mark1CoverageOffset
        mark2_coverage   (Offset16<coverage::Record>),         // mark2CoverageOffset
        mark_class_count (u16                       ),         // markClassCount
        mark1s           (Offset16<mark::Records1>  ),         // mark1ArrayOffset
        mark2s           (Offset16<mark::Records2>  )          // mark2ArrayOffset
                         @given |this| this.mark_class_count,
    }
}
