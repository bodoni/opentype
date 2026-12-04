//! Feature variations.

use crate::Result;
use crate::layout::feature::{condition, substitution};

table! {
    @define
    /// A feature-variation record.
    pub Record { // FeatureVariationRecord
        condition_offset    (u32), // conditionSetOffset
        substitution_offset (u32), // featureTableSubstitutionOffset

        conditions    (condition::Records   ),
        substitutions (substitution::Records),
    }
}

impl<'l> crate::walue::Read<'l> for Record {
    type Parameter = (u64, &'l [truetype::Tag]);

    fn read<T: crate::tape::Read>(tape: &mut T, (position, tags): Self::Parameter) -> Result<Self> {
        let condition_offset = tape.take::<u32>()?;
        let substitution_offset = tape.take::<u32>()?;
        let (conditions, substitutions) = tape.stay(|tape| {
            tape.jump(position + condition_offset as u64)?;
            let conditions = tape.take()?;
            tape.jump(position + substitution_offset as u64)?;
            let substitutions = tape.take_given(tags)?;
            Ok((conditions, substitutions))
        })?;
        Ok(Self {
            condition_offset,
            substitution_offset,
            conditions,
            substitutions,
        })
    }
}
