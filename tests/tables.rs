#[macro_use]
mod support;

mod tables {
    mod color {
        mod glyphs;
        mod palettes;
    }

    mod glyph {
        mod definition;
        mod positioning;
        mod substitution;
    }

    mod remap;

    mod variations {
        mod axis;
        mod font;
        mod glyph;
        mod horizontal_metrics;
        mod metrics;
    }

    mod write;
}
