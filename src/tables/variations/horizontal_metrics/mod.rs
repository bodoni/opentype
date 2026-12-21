//! The [horizontal-metrics-variations table][1].
//!
//! [1]: https://learn.microsoft.com/en-us/typography/opentype/spec/hvar

#[cfg(test)]
mod tests;

use bytewise::offset::Offset32;
use truetype::GlyphID;

use crate::variations::index::Map;
use crate::variations::item::Store;

table! {
    /// A horizontal-metrics-variations table.
    pub struct Table { // 'HVAR' header
        major_version: u16 = 1,                        // majorVersion
        minor_version: u16 = 0,                        // minorVersion
        variations: Offset32<Store>,                   // itemVariationStoreOffset
        advance_width_map: Option<Offset32<Map>>,      // advanceWidthMappingOffset
        left_side_bearing_map: Option<Offset32<Map>>,  // lsbMappingOffset
        right_side_bearing_map: Option<Offset32<Map>>, // rsbMappingOffset
    }
}

impl Table {
    /// Compute the delta of the advance width of a glyph given normalized coordinates.
    ///
    /// Without a map, the delta sets are those of the first record of the item variation store,
    /// one per glyph. The result is none when the glyph has no delta set.
    pub fn advance_width(&self, glyph_id: GlyphID, coordinates: &[f32]) -> Option<f32> {
        let (outer, inner) = match self.advance_width_map {
            Some(ref map) => map.get(glyph_id as u32)?,
            _ => (0, glyph_id),
        };
        self.variations.evaluate(outer, inner, coordinates)
    }

    /// Compute the delta of the left side bearing of a glyph given normalized coordinates.
    ///
    /// The result is none when there is no map, in which case the side bearing is to be derived
    /// from the outline, or when the glyph has no delta set.
    pub fn left_side_bearing(&self, glyph_id: GlyphID, coordinates: &[f32]) -> Option<f32> {
        let (outer, inner) = self.left_side_bearing_map.as_ref()?.get(glyph_id as u32)?;
        self.variations.evaluate(outer, inner, coordinates)
    }

    /// Compute the delta of the right side bearing of a glyph given normalized coordinates.
    ///
    /// The result is none when there is no map, in which case the side bearing is to be derived
    /// from the outline, or when the glyph has no delta set.
    pub fn right_side_bearing(&self, glyph_id: GlyphID, coordinates: &[f32]) -> Option<f32> {
        let (outer, inner) = self.right_side_bearing_map.as_ref()?.get(glyph_id as u32)?;
        self.variations.evaluate(outer, inner, coordinates)
    }
}
