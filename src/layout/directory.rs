use std::collections::BTreeSet;

use bytewise::offset::{Offset16, Offset32};

use crate::Result;
use crate::layout::feature::Variations;
use crate::layout::{feature, lookup, script};

/// A layout directory.
#[derive(Clone, Debug)]
pub struct Table<T> {
    pub major_version: u16,                       // majorVersion
    pub minor_version: u16,                       // minorVersion
    pub scripts: Offset16<script::Records>,       // scriptListOffset
    pub features: Offset16<feature::Records>,     // featureListOffset
    pub lookups: Offset16<lookup::Records<T>>,    // lookupListOffset
    pub variations: Option<Offset32<Variations>>, // featureVariationsOffset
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
        for header in self.scripts.headers.iter() {
            let record = &header.record;
            for language in record
                .default_language
                .iter()
                .map(|language| &**language)
                .chain(record.language_headers.iter().map(|header| &*header.record))
            {
                if language.required_feature_index != 0xFFFF {
                    required.insert(language.required_feature_index as usize);
                }
            }
        }
        let mut referred = BTreeSet::new();
        let mut values = BTreeSet::new();
        for (index, header) in self.features.headers.iter().enumerate() {
            let record = &header.record;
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

impl<U: crate::graph::Read<u16>> crate::graph::Read for Table<U> {
    fn read<T: crate::tape::Read>(tape: &mut T, base: u64, _: ()) -> Result<Self> {
        let major_version = tape.take()?;
        let minor_version = tape.take()?;
        match (major_version, minor_version) {
            (1, 0) | (1, 1) => {}
            value => raise!("found an unknown version of the directory table {value:?}"),
        }
        let scripts = take(tape, base)?;
        let features: Offset16<feature::Records> = take(tape, base)?;
        let lookups = take(tape, base)?;
        // The feature variations are read given the tags of the features, which the features
        // they substitute are read given.
        let variations = if minor_version >= 1 {
            let tags = features
                .headers
                .iter()
                .map(|header| header.tag)
                .collect::<Vec<_>>();
            crate::graph::Read::read(tape, base, &tags[..])?
        } else {
            None
        };
        Ok(Self {
            major_version,
            minor_version,
            scripts,
            features,
            lookups,
            variations,
        })
    }
}

impl<U: crate::graph::Read<u16>> crate::value::Read for Table<U> {
    #[inline]
    fn read<T: crate::tape::Read>(tape: &mut T) -> Result<Self> {
        let base = tape.position()?;
        crate::graph::Read::read(tape, base, ())
    }
}

impl<U: crate::graph::Write> crate::graph::Write for Table<U> {
    fn write(&self, graph: &mut crate::graph::Graph, _: ()) -> Result<()> {
        // The feature variations are written given the tags of the features if the version
        // requires.
        graph.give(&self.major_version)?;
        graph.give(&self.minor_version)?;
        graph.put(&self.scripts)?;
        graph.put(&self.features)?;
        graph.put(&self.lookups)?;
        if self.minor_version >= 1 {
            let tags = self
                .features
                .headers
                .iter()
                .map(|header| header.tag)
                .collect::<Vec<_>>();
            graph.put_given(&self.variations, &tags[..])?;
        }
        Ok(())
    }
}

impl<U: crate::graph::Write> crate::value::Write for Table<U> {
    #[inline]
    fn write<T: crate::tape::Write>(&self, tape: &mut T) -> Result<()> {
        tape.give_bytes(&crate::graph::Write::to_bytes(self, ())?)
    }
}

// Read an offset to a list, which is required unless incomplete directories are to be ignored, in
// which case a null offset results in an empty list.
fn take<T, U>(tape: &mut U, base: u64) -> Result<Offset16<T>>
where
    T: crate::graph::Read + Default,
    U: crate::tape::Read,
{
    #[cfg(not(feature = "ignore-incomplete-directories"))]
    return crate::graph::Read::read(tape, base, ());
    #[cfg(feature = "ignore-incomplete-directories")]
    return Ok(
        <Option<Offset16<T>> as crate::graph::Read>::read(tape, base, ())?.unwrap_or_default(),
    );
}
