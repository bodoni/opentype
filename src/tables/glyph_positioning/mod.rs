//! The [glyph positioning][1].
//!
//! [1]: https://learn.microsoft.com/en-us/typography/opentype/spec/gpos

pub mod adjustment;
pub mod anchor;
pub mod attachment;
pub mod base;
pub mod ligature;
pub mod mark;
pub mod pair;
pub mod value;

use crate::Result;
use crate::layout::{ChainedContext, Context, Directory};

/// A glyph positioning.
pub type GlyphPositioning = Directory<Type>;

/// A glyph-positioning type.
#[derive(Clone, Debug)]
pub enum Type {
    SingleAdjustment(adjustment::Single),
    PairAdjustment(adjustment::Pair),
    CursiveAttachment(attachment::Cursive),
    MarkToBaseAttachment(attachment::MarkToBase),
    MarkToLigatureAttachment(attachment::MarkToLigature),
    MarkToMarkAttachment(attachment::MarkToMark),
    ContextualPositioning(Context),
    ChainedContextualPositioning(ChainedContext),
    ExtensionPositioning(ExtensionPositioning),
}

/// An extension positioning.
#[derive(Clone, Debug)]
#[rustfmt::skip]
pub struct ExtensionPositioning { // ExtensionPosFormat1
    pub format: u16, // posFormat
    pub r#type: u16, // extensionLookupType
    pub offset: u32, // extensionOffset

    pub table: Box<Type>,
}

impl crate::walue::Read<'static> for Type {
    type Parameter = u16;

    fn read<T: crate::tape::Read>(tape: &mut T, r#type: u16) -> Result<Self> {
        Ok(match r#type {
            1 => Self::SingleAdjustment(tape.take()?),
            2 => Self::PairAdjustment(tape.take()?),
            3 => Self::CursiveAttachment(tape.take()?),
            4 => Self::MarkToBaseAttachment(tape.take()?),
            5 => Self::MarkToLigatureAttachment(tape.take()?),
            6 => Self::MarkToMarkAttachment(tape.take()?),
            7 => Self::ContextualPositioning(tape.take()?),
            8 => Self::ChainedContextualPositioning(tape.take()?),
            9 => Self::ExtensionPositioning(tape.take()?),
            value => raise!("found an unknown type of glyph positioning ({value})"),
        })
    }
}

impl crate::value::Read for ExtensionPositioning {
    fn read<T: crate::tape::Read>(tape: &mut T) -> Result<Self> {
        let position = tape.position()?;
        let format = tape.take()?;
        if format != 1 {
            raise!("found an unknown format of the extension positioning ({format})");
        }
        let r#type = tape.take()?;
        if r#type == 9 {
            raise!("found a malformed extension positioning");
        }
        let offset = tape.take()?;
        let table = jump_take_given!(@unwrap tape, position, offset, r#type);
        Ok(Self {
            format,
            r#type,
            offset,
            table: Box::new(table),
        })
    }
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use super::{Type, adjustment};
    use crate::layout::Coverage;
    use crate::walue::Read;

    macro_rules! ok(($result:expr) => ($result.unwrap()));

    #[test]
    fn extension_positioning() {
        #[rustfmt::skip]
        let data: &[u8] = &[
            0xff, 0xff, // padding
            0, 1, 0, 1, 0, 0, 0, 10, // ExtensionPosFormat1
            0xff, 0xff, // padding
            0, 1, 0, 8, 0, 4, 0, 5, // SinglePosFormat1
            0, 1, 0, 2, 0, 10, 0, 11, // CoverageFormat1
        ];
        let mut tape = Cursor::new(data);
        tape.set_position(2);
        let table = match ok!(Type::read(&mut tape, 9)) {
            Type::ExtensionPositioning(table) => table,
            _ => unreachable!(),
        };
        assert_eq!(table.format, 1);
        assert_eq!(table.r#type, 1);
        assert_eq!(table.offset, 10);
        match &*table.table {
            Type::SingleAdjustment(adjustment::Single::Format1(table)) => {
                assert_eq!(table.value.x_advance, Some(5));
                match &table.coverage {
                    Coverage::Format1(coverage) => assert_eq!(coverage.glyph_ids, [10, 11]),
                    _ => unreachable!(),
                }
            }
            _ => unreachable!(),
        }

        #[rustfmt::skip]
        let data: &[u8] = &[
            0, 1, 0, 9, 0, 0, 0, 8, // ExtensionPosFormat1
            0, 1, 0, 1, 0, 0, 0, 8, // ExtensionPosFormat1
            0, 1, 0, 8, 0, 4, 0, 5, // SinglePosFormat1
            0, 1, 0, 2, 0, 10, 0, 11, // CoverageFormat1
        ];
        assert!(Type::read(&mut Cursor::new(data), 9).is_err());
    }
}
