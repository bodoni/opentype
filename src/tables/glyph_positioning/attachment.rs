//! Attachments.

use bytewise::offset::Offset16;

use crate::layout::correction::{self, Visit};
use crate::layout::coverage;
use crate::tables::glyph_positioning::anchor;
use crate::tables::glyph_positioning::{base, ligature, mark};

table! {
    /// A cursive attachment.
    pub struct Cursive { // CursivePosFormat1
        format: u16 = 1,                      // posFormat
        coverage: Offset16<coverage::Record>, // coverageOffset
        connection_count: u16,                // entryExitCount
        #[count(connection_count)]
        connections: Vec<Connection>,         // entryExitRecords
    }
}

table! {
    /// A connection of a cursive attachment.
    pub struct Connection { // EntryExitRecord
        start_anchor: Option<Offset16<anchor::Record>>, // entryAnchorOffset
        end_anchor: Option<Offset16<anchor::Record>>,   // exitAnchorOffset
    }
}

table! {
    /// A mark-to-base attachment.
    pub struct MarkToBase { // MarkBasePosFormat1
        format: u16 = 1,                           // posFormat
        mark_coverage: Offset16<coverage::Record>, // markCoverageOffset
        base_coverage: Offset16<coverage::Record>, // baseCoverageOffset
        mark_class_count: u16,                     // markClassCount
        marks: Offset16<mark::Records1>,           // markArrayOffset
        #[given(|this| this.mark_class_count)]
        bases: Offset16<base::Records>,            // baseArrayOffset
    }
}

table! {
    /// A mark-to-ligature attachment.
    pub struct MarkToLigature { // MarkLigPosFormat1
        format: u16 = 1,                               // posFormat
        mark_coverage: Offset16<coverage::Record>,     // markCoverageOffset
        ligature_coverage: Offset16<coverage::Record>, // ligatureCoverageOffset
        mark_class_count: u16,                         // markClassCount
        marks: Offset16<mark::Records1>,               // markArrayOffset
        #[given(|this| this.mark_class_count)]
        ligatures: Offset16<ligature::Records>,        // ligatureArrayOffset
    }
}

table! {
    /// A mark-to-mark attachment.
    pub struct MarkToMark { // MarkMarkPosFormat1
        format: u16 = 1,                            // posFormat
        mark1_coverage: Offset16<coverage::Record>, // mark1CoverageOffset
        mark2_coverage: Offset16<coverage::Record>, // mark2CoverageOffset
        mark_class_count: u16,                      // markClassCount
        mark1s: Offset16<mark::Records1>,           // mark1ArrayOffset
        #[given(|this| this.mark_class_count)]
        mark2s: Offset16<mark::Records2>,           // mark2ArrayOffset
    }
}

impl Visit for Cursive {
    fn visit(&mut self, function: &mut dyn FnMut(&mut correction::Record)) {
        for connection in self.connections.iter_mut() {
            connection.start_anchor.visit(function);
            connection.end_anchor.visit(function);
        }
    }
}

impl Visit for MarkToBase {
    fn visit(&mut self, function: &mut dyn FnMut(&mut correction::Record)) {
        marks(&mut self.marks, function);
        for record in self.bases.records.iter_mut() {
            record.anchors.visit(function);
        }
    }
}

impl Visit for MarkToLigature {
    fn visit(&mut self, function: &mut dyn FnMut(&mut correction::Record)) {
        marks(&mut self.marks, function);
        for record in self.ligatures.records.iter_mut() {
            for component in record.components.iter_mut() {
                component.anchors.visit(function);
            }
        }
    }
}

impl Visit for MarkToMark {
    fn visit(&mut self, function: &mut dyn FnMut(&mut correction::Record)) {
        marks(&mut self.mark1s, function);
        for record in self.mark2s.records.iter_mut() {
            record.anchors.visit(function);
        }
    }
}

fn marks(records: &mut mark::Records1, function: &mut dyn FnMut(&mut correction::Record)) {
    for record in records.records.iter_mut() {
        record.anchor.visit(function);
    }
}
