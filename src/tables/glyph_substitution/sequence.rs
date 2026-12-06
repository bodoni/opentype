//! Sequences.

use truetype::GlyphID;

use crate::layout::mapping::{Mapping, Remap};

table! {
    /// A sequence of substitutes.
    pub struct Record { // Sequence
        glyph_count: u16,        // glyphCount
        #[count(glyph_count)]
        glyph_ids: Vec<GlyphID>, // substituteGlyphIDs
    }
}

impl Remap for Record {
    fn remap(&mut self, mapping: &Mapping) -> bool {
        // The sequence is dropped if any of its substitutes is dropped.
        match self
            .glyph_ids
            .iter()
            .map(|glyph_id| mapping.get(*glyph_id))
            .collect::<Option<Vec<_>>>()
        {
            Some(glyph_ids) => {
                self.glyph_ids = glyph_ids;
                true
            }
            _ => false,
        }
    }
}
