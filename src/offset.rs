use std::collections::HashMap;

use crate::Result;

// Return the offsets of chunks placed one after another starting at a given offset, with
// identical chunks placed once and sharing an offset, together with the chunks to place.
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
