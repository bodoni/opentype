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
        let (scripts, features, lookups) = (
            jump_take!(@unwrap tape, position, script_offset),
            jump_take!(@unwrap tape, position, feature_offset),
            jump_take!(@unwrap tape, position, lookup_offset),
        );
        #[cfg(feature = "ignore-incomplete-directories")]
        let (scripts, features, lookups) = (
            jump_take_maybe!(@unwrap tape, position, script_offset).unwrap_or_default(),
            jump_take_maybe!(@unwrap tape, position, feature_offset).unwrap_or_default(),
            jump_take_maybe!(@unwrap tape, position, lookup_offset).unwrap_or_default(),
        );
        let variations = jump_take_maybe!(@unwrap tape, position, variation_offset);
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
