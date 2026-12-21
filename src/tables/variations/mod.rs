//! Tables of variations.

pub mod axis;
pub mod font;
pub mod glyph;
pub mod horizontal_metrics;
pub mod metrics;
pub mod vertical_metrics;

pub use axis::Table as Axis;
pub use font::Table as Font;
pub use glyph::Table as Glyph;
pub use horizontal_metrics::Table as HorizontalMetrics;
pub use metrics::Table as Metrics;
pub use vertical_metrics::Table as VerticalMetrics;
