//! Attachments.

use bytewise::offset::Offset16;
use truetype::glyph::{Mapping, Remap};

use crate::layout::correction::{self, Visit};
use crate::layout::coverage;
use crate::layout::mapping::{aligned, count};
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

impl Remap for Cursive {
    fn remap(&mut self, mapping: &Mapping) -> bool {
        aligned(&mut self.coverage, &mut self.connections, mapping, |_| true);
        self.connection_count = count(self.connections.len());
        !self.connections.is_empty()
    }
}

impl Remap for MarkToBase {
    fn remap(&mut self, mapping: &Mapping) -> bool {
        let marks = &mut self.marks;
        aligned(&mut self.mark_coverage, &mut marks.records, mapping, |_| {
            true
        });
        marks.record_count = count(marks.records.len());
        let bases = &mut self.bases;
        aligned(&mut self.base_coverage, &mut bases.records, mapping, |_| {
            true
        });
        bases.record_count = count(bases.records.len());
        !marks.records.is_empty() && !bases.records.is_empty()
    }
}

impl Remap for MarkToLigature {
    fn remap(&mut self, mapping: &Mapping) -> bool {
        let marks = &mut self.marks;
        aligned(&mut self.mark_coverage, &mut marks.records, mapping, |_| {
            true
        });
        marks.record_count = count(marks.records.len());
        let ligatures = &mut self.ligatures;
        aligned(
            &mut self.ligature_coverage,
            &mut ligatures.records,
            mapping,
            |_| true,
        );
        ligatures.record_count = count(ligatures.records.len());
        !marks.records.is_empty() && !ligatures.records.is_empty()
    }
}

impl Remap for MarkToMark {
    fn remap(&mut self, mapping: &Mapping) -> bool {
        let mark1s = &mut self.mark1s;
        aligned(
            &mut self.mark1_coverage,
            &mut mark1s.records,
            mapping,
            |_| true,
        );
        mark1s.record_count = count(mark1s.records.len());
        let mark2s = &mut self.mark2s;
        aligned(
            &mut self.mark2_coverage,
            &mut mark2s.records,
            mapping,
            |_| true,
        );
        mark2s.record_count = count(mark2s.records.len());
        !mark1s.records.is_empty() && !mark2s.records.is_empty()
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
