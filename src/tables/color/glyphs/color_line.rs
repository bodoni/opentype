//! Color lines.

use truetype::q16;

use crate::Result;

table! {
    @define
    /// A color-line record.
    pub struct Record { // ColorLine, VarColorLine
        extend: Extend,   // extend
        stop_count: u16,  // numStops
        stops: Vec<Stop>, // colorStops
    }
}

table! {
    @define
    /// A stop of a color line.
    #[derive(Copy)]
    pub struct Stop { // ColorStop, VarColorStop
        position: q16,                // stopOffset
        palette_index: u16,           // paletteIndex
        alpha: q16,                   // alpha
        variation_index: Option<u32>, // varIndexBase
    }
}

choices! {
    /// An extend mode of a color line.
    pub enum Extend(u8) { // Extend
        0 => Pad,
        1 => Repeat,
        2 => Reflect,
        _ => Other,
    }
}

impl crate::walue::Read<bool> for Record {
    fn read<T: crate::tape::Read>(tape: &mut T, variable: bool) -> Result<Self> {
        let extend = tape.take()?;
        let stop_count = tape.take::<u16>()?;
        let stops = (0..stop_count)
            .map(|_| tape.take_given(variable))
            .collect::<Result<_>>()?;
        Ok(Self {
            extend,
            stop_count,
            stops,
        })
    }
}

impl crate::value::Write for Record {
    fn write<T: crate::tape::Write>(&self, tape: &mut T) -> Result<()> {
        // The count is computed.
        tape.give(&self.extend)?;
        match u16::try_from(self.stops.len()) {
            Ok(count) => tape.give(&count)?,
            _ => raise!("found too many color stops"),
        }
        for stop in self.stops.iter() {
            tape.give(&stop.position)?;
            tape.give(&stop.palette_index)?;
            tape.give(&stop.alpha)?;
            if let Some(value) = stop.variation_index {
                tape.give(&value)?;
            }
        }
        Ok(())
    }
}

impl crate::walue::Read<bool> for Stop {
    fn read<T: crate::tape::Read>(tape: &mut T, variable: bool) -> Result<Self> {
        Ok(Self {
            position: tape.take()?,
            palette_index: tape.take()?,
            alpha: tape.take()?,
            variation_index: if variable { Some(tape.take()?) } else { None },
        })
    }
}
