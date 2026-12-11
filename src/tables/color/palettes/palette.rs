//! Palettes.

flags! {
    /// Palette flags.
    pub struct Flags(u32) {
        0b0000_0000_0000_0000_0000_0000_0000_0001 => is_usable_with_light_background,
        0b0000_0000_0000_0000_0000_0000_0000_0010 => is_usable_with_dark_background,
        0b1111_1111_1111_1111_1111_1111_1111_1100 => is_invalid,
    }
}
