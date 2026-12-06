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

use bytewise::offset::Offset32;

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
            Self::ExtensionPositioning(table) => Some((table.r#type, &**table.table)),
            _ => None,
        }
    }

    fn wrap(r#type: u16, table: Self) -> (u16, Self) {
        let table = positioning::Extension {
            format: 1,
            r#type,
            table: Offset32(Box::new(table)),
        };
        (9, Self::ExtensionPositioning(table))
    }
}

impl Default for Type {
    #[inline]
    fn default() -> Self {
        Self::SingleAdjustment(adjustment::Single::Format1(Default::default()))
    }
}

impl crate::graph::Read<u16> for Type {
    fn read<T: crate::tape::Read>(tape: &mut T, _: u64, r#type: u16) -> Result<Self> {
        Ok(match r#type {
            1 => Self::SingleAdjustment(tape.take()?),
            2 => Self::PairAdjustment(tape.take()?),
            3 => Self::CursiveAttachment(tape.take()?),
            4 => Self::MarkToBaseAttachment(tape.take()?),
            5 => Self::MarkToLigatureAttachment(tape.take()?),
            6 => Self::MarkToMarkAttachment(tape.take()?),
            7 => Self::ContextualPositioning(tape.take()?),
            8 => Self::ChainedContextualPositioning(tape.take()?),
            9 => {
                // An extension cannot refer to another extension.
                if tape.stay(|tape| tape.take::<[u8; 4]>())?[2..] == [0, 9] {
                    raise!("found a malformed extension positioning");
                }
                Self::ExtensionPositioning(tape.take()?)
            }
            value => raise!("found an unknown type of glyph positioning ({value})"),
        })
    }
}

variants! {
    Type {
        SingleAdjustment,
        PairAdjustment,
        CursiveAttachment,
        MarkToBaseAttachment,
        MarkToLigatureAttachment,
        MarkToMarkAttachment,
        ContextualPositioning,
        ChainedContextualPositioning,
        ExtensionPositioning,
    }
}

impl crate::graph::Write<u16> for Type {
    #[inline]
    fn write(&self, graph: &mut crate::graph::Graph, _: u16) -> Result<()> {
        graph.put(self)
    }
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use super::{Type, adjustment};
    use crate::graph::Read;
    use crate::layout::coverage;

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
        let table = match ok!(Type::read(&mut tape, 2, 9)) {
            Type::ExtensionPositioning(table) => table,
            _ => unreachable!(),
        };
        assert_eq!(table.format, 1);
        assert_eq!(table.r#type, 1);
        match &**table.table {
            Type::SingleAdjustment(adjustment::Single::Format1(table)) => {
                assert_eq!(table.value.x_advance, 5);
                match &*table.coverage {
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
        assert!(Type::read(&mut Cursor::new(data), 0, 9).is_err());
    }
}
