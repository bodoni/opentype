use std::collections::BTreeSet;

use crate::Result;
use crate::layout::feature::Variations;
use crate::layout::{feature, lookup, script};

/// A layout directory.
#[derive(Clone, Debug)]
pub struct Table<T> {
    pub major_version: u16,    // majorVersion
    pub minor_version: u16,    // minorVersion
    pub script_offset: u16,    // scriptListOffset
    pub feature_offset: u16,   // featureListOffset
    pub lookup_offset: u16,    // lookupListOffset
    pub variation_offset: u32, // featureVariationsOffset

    pub scripts: script::Records,
    pub features: feature::Records,
    pub lookups: lookup::Records<T>,
    pub variations: Option<Variations>,
}

// The bytes of a lookup list with the positions of its stubs of extensions and the tables of the
// extensions.
struct Lookups {
    bytes: Vec<u8>,
    positions: Vec<usize>,
    targets: Vec<Vec<u8>>,
}

impl<T: lookup::Type> Table<T> {
    /// Return the indices of the lookups that might be applied given feature tags.
    ///
    /// The lookups are those of the features with the given tags in any script and language,
    /// those of the required features, those referred to by no feature, which might be used via
    /// feature variations, and those referred to by any of these lookups, recursively.
    pub fn lookup_indices(&self, tags: &BTreeSet<truetype::Tag>) -> BTreeSet<u16> {
        let count = self.lookups.records.len();
        let mut required = BTreeSet::new();
        for record in self.scripts.records.iter() {
            for language in record
                .default_language
                .iter()
                .chain(&record.language_records)
            {
                if language.required_feature_index != 0xFFFF {
                    required.insert(language.required_feature_index as usize);
                }
            }
        }
        let mut referred = BTreeSet::new();
        let mut values = BTreeSet::new();
        for (index, (header, record)) in self
            .features
            .headers
            .iter()
            .zip(&self.features.records)
            .enumerate()
        {
            referred.extend(record.lookup_indices.iter().copied());
            if tags.contains(&header.tag) || required.contains(&index) {
                values.extend(record.lookup_indices.iter().copied());
            }
        }
        values.extend(
            (0..count)
                .map(|index| index as u16)
                .filter(|index| !referred.contains(index)),
        );
        let mut queue = values.iter().copied().collect::<Vec<_>>();
        while let Some(index) = queue.pop() {
            if let Some(record) = self.lookups.records.get(index as usize) {
                for table in record.tables.iter() {
                    for index in table.lookup_indices() {
                        if values.insert(index) {
                            queue.push(index);
                        }
                    }
                }
            }
        }
        values.retain(|index| (*index as usize) < count);
        values
    }
}

impl<U> crate::value::Read for Table<U>
where
    U: crate::walue::Read<'static, Parameter = u16>,
{
    fn read<T: crate::tape::Read>(tape: &mut T) -> Result<Self> {
        let position = tape.position()?;
        let major_version = tape.take()?;
        let minor_version = tape.take()?;
        match (major_version, minor_version) {
            (1, 0) | (1, 1) => {}
            value => raise!("found an unknown version of the directory table {value:?}"),
        }
        let script_offset = tape.take()?;
        let feature_offset = tape.take()?;
        let lookup_offset = tape.take()?;
        let variation_offset = match (major_version, minor_version) {
            (1, 1) => tape.take()?,
            _ => 0,
        };
        #[cfg(not(feature = "ignore-incomplete-directories"))]
        let (scripts, features, lookups): (script::Records, feature::Records, _) = (
            jump_take!(@unwrap tape, position, script_offset),
            jump_take!(@unwrap tape, position, feature_offset),
            jump_take!(@unwrap tape, position, lookup_offset),
        );
        #[cfg(feature = "ignore-incomplete-directories")]
        let (scripts, features, lookups): (script::Records, feature::Records, _) = (
            jump_take_maybe!(@unwrap tape, position, script_offset).unwrap_or_default(),
            jump_take_maybe!(@unwrap tape, position, feature_offset).unwrap_or_default(),
            jump_take_maybe!(@unwrap tape, position, lookup_offset).unwrap_or_default(),
        );
        let variations = if variation_offset > 0 {
            tape.jump(position + variation_offset as u64)?;
            let tags = features
                .headers
                .iter()
                .map(|header| header.tag)
                .collect::<Vec<_>>();
            Some(tape.take_given(&tags[..])?)
        } else {
            None
        };
        Ok(Table {
            major_version,
            minor_version,
            script_offset,
            feature_offset,
            lookup_offset,
            variation_offset,
            scripts,
            features,
            lookups,
            variations,
        })
    }
}

impl<U> crate::value::Write for Table<U>
where
    U: crate::value::Write + lookup::Type,
{
    fn write<T: crate::tape::Write>(&self, tape: &mut T) -> Result<()> {
        // The offsets are computed, and the scripts, the features, the lookups, and the feature
        // variations follow the header in this order. The version is 1.1 when there are feature
        // variations and 1.0 otherwise. The tables of extensions are placed at the end, with
        // identical ones placed once, so that the lookups stay within the reach of their 16-bit
        // offsets.
        let scripts = crate::value::Write::to_bytes(&self.scripts)?;
        let features = crate::value::Write::to_bytes(&self.features)?;
        let Lookups {
            bytes: mut lookups,
            positions: stubs,
            targets,
        } = arrange_lookups(&self.lookups)?;
        let variations = self
            .variations
            .as_ref()
            .map(crate::value::Write::to_bytes)
            .transpose()?;
        let start = if variations.is_some() { 14 } else { 10 };
        let feature_offset = start + scripts.len();
        let lookup_offset = feature_offset + features.len();
        let variation_offset = lookup_offset + lookups.len();
        let end = variation_offset + variations.as_ref().map(Vec::len).unwrap_or(0);
        let (target_offsets, targets) = crate::offset::arrange(end, targets);
        for (stub, target) in stubs.into_iter().zip(target_offsets) {
            let offset = crate::offset::widen(target - (lookup_offset + stub))?;
            lookups[(stub + 4)..(stub + 8)].copy_from_slice(&offset.to_be_bytes());
        }
        tape.give(&1u16)?;
        tape.give(&(variations.is_some() as u16))?;
        tape.give(&crate::offset::narrow(start)?)?;
        tape.give(&crate::offset::narrow(feature_offset)?)?;
        tape.give(&crate::offset::narrow(lookup_offset)?)?;
        if variations.is_some() {
            tape.give(&crate::offset::widen(variation_offset)?)?;
        }
        tape.give_bytes(&scripts)?;
        tape.give_bytes(&features)?;
        tape.give_bytes(&lookups)?;
        if let Some(variations) = variations {
            tape.give_bytes(&variations)?;
        }
        for target in targets {
            tape.give_bytes(&target)?;
        }
        Ok(())
    }
}

// Return the bytes of a lookup list in which extensions are stubs with their offsets left to be
// filled in, together with the positions of the stubs relative to the start of the list and the
// bytes of the tables of the extensions in the same order. The headers of the lookups are placed
// first and their tables after them, with identical tables placed once, as compilers do, so that
// each lookup reaches its tables with its 16-bit offsets regardless of the size of the others.
fn arrange_lookups<U>(lookups: &lookup::Records<U>) -> Result<Lookups>
where
    U: crate::value::Write + lookup::Type,
{
    let mut tables = vec![];
    let mut counts = Vec::with_capacity(lookups.records.len());
    let mut targets = vec![];
    let mut stubs = vec![];
    for record in lookups.records.iter() {
        for table in record.tables.iter() {
            match table.extension() {
                Some((r#type, inner)) => {
                    // The stubs are made unique by their index, which is overwritten later, so
                    // that they are not shared.
                    let mut stub = vec![0, 1];
                    stub.extend(r#type.to_be_bytes());
                    stub.extend((targets.len() as u32).to_be_bytes());
                    stubs.push(tables.len());
                    targets.push(crate::value::Write::to_bytes(inner)?);
                    tables.push(stub);
                }
                _ => tables.push(crate::value::Write::to_bytes(table)?),
            }
        }
        counts.push(record.tables.len());
    }
    let mut header_offsets = Vec::with_capacity(counts.len());
    let mut offset = 2 + 2 * counts.len();
    for (record, count) in lookups.records.iter().zip(counts.iter()) {
        header_offsets.push(offset);
        offset += 6
            + 2 * count
            + if record.flags.has_mark_filtering() {
                2
            } else {
                0
            };
    }
    let (table_offsets, tables) = crate::offset::arrange(offset, tables);
    let mut bytes = vec![];
    bytes.extend(crate::offset::narrow(counts.len())?.to_be_bytes());
    for offset in header_offsets.iter() {
        bytes.extend(crate::offset::narrow(*offset)?.to_be_bytes());
    }
    let mut index = 0;
    for ((record, count), header_offset) in lookups
        .records
        .iter()
        .zip(counts.iter())
        .zip(header_offsets.iter())
    {
        bytes.extend(record.r#type.to_be_bytes());
        bytes.extend(record.flags.0.to_be_bytes());
        bytes.extend(crate::offset::narrow(*count)?.to_be_bytes());
        for table_offset in &table_offsets[index..(index + count)] {
            bytes.extend(crate::offset::narrow(table_offset - header_offset)?.to_be_bytes());
        }
        if record.flags.has_mark_filtering() {
            match record.mark_filtering_set {
                Some(value) => bytes.extend(value.to_be_bytes()),
                _ => raise!("found no mark-filtering set in a lookup"),
            }
        }
        index += count;
    }
    for table in tables {
        bytes.extend(table);
    }
    let positions = stubs
        .into_iter()
        .map(|index| table_offsets[index])
        .collect();
    Ok(Lookups {
        bytes,
        positions,
        targets,
    })
}
