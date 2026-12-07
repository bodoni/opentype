//! The layout directory.

use std::collections::BTreeSet;

use bytewise::error::Overflow;
use bytewise::offset::{Offset16, Offset32};
use truetype::glyph::{Mapping, Remap};

use crate::Result;
use crate::layout::correction::{self, Visit};
use crate::layout::feature::Variations;
use crate::layout::mapping::count;
use crate::layout::{feature, lookup, script};

/// A layout directory.
#[derive(Clone, Debug)]
pub enum Table<T> {
    /// Version 1.0.
    Version1_0(Version1_0<T>),
    /// Version 1.1.
    Version1_1(Version1_1<T>),
}

/// A layout directory of version 1.0.
#[derive(Clone, Debug)]
pub struct Version1_0<T> {
    pub major_version: u16,                    // majorVersion
    pub minor_version: u16,                    // minorVersion
    pub scripts: Offset16<script::Records>,    // scriptListOffset
    pub features: Offset16<feature::Records>,  // featureListOffset
    pub lookups: Offset16<lookup::Records<T>>, // lookupListOffset
}

/// A layout directory of version 1.1.
#[derive(Clone, Debug)]
pub struct Version1_1<T> {
    pub major_version: u16,                       // majorVersion
    pub minor_version: u16,                       // minorVersion
    pub scripts: Offset16<script::Records>,       // scriptListOffset
    pub features: Offset16<feature::Records>,     // featureListOffset
    pub lookups: Offset16<lookup::Records<T>>,    // lookupListOffset
    pub variations: Option<Offset32<Variations>>, // featureVariationsOffset
}

macro_rules! field(
    ($table:expr, $field:ident) => (
        match $table {
            Table::Version1_0(table) => &table.$field,
            Table::Version1_1(table) => &table.$field,
        }
    );
    (@mut $table:expr, $field:ident) => (
        match $table {
            Table::Version1_0(table) => &mut table.$field,
            Table::Version1_1(table) => &mut table.$field,
        }
    );
);

impl<T> Table<T> {
    /// Return the scripts.
    #[inline]
    pub fn scripts(&self) -> &script::Records {
        field!(self, scripts)
    }

    /// Return the scripts for modification.
    #[inline]
    pub fn scripts_mut(&mut self) -> &mut script::Records {
        field!(@mut self, scripts)
    }

    /// Return the features.
    #[inline]
    pub fn features(&self) -> &feature::Records {
        field!(self, features)
    }

    /// Return the features for modification.
    #[inline]
    pub fn features_mut(&mut self) -> &mut feature::Records {
        field!(@mut self, features)
    }

    /// Return the lookups.
    #[inline]
    pub fn lookups(&self) -> &lookup::Records<T> {
        field!(self, lookups)
    }

    /// Return the lookups for modification.
    #[inline]
    pub fn lookups_mut(&mut self) -> &mut lookup::Records<T> {
        field!(@mut self, lookups)
    }

    /// Return the feature variations, which are present as of version 1.1.
    #[inline]
    pub fn variations(&self) -> Option<&Variations> {
        match self {
            Self::Version1_0(_) => None,
            Self::Version1_1(table) => table.variations.as_deref(),
        }
    }
}

impl<T: lookup::Type> Table<T> {
    /// Return the indices of the lookups that might be applied given feature tags.
    ///
    /// The lookups are those of the features with the given tags in any script and language,
    /// those of the required features, those referred to by no feature, which might be used via
    /// feature variations, and those referred to by any of these lookups, recursively.
    pub fn lookup_indices(&self, tags: &BTreeSet<truetype::Tag>) -> BTreeSet<u16> {
        let count = self.lookups().records.len();
        let mut required = BTreeSet::new();
        for header in self.scripts().headers.iter() {
            let record = &header.record;
            for language in record
                .default_language
                .iter()
                .map(|language| &**language)
                .chain(record.language_headers.iter().map(|header| &*header.record))
            {
                if language.required_feature_index != 0xffff {
                    required.insert(language.required_feature_index as usize);
                }
            }
        }
        let mut referred = BTreeSet::new();
        let mut values = BTreeSet::new();
        for (index, header) in self.features().headers.iter().enumerate() {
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
            if let Some(record) = self.lookups().records.get(index as usize) {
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

impl<T: Visit> Visit for Table<T> {
    fn visit(&mut self, function: &mut dyn FnMut(&mut correction::Record)) {
        for record in self.lookups_mut().records.iter_mut() {
            record.tables.visit(function);
        }
    }
}

impl<T: Remap> Remap for Table<T> {
    fn remap(&mut self, mapping: &Mapping) -> bool {
        // Subtables are dropped when nothing remains, whereas lookups stay, even if empty, so that
        // their indices stay too.
        for record in self.lookups_mut().records.iter_mut() {
            record.tables.retain_mut(|table| table.remap(mapping));
            record.table_count = count(record.tables.len());
        }
        true
    }
}

impl<U: crate::graph::Read<u16>> crate::graph::Read for Table<U> {
    fn read<T: crate::tape::Read>(tape: &mut T, base: u64, _: ()) -> Result<Self> {
        let major_version = tape.take()?;
        let minor_version = tape.take()?;
        let scripts = take(tape, base)?;
        let features: Offset16<feature::Records> = take(tape, base)?;
        let lookups = take(tape, base)?;
        Ok(match (major_version, minor_version) {
            (1, 0) => Self::Version1_0(Version1_0 {
                major_version,
                minor_version,
                scripts,
                features,
                lookups,
            }),
            (1, 1) => {
                // The feature variations are read given the tags of the features, which the
                // features they substitute are read given.
                let variations = crate::graph::Read::read(tape, base, &tags(&features)[..])?;
                Self::Version1_1(Version1_1 {
                    major_version,
                    minor_version,
                    scripts,
                    features,
                    lookups,
                    variations,
                })
            }
            value => raise!("found an unknown version of the directory table {value:?}"),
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
        match self {
            Self::Version1_0(table) => {
                graph.give(&table.major_version)?;
                graph.give(&table.minor_version)?;
                graph.put(&table.scripts)?;
                graph.put(&table.features)?;
                graph.put(&table.lookups)
            }
            Self::Version1_1(table) => {
                // The feature variations are written given the tags of the features.
                graph.give(&table.major_version)?;
                graph.give(&table.minor_version)?;
                graph.put(&table.scripts)?;
                graph.put(&table.features)?;
                graph.put(&table.lookups)?;
                graph.put_given(&table.variations, &tags(&table.features)[..])
            }
        }
    }
}

impl<U> crate::value::Write for Table<U>
where
    U: crate::graph::Write + lookup::Type + Clone,
{
    fn write<T: crate::tape::Write>(&self, tape: &mut T) -> Result<()> {
        // Lookups are turned into extensions when offsets do not fit otherwise, starting from the
        // last ones, which are placed the farthest, with their number doubled each time.
        let count = self.lookups().records.len();
        let mut promoted = 0;
        loop {
            let result = if promoted == 0 {
                crate::graph::Write::to_bytes(self, ())
            } else {
                let mut table = self.clone();
                table.lookups_mut().promote(promoted);
                crate::graph::Write::to_bytes(&table, ())
            };
            match result {
                Ok(data) => return tape.give_bytes(&data),
                Err(error) if promoted < count && Overflow::find(&error).is_some() => {
                    promoted = (2 * promoted).clamp(1, count);
                }
                Err(error) => return Err(error),
            }
        }
    }
}

fn tags(features: &feature::Records) -> Vec<truetype::Tag> {
    features.headers.iter().map(|header| header.tag).collect()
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
