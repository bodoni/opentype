//! Substitutions.

use bytewise::offset::Offset32;

use crate::layout::feature;

table! {
    @given |tags: &[truetype::Tag]|
    /// Substitutions.
    pub Records { // FeatureTableSubstitution
        major_version (u16        ) = { 1 },                  // majorVersion
        minor_version (u16        ) = { 0 },                  // minorVersion
        count         (u16        ),                          // substitutionCount
        records       (Vec<Record>) [count] @given |_| tags, // substitutions
    }
}

table! {
    @given |tags: &[truetype::Tag]|
    /// A substitution.
    pub Record { // FeatureTableSubstitutionRecord
        feature_index (u16                      ), // featureIndex
        feature       (Offset32<feature::Record>)  // alternateFeatureOffset
                      @given |this| match tags.get(this.feature_index as usize) {
                          Some(tag) => *tag,
                          _ => raise!("found a malformed feature substitution"),
                      },
    }
}
