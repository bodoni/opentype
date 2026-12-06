#![feature(test)]

extern crate test;

#[macro_use]
mod support;

benchmark!(
    GlyphSubstitution,
    noto_color_emoji,
    "NotoColorEmoji-Regular.ttf",
    34572
);
benchmark!(
    GlyphSubstitution,
    source_serif_pro,
    "SourceSerifPro-Regular.otf",
    57648
);
