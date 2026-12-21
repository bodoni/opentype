//! The [vertical-metrics-variations table][1].
//!
//! [1]: https://learn.microsoft.com/en-us/typography/opentype/spec/vvar

#[cfg(test)]
mod tests;

use bytewise::offset::Offset32;
use truetype::GlyphID;

use crate::variations::index::Map;
use crate::variations::item::Store;

table! {
    /// A vertical-metrics-variations table.
    pub struct Table { // 'VVAR' header
        major_version: u16 = 1,                         // majorVersion
        minor_version: u16 = 0,                         // minorVersion
        variations: Offset32<Store>,                    // itemVariationStoreOffset
        advance_height_map: Option<Offset32<Map>>,      // advanceHeightMappingOffset
        top_side_bearing_map: Option<Offset32<Map>>,    // tsbMappingOffset
        bottom_side_bearing_map: Option<Offset32<Map>>, // bsbMappingOffset
        vertical_origin_map: Option<Offset32<Map>>,     // vOrgMappingOffset
    }
}

impl Table {
    /// Compute the delta of the advance height of a glyph given normalized coordinates.
    ///
    /// Without a map, the delta sets are those of the first record of the item variation store,
    /// one per glyph. The result is none when the glyph has no delta set.
    pub fn advance_height(&self, glyph_id: GlyphID, coordinates: &[f32]) -> Option<f32> {
        let (outer, inner) = match self.advance_height_map {
            Some(ref map) => map.get(glyph_id as u32)?,
            _ => (0, glyph_id),
        };
        self.variations.evaluate(outer, inner, coordinates)
    }

    /// Compute the delta of the bottom side bearing of a glyph given normalized coordinates.
    ///
    /// The result is none when there is no map, in which case the side bearing is to be derived
    /// from the outline, or when the glyph has no delta set.
    pub fn bottom_side_bearing(&self, glyph_id: GlyphID, coordinates: &[f32]) -> Option<f32> {
        let (outer, inner) = self
            .bottom_side_bearing_map
            .as_ref()?
            .get(glyph_id as u32)?;
        self.variations.evaluate(outer, inner, coordinates)
    }

    /// Compute the delta of the top side bearing of a glyph given normalized coordinates.
    ///
    /// The result is none when there is no map, in which case the side bearing is to be derived
    /// from the outline, or when the glyph has no delta set.
    pub fn top_side_bearing(&self, glyph_id: GlyphID, coordinates: &[f32]) -> Option<f32> {
        let (outer, inner) = self.top_side_bearing_map.as_ref()?.get(glyph_id as u32)?;
        self.variations.evaluate(outer, inner, coordinates)
    }

    /// Compute the delta of the vertical origin of a glyph given normalized coordinates.
    ///
    /// The result is none when there is no map, in which case the vertical origin does not vary,
    /// or when the glyph has no delta set.
    pub fn vertical_origin(&self, glyph_id: GlyphID, coordinates: &[f32]) -> Option<f32> {
        let (outer, inner) = self.vertical_origin_map.as_ref()?.get(glyph_id as u32)?;
        self.variations.evaluate(outer, inner, coordinates)
    }
}
