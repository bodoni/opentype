use truetype::glyph::{Mapping, Remap};

use crate::layout::subset::{aligned, count};
use crate::tables::glyph_positioning::{Type, adjustment, attachment, pair, positioning};

impl Remap for adjustment::Single {
    fn remap(&mut self, mapping: &Mapping) -> bool {
        match self {
            Self::Format1(table) => table.coverage.remap(mapping),
            Self::Format2(table) => {
                aligned(&mut table.coverage, &mut table.values, mapping, |_| true);
                table.value_count = count(table.values.len());
                !table.values.is_empty()
            }
        }
    }
}

impl Remap for adjustment::Pair {
    fn remap(&mut self, mapping: &Mapping) -> bool {
        match self {
            Self::Format1(table) => {
                aligned(
                    &mut table.coverage,
                    &mut table.records,
                    mapping,
                    |records| records.remap(mapping),
                );
                table.record_count = count(table.records.len());
                !table.records.is_empty()
            }
            Self::Format2(table) => {
                // The first classes of no glyph covered and kept and the second classes of no
                // glyph kept are dropped together with their records.
                let class1s = table.class1.renumber(
                    table
                        .coverage
                        .iter()
                        .map(|(glyph_id, _)| glyph_id)
                        .filter(|glyph_id| mapping.get(*glyph_id).is_some()),
                );
                let class2s = table
                    .class2
                    .renumber(mapping.iter().map(|(glyph_id, _)| glyph_id));
                let records = std::mem::take(&mut table.records);
                table.records = class1s
                    .keys()
                    .map(|index| {
                        let record = records.get(*index as usize);
                        pair::Records2 {
                            records: class2s
                                .keys()
                                .map(|index| {
                                    record
                                        .and_then(|record| record.records.get(*index as usize))
                                        .cloned()
                                        .unwrap_or_default()
                                })
                                .collect(),
                        }
                    })
                    .collect();
                table.class1_count = count(class1s.len());
                table.class2_count = count(class2s.len());
                table
                    .class1
                    .remap_classes(mapping, |index| class1s.get(&index).copied());
                table
                    .class2
                    .remap_classes(mapping, |index| class2s.get(&index).copied());
                table.coverage.remap(mapping)
            }
        }
    }
}

impl Remap for attachment::Cursive {
    fn remap(&mut self, mapping: &Mapping) -> bool {
        aligned(&mut self.coverage, &mut self.connections, mapping, |_| true);
        self.connection_count = count(self.connections.len());
        !self.connections.is_empty()
    }
}

impl Remap for attachment::MarkToBase {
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

impl Remap for attachment::MarkToLigature {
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

impl Remap for attachment::MarkToMark {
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

impl Remap for pair::Records1 {
    fn remap(&mut self, mapping: &Mapping) -> bool {
        self.records
            .retain_mut(|record| match mapping.get(record.glyph2_id) {
                Some(glyph_id) => {
                    record.glyph2_id = glyph_id;
                    true
                }
                _ => false,
            });
        self.record_count = count(self.records.len());
        !self.records.is_empty()
    }
}

impl Remap for positioning::Extension {
    #[inline]
    fn remap(&mut self, mapping: &Mapping) -> bool {
        self.table.remap(mapping)
    }
}

impl Remap for Type {
    fn remap(&mut self, mapping: &truetype::glyph::Mapping) -> bool {
        match self {
            Self::SingleAdjustment(table) => table.remap(mapping),
            Self::PairAdjustment(table) => table.remap(mapping),
            Self::CursiveAttachment(table) => table.remap(mapping),
            Self::MarkToBaseAttachment(table) => table.remap(mapping),
            Self::MarkToLigatureAttachment(table) => table.remap(mapping),
            Self::MarkToMarkAttachment(table) => table.remap(mapping),
            Self::ContextualPositioning(table) => table.remap(mapping),
            Self::ChainedContextualPositioning(table) => table.remap(mapping),
            Self::ExtensionPositioning(table) => table.remap(mapping),
        }
    }
}
