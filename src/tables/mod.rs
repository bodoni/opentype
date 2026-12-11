//! Primary tables.

pub mod axis_variations;
pub mod color_glyphs;
pub mod color_palettes;
pub mod font_variations;
pub mod glyph_definition;
pub mod glyph_positioning;
pub mod glyph_substitution;
pub mod glyph_variations;
pub mod horizontal_metrics_variations;

pub use axis_variations::Table as AxisVariations;
pub use color_glyphs::Table as ColorGlyphs;
pub use color_palettes::Table as ColorPalettes;
pub use font_variations::Table as FontVariations;
pub use glyph_definition::Table as GlyphDefinition;
pub use glyph_positioning::Table as GlyphPositioning;
pub use glyph_substitution::Table as GlyphSubstitution;
pub use glyph_variations::Table as GlyphVariations;
pub use horizontal_metrics_variations::Table as HorizontalMetricsVariations;
