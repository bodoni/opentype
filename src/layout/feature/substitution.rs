//! Substitutions.

use crate::Result;
use crate::layout::feature;

table! {
    @define
    /// Substitutions.
    pub Records { // FeatureTableSubstitution
        major_version (u16        ), // majorVersion
        minor_version (u16        ), // minorVersion
        count         (u16        ), // substitutionCount
        records       (Vec<Record>), // substitutions
    }
}

table! {
    @define
    /// A substitution.
    pub Record { // FeatureTableSubstitutionRecord
        feature_index  (u16), // featureIndex
        feature_offset (u32), // alternateFeatureOffset

        feature (feature::Record),
    }
}

impl<'l> crate::walue::Read<'l> for Records {
    type Parameter = &'l [truetype::Tag];

    fn read<T: crate::tape::Read>(tape: &mut T, tags: &'l [truetype::Tag]) -> Result<Self> {
        let position = tape.position()?;
        let major_version = tape.take()?;
        let minor_version = tape.take()?;
        if (major_version, minor_version) != (1, 0) {
            raise!(
                "found an unknown version of the feature substitutions ({major_version}.{minor_version})"
            );
        }
        let count = tape.take::<u16>()?;
        let mut records = Vec::with_capacity(count as usize);
        for _ in 0..count {
            let feature_index = tape.take::<u16>()?;
            let feature_offset = tape.take::<u32>()?;
            let tag = match tags.get(feature_index as usize) {
                Some(tag) => *tag,
                _ => raise!("found a malformed feature substitution"),
            };
            let feature = tape.stay(|tape| {
                tape.jump(position + feature_offset as u64)?;
                tape.take_given(tag)
            })?;
            records.push(Record {
                feature_index,
                feature_offset,
                feature,
            });
        }
        Ok(Self {
            major_version,
            minor_version,
            count,
            records,
        })
    }
}

impl crate::value::Write for Records {
    fn write<T: crate::tape::Write>(&self, tape: &mut T) -> Result<()> {
        // The count and the offsets are computed, and the features follow the records.
        let features = self
            .records
            .iter()
            .map(|record| crate::value::Write::to_bytes(&record.feature))
            .collect::<Result<Vec<_>>>()?;
        let (offsets, features) = crate::offset::arrange(6 + 6 * features.len(), features);
        tape.give(&self.major_version)?;
        tape.give(&self.minor_version)?;
        tape.give(&crate::offset::narrow(offsets.len())?)?;
        for (record, offset) in self.records.iter().zip(offsets) {
            tape.give(&record.feature_index)?;
            tape.give(&crate::offset::widen(offset)?)?;
        }
        for feature in features {
            tape.give_bytes(&feature)?;
        }
        Ok(())
    }
}
