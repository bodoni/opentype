use truetype::glyph::{Mapping, Remap};

use crate::tables::variations::glyph::Table;

impl Remap for Table {
    fn remap(&mut self, mapping: &Mapping) -> bool {
        // The data of each glyph kept moves to its new identifier, and the identifiers that no
        // glyph is mapped to get no data, whereas the shared tuples stay.
        let count = mapping
            .iter()
            .map(|(_, glyph_id)| glyph_id as usize + 1)
            .max()
            .unwrap_or(0);
        let mut data = vec![vec![]; count];
        for (glyph_id, other_glyph_id) in mapping.iter() {
            if let Some(value) = self.data.get_mut(glyph_id as usize) {
                data[other_glyph_id as usize] = std::mem::take(value);
            }
        }
        self.data = data;
        self.header.glyph_count = count as u16;
        count > 0
    }
}
