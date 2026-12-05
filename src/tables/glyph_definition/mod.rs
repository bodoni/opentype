//! The [glyph definition][1].
//!
//! [1]: https://learn.microsoft.com/en-gb/typography/opentype/spec/gdef

pub mod attachment;
pub mod caret;
pub mod ligature;
pub mod mark;

use bytewise::offset::{Offset16, Offset32};

use crate::layout::class;
use crate::variations::item::Store;

table! {
    /// A glyph-definition table.
    pub Table { // GDEF
        major_version (u16                                  ) = { 1 }, // majorVersion
        minor_version (u16                                  ),         // minorVersion
        glyph_class   (Option<Offset16<class::Record>>      ),         // glyphClassDefOffset
        attachments   (Option<Offset16<attachment::Records>>),         // attachListOffset
        ligatures     (Option<Offset16<ligature::Records>>  ),         // ligCaretListOffset
        mark_class    (Option<Offset16<class::Record>>      ),         // markAttachClassDefOffset
        marks         (Option<Offset16<mark::Records>>      )          // markGlyphSetsDefOffset
                      @if |this| this.minor_version >= 2,
        variations    (Option<Offset32<Store>>              )          // itemVarStoreOffset
                      @if |this| this.minor_version >= 3,
    }
}
