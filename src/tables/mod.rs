//! The primary tables.

pub mod color_glyphs;
pub mod color_palettes;
pub mod font_variations;
pub mod glyph_definition;
pub mod glyph_positioning;
pub mod glyph_substitution;
pub mod glyph_variations;

pub use color_glyphs::ColorGlyphs;
pub use color_palettes::ColorPalettes;
pub use font_variations::FontVariations;
pub use glyph_definition::GlyphDefinition;
pub use glyph_positioning::GlyphPositioning;
pub use glyph_substitution::GlyphSubstitution;
pub use glyph_variations::GlyphVariations;
