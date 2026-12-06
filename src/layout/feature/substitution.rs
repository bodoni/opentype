//! Substitutions.

use bytewise::offset::Offset32;

use crate::layout::feature;

table! {
    #[given(tags: &[truetype::Tag])]
    /// Substitutions.
    pub struct Records { // FeatureTableSubstitution
        major_version: u16 = 1, // majorVersion
        minor_version: u16 = 0, // minorVersion
        record_count: u16,      // substitutionCount
        #[count(record_count)]
        #[given(|_| tags)]
        records: Vec<Record>,   // substitutions
    }
}

table! {
    #[given(tags: &[truetype::Tag])]
    /// A substitution.
    pub struct Record { // FeatureTableSubstitutionRecord
        feature_index: u16,                 // featureIndex
        #[given(|this| match tags.get(this.feature_index as usize) {
            Some(tag) => *tag,
            _ => raise!("found a malformed feature substitution"),
        })]
        feature: Offset32<feature::Record>, // alternateFeatureOffset
    }
}
