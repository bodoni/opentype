//! Composite modes.

choices! {
    /// A composite mode.
    pub enum Mode(u8) { // CompositeMode
        0 => Clear,
        1 => Source,
        2 => Destination,
        3 => SourceOver,
        4 => DestinationOver,
        5 => SourceIn,
        6 => DestinationIn,
        7 => SourceOut,
        8 => DestinationOut,
        9 => SourceAtop,
        10 => DestinationAtop,
        11 => Xor,
        12 => Plus,
        13 => Screen,
        14 => Overlay,
        15 => Darken,
        16 => Lighten,
        17 => ColorDodge,
        18 => ColorBurn,
        19 => HardLight,
        20 => SoftLight,
        21 => Difference,
        22 => Exclusion,
        23 => Multiply,
        24 => HSLHue,
        25 => HSLSaturation,
        26 => HSLColor,
        27 => HSLLuminosity,
        _ => Other,
    }
}
