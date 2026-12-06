#![feature(test)]

extern crate test;

#[macro_use]
mod support;

benchmark!(
    ColorGlyphs,
    kalnia_glaze,
    "KalniaGlaze[wdth,wght].ttf",
    118428
);
benchmark!(
    ColorGlyphs,
    noto_color_emoji,
    "NotoColorEmoji-Regular.ttf",
    458792
);
