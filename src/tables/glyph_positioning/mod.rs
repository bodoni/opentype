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
pub mod positioning;
pub mod value;

use std::collections::BTreeSet;

use crate::Result;
use crate::layout::{Directory, context};

/// A glyph-positioning table.
pub type Table = Directory<Type>;

/// A glyph-positioning type.
#[derive(Clone, Debug)]
pub enum Type {
    SingleAdjustment(adjustment::Single),
    PairAdjustment(adjustment::Pair),
    CursiveAttachment(attachment::Cursive),
    MarkToBaseAttachment(attachment::MarkToBase),
    MarkToLigatureAttachment(attachment::MarkToLigature),
    MarkToMarkAttachment(attachment::MarkToMark),
    ContextualPositioning(context::Record),
    ChainedContextualPositioning(context::ChainedRecord),
    ExtensionPositioning(positioning::Extension),
}

impl crate::layout::lookup::Type for Type {
    fn lookup_indices(&self) -> BTreeSet<u16> {
        match self {
            Self::ContextualPositioning(table) => table.lookup_indices(),
            Self::ChainedContextualPositioning(table) => table.lookup_indices(),
            Self::ExtensionPositioning(table) => table.table.lookup_indices(),
            _ => Default::default(),
        }
    }

    fn extension(&self) -> Option<(u16, &Self)> {
        match self {
            Self::ExtensionPositioning(table) => Some((table.r#type, &table.table)),
            _ => None,
        }
    }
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

impl crate::value::Write for Type {
    fn write<T: crate::tape::Write>(&self, tape: &mut T) -> Result<()> {
        match self {
            Self::SingleAdjustment(value) => tape.give(value),
            Self::PairAdjustment(value) => tape.give(value),
            Self::CursiveAttachment(value) => tape.give(value),
            Self::MarkToBaseAttachment(value) => tape.give(value),
            Self::MarkToLigatureAttachment(value) => tape.give(value),
            Self::MarkToMarkAttachment(value) => tape.give(value),
            Self::ContextualPositioning(value) => tape.give(value),
            Self::ChainedContextualPositioning(value) => tape.give(value),
            Self::ExtensionPositioning(value) => tape.give(value),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use super::{Type, adjustment};
    use crate::layout::coverage;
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
                    coverage::Record::Format1(coverage) => assert_eq!(coverage.glyph_ids, [10, 11]),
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
