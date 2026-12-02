//! The pairs.

use truetype::GlyphID;

use crate::Result;
use crate::tables::glyph_positioning::value;

table! {
    @define
    /// A pair record in format 1.
    pub Record1 { // PairValueRecord
        glyph2_id (GlyphID              ), // secondGlyph
        value1    (Option<value::Record>), // valueRecord1
        value2    (Option<value::Record>), // valueRecord2
    }
}

table! {
    @define
    /// Pair records in format 1.
    pub Records1 { // PairSet
        count   (u16         ), // pairValueCount
        records (Vec<Record1>), // pairValueRecords
    }
}

table! {
    @define
    /// A pair record in format 2.
    pub Record2 { // Class2Record
        value1 (Option<value::Record>), // valueRecord1
        value2 (Option<value::Record>), // valueRecord2
    }
}

table! {
    @define
    /// Pair records in format 2.
    pub Records2 { // Class1Record
        records (Vec<Record2>), // class2Records
    }
}

impl crate::walue::Read<'static> for Record1 {
    type Parameter = (u64, value::Flags, value::Flags);

    fn read<T: crate::tape::Read>(
        tape: &mut T,
        (position, value1_flags, value2_flags): Self::Parameter,
    ) -> Result<Self> {
        Ok(Self {
            glyph2_id: tape.take()?,
            value1: if value1_flags.0 > 0 {
                Some(tape.take_given((position, value1_flags))?)
            } else {
                None
            },
            value2: if value2_flags.0 > 0 {
                Some(tape.take_given((position, value2_flags))?)
            } else {
                None
            },
        })
    }
}

impl crate::walue::Read<'static> for Records1 {
    type Parameter = (value::Flags, value::Flags);

    fn read<T: crate::tape::Read>(
        tape: &mut T,
        (value1_flags, value2_flags): Self::Parameter,
    ) -> Result<Self> {
        let position = tape.position()?;
        let count = tape.take()?;
        let records = (0..count)
            .map(|_| tape.take_given((position, value1_flags, value2_flags)))
            .collect::<Result<Vec<_>>>()?;
        Ok(Self { count, records })
    }
}

impl crate::walue::Read<'static> for Record2 {
    type Parameter = (u64, value::Flags, value::Flags);

    fn read<T: crate::tape::Read>(
        tape: &mut T,
        (position, value1_flags, value2_flags): Self::Parameter,
    ) -> Result<Self> {
        Ok(Self {
            value1: if value1_flags.0 > 0 {
                Some(tape.take_given((position, value1_flags))?)
            } else {
                None
            },
            value2: if value2_flags.0 > 0 {
                Some(tape.take_given((position, value2_flags))?)
            } else {
                None
            },
        })
    }
}

impl crate::walue::Read<'static> for Records2 {
    type Parameter = (u64, u16, value::Flags, value::Flags);

    fn read<T: crate::tape::Read>(
        tape: &mut T,
        (position, class2_count, value1_flags, value2_flags): Self::Parameter,
    ) -> Result<Self> {
        let records = (0..class2_count)
            .map(|_| tape.take_given((position, value1_flags, value2_flags)))
            .collect::<Result<Vec<_>>>()?;
        Ok(Self { records })
    }
}
