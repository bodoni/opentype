use truetype::{q16, q32};

use crate::Result;

table! {
    @define
    /// An affine transformation.
    #[derive(Copy)]
    pub Affine { // Affine2x3, VarAffine2x3
        xx              (q32        ), // xx
        yx              (q32        ), // yx
        xy              (q32        ), // xy
        yy              (q32        ), // yy
        dx              (q32        ), // dx
        dy              (q32        ), // dy
        variation_index (Option<u32>), // varIndexBase
    }
}

table! {
    @define
    /// A color line.
    pub ColorLine { // ColorLine, VarColorLine
        extend     (Extend        ), // extend
        stop_count (u16           ), // numStops
        stops      (Vec<ColorStop>), // colorStops
    }
}

table! {
    @define
    /// A color stop.
    #[derive(Copy)]
    pub ColorStop { // ColorStop, VarColorStop
        position        (q16        ), // stopOffset
        palette_index   (u16        ), // paletteIndex
        alpha           (q16        ), // alpha
        variation_index (Option<u32>), // varIndexBase
    }
}

choices! {
    /// A composite mode.
    pub CompositeMode(u8) { // CompositeMode
        0 => Clear,
        1 => Source,
        2 => Destination,
        3 => SourceOver,
        4 => DestinationOver,
        5 => SourceIn,
        6 => DestinationIn,
        7 => SourceOut,
        8 => DestinationOut,
        9 => SourceAtop,
        10 => DestinationAtop,
        11 => Xor,
        12 => Plus,
        13 => Screen,
        14 => Overlay,
        15 => Darken,
        16 => Lighten,
        17 => ColorDodge,
        18 => ColorBurn,
        19 => HardLight,
        20 => SoftLight,
        21 => Difference,
        22 => Exclusion,
        23 => Multiply,
        24 => HSLHue,
        25 => HSLSaturation,
        26 => HSLColor,
        27 => HSLLuminosity,
        _ => Other,
    }
}

choices! {
    /// An extend mode.
    pub Extend(u8) { // Extend
        0 => Pad,
        1 => Repeat,
        2 => Reflect,
        _ => Other,
    }
}

impl crate::walue::Read<'static> for Affine {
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

impl crate::walue::Read<'static> for ColorLine {
    type Parameter = bool;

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

impl crate::walue::Read<'static> for ColorStop {
    type Parameter = bool;

    fn read<T: crate::tape::Read>(tape: &mut T, variable: bool) -> Result<Self> {
        Ok(Self {
            position: tape.take()?,
            palette_index: tape.take()?,
            alpha: tape.take()?,
            variation_index: if variable { Some(tape.take()?) } else { None },
        })
    }
}
