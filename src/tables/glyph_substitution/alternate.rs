//! Alternates.

use truetype::GlyphID;
use truetype::glyph::{Mapping, Remap};

use crate::layout::mapping::count;

table! {
    /// A set of alternates.
    pub struct Record { // AlternateSet
        glyph_count: u16,        // glyphCount
        #[count(glyph_count)]
        glyph_ids: Vec<GlyphID>, // alternateGlyphIDs
    }
}

impl Remap for Record {
    fn remap(&mut self, mapping: &Mapping) -> bool {
        self.glyph_ids = self
            .glyph_ids
            .iter()
            .filter_map(|glyph_id| mapping.get(*glyph_id))
            .collect();
        self.glyph_count = count(self.glyph_ids.len());
        !self.glyph_ids.is_empty()
    }
}
