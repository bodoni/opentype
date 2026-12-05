//! Axes.

use truetype::tables::names::NameID;
use truetype::{Tag, q32};

table! {
    @read
    /// An axis record of a font-variations table.
    #[derive(Copy)]
    pub Record { // VariationAxisRecord
        tag           (Tag   ), // tag
        min_value     (q32   ), // minValue
        default_value (q32   ), // defaultValue
        max_value     (q32   ), // maxValue
        flags         (Flags ), // flags
        name_id       (NameID), // axisNameID
    }
}

flags! {
    /// Axis-record flags.
    pub Flags(u16) {
        0b0000_0000_0000_0001 => is_hidden,
        0b1111_1111_1111_1110 => is_invalid,
    }
}
