//! Feature variations.

use bytewise::offset::Offset32;

use crate::layout::feature::{condition, substitution};

table! {
    @given |tags: &[truetype::Tag]|
    /// A feature-variation record.
    pub Record { // FeatureVariationRecord
        conditions    (Offset32<condition::Records>   ), // conditionSetOffset
        substitutions (Offset32<substitution::Records>)  // featureTableSubstitutionOffset
                      @given |_| tags,
    }
}
