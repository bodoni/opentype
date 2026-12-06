//! Ligatures.

use bytewise::offset::Offset16;
use truetype::GlyphID;
use truetype::glyph::{Mapping, Remap};

use crate::layout::mapping::count;

table! {
    /// A ligature record.
    pub struct Record { // Ligature
        glyph_id: GlyphID,       // ligatureGlyph
        glyph_count: u16,        // componentCount
        #[count(glyph_count - 1)]
        glyph_ids: Vec<GlyphID>, // componentGlyphIDs
    }
}

table! {
    /// Ligature records.
    pub struct Records { // LigatureSet
        record_count: u16,              // ligatureCount
        #[count(record_count)]
        records: Vec<Offset16<Record>>, // ligatureOffsets
    }
}

impl Remap for Record {
    fn remap(&mut self, mapping: &Mapping) -> bool {
        // The ligature is dropped if it or any of its components is dropped.
        let glyph_id = match mapping.get(self.glyph_id) {
            Some(value) => value,
            _ => return false,
        };
        match self
            .glyph_ids
            .iter()
            .map(|glyph_id| mapping.get(*glyph_id))
            .collect::<Option<Vec<_>>>()
        {
            Some(glyph_ids) => {
                self.glyph_id = glyph_id;
                self.glyph_ids = glyph_ids;
                true
            }
            _ => false,
        }
    }
}

impl Remap for Records {
    fn remap(&mut self, mapping: &Mapping) -> bool {
        self.records.retain_mut(|record| record.remap(mapping));
        self.record_count = count(self.records.len());
        !self.records.is_empty()
    }
}
