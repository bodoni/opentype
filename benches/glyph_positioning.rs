#![feature(test)]

extern crate test;

#[macro_use]
mod support;

benchmark!(
    GlyphPositioning,
    adobe_vf_prototype,
    "AdobeVFPrototype.ttf",
    137912
);
benchmark!(
    GlyphPositioning,
    source_serif_pro,
    "SourceSerifPro-Regular.otf",
    60412
);
