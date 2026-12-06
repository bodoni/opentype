//! Positionings.

use bytewise::offset::Offset32;

use crate::layout::correction::{self, Visit};
use crate::layout::mapping::{Mapping, Remap};
use crate::tables::glyph_positioning::Type;

table! {
    /// An extension positioning.
    pub struct Extension { // ExtensionPosFormat1
        format: u16 = 1,            // posFormat
        r#type: u16,                // extensionLookupType
        #[given(|this| this.r#type)]
        table: Offset32<Box<Type>>, // extensionOffset
    }
}

impl Remap for Extension {
    #[inline]
    fn remap(&mut self, mapping: &Mapping) -> bool {
        self.table.remap(mapping)
    }
}

impl Visit for Extension {
    #[inline]
    fn visit(&mut self, function: &mut dyn FnMut(&mut correction::Record)) {
        self.table.visit(function)
    }
}
