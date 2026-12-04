use std::collections::HashMap;

use crate::Result;

// Return the offsets of chunks placed one after another starting at a given offset, with
// identical chunks placed once and sharing an offset, together with the chunks to place.
//
// TODO: This is a temporary solution. Sharing happens only among the chunks of one parent, since
// each writer produces finished bytes, so identical subtables of different parents, such as
// coverages, mark arrays, and anchors shared across subtables and lookups, are written
// repeatedly. Compilers share them across the whole table by placing them after all the tables
// referring to them, which keeps offsets forward and within reach. Without that, written tables
// are larger than the original ones and might not fit into 16-bit offsets at all, as is the case
// for the glyph-positioning table of Noto Serif Bengali. Replace the approach with a serializer
// in which writers produce nodes with links to their children and the placement of the nodes,
// sharing included, is decided for the table as a whole.
pub fn arrange(start: usize, chunks: Vec<Vec<u8>>) -> (Vec<usize>, Vec<Vec<u8>>) {
    let mut offset = start;
    let mut positions = HashMap::new();
    let mut offsets = Vec::with_capacity(chunks.len());
    let mut unique = vec![];
    for chunk in chunks {
        match positions.get(&chunk) {
            Some(position) => offsets.push(*position),
            _ => {
                offsets.push(offset);
                positions.insert(chunk.clone(), offset);
                offset += chunk.len();
                unique.push(chunk);
            }
        }
    }
    (offsets, unique)
}

pub fn narrow(value: usize) -> Result<u16> {
    match u16::try_from(value) {
        Ok(value) => Ok(value),
        _ => raise!("found too large an offset"),
    }
}

pub fn widen(value: usize) -> Result<u32> {
    match u32::try_from(value) {
        Ok(value) => Ok(value),
        _ => raise!("found too large an offset"),
    }
}

// Write a count, offsets relative to the start of the count, and the items, with absent items
// having an offset of zero.
pub fn list<T, U>(tape: &mut T, items: &[Option<&U>]) -> Result<()>
where
    T: crate::tape::Write,
    U: crate::value::Write,
{
    let start = 2 + 2 * items.len();
    let present = items
        .iter()
        .flatten()
        .map(|item| crate::value::Write::to_bytes(*item))
        .collect::<Result<Vec<_>>>()?;
    let (offsets, chunks) = arrange(start, present);
    let mut offsets = offsets.into_iter();
    tape.give(&narrow(items.len())?)?;
    for item in items {
        match item {
            Some(_) => tape.give(&narrow(offsets.next().unwrap_or_default())?)?,
            _ => tape.give(&0u16)?,
        }
    }
    for chunk in chunks {
        tape.give_bytes(&chunk)?;
    }
    Ok(())
}

pub fn serialize<'l, T, U>(values: T) -> Result<Vec<Vec<u8>>>
where
    T: IntoIterator<Item = &'l U>,
    U: crate::value::Write + 'l,
{
    values
        .into_iter()
        .map(crate::value::Write::to_bytes)
        .collect()
}
