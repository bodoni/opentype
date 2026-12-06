//! Affine transformations.

use truetype::q32;

use crate::Result;

table! {
    @define
    /// An affine-transformation record.
    #[derive(Copy)]
    pub struct Record { // Affine2x3, VarAffine2x3
        xx: q32,                      // xx
        yx: q32,                      // yx
        xy: q32,                      // xy
        yy: q32,                      // yy
        dx: q32,                      // dx
        dy: q32,                      // dy
        variation_index: Option<u32>, // varIndexBase
    }
}

impl crate::walue::Read<'static> for Record {
    type Parameter = bool;

    fn read<T: crate::tape::Read>(tape: &mut T, variable: bool) -> Result<Self> {
        Ok(Self {
            xx: tape.take()?,
            yx: tape.take()?,
            xy: tape.take()?,
            yy: tape.take()?,
            dx: tape.take()?,
            dy: tape.take()?,
            variation_index: if variable { Some(tape.take()?) } else { None },
        })
    }
}

impl crate::value::Write for Record {
    fn write<T: crate::tape::Write>(&self, tape: &mut T) -> Result<()> {
        tape.give(&self.xx)?;
        tape.give(&self.yx)?;
        tape.give(&self.xy)?;
        tape.give(&self.yy)?;
        tape.give(&self.dx)?;
        tape.give(&self.dy)?;
        if let Some(value) = self.variation_index {
            tape.give(&value)?;
        }
        Ok(())
    }
}
