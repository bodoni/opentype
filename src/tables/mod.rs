//! Primary tables.

pub mod color;
pub mod glyph;
pub mod variations;

pub use color::Glyphs as ColorGlyphs;
pub use color::Palettes as ColorPalettes;
pub use glyph::Definition as GlyphDefinition;
pub use glyph::Positioning as GlyphPositioning;
pub use glyph::Substitution as GlyphSubstitution;
pub use variations::Axis as AxisVariations;
pub use variations::Font as FontVariations;
pub use variations::Glyph as GlyphVariations;
pub use variations::HorizontalMetrics as HorizontalMetricsVariations;
pub use variations::Metrics as MetricsVariations;
pub use variations::VerticalMetrics as VerticalMetricsVariations;
