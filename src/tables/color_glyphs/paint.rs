//! The paints.

use truetype::{GlyphID, q16, u24};

use crate::Result;
use crate::tables::color_glyphs::{affine, color_line, composite};

macro_rules! variation(
    ($this:ident, $tape:ident, $format:literal) => (
        if $this.format == $format {
            Ok(Some($tape.take()?))
        } else {
            Ok(None)
        }
    );
);

/// A paint of a color glyph.
#[derive(Clone, Debug)]
pub enum Record {
    LayerReference(LayerReference),
    Solid(Solid),
    LinearGradient(LinearGradient),
    RadialGradient(RadialGradient),
    SweepGradient(SweepGradient),
    Glyph(Glyph),
    GlyphReference(GlyphReference),
    Transform(Transform),
    Translate(Translate),
    Scale(Scale),
    ScaleAroundCenter(ScaleAroundCenter),
    ScaleUniform(ScaleUniform),
    ScaleUniformAroundCenter(ScaleUniformAroundCenter),
    Rotate(Rotate),
    RotateAroundCenter(RotateAroundCenter),
    Skew(Skew),
    SkewAroundCenter(SkewAroundCenter),
    Composite(Composite),
}

table! {
    /// A paint referring to layer paints.
    #[derive(Copy)]
    pub LayerReference { // PaintColrLayers
        format      (u8 ) = { 1 }, // format
        layer_count (u8 ), // numLayers
        layer_index (u32), // firstLayerIndex
    }
}

table! {
    /// A paint with a solid color.
    #[derive(Copy)]
    pub Solid { // PaintSolid, PaintVarSolid
        format        (u8 ), // format
        palette_index (u16), // paletteIndex
        alpha         (q16), // alpha

        variation_index (Option<u32>) |this, tape| { // varIndexBase
            variation!(this, tape, 3)
        },
    }
}

table! {
    @position
    /// A paint with a linear gradient.
    pub LinearGradient { // PaintLinearGradient, PaintVarLinearGradient
        format            (u8 ), // format
        color_line_offset (u24), // colorLineOffset
        x0                (i16), // x0
        y0                (i16), // y0
        x1                (i16), // x1
        y1                (i16), // y1
        x2                (i16), // x2
        y2                (i16), // y2

        variation_index (Option<u32>) |this, tape, _| { // varIndexBase
            variation!(this, tape, 5)
        },

        color_line (color_line::Record) |this, tape, position| {
            jump_take_given!(tape, position, this.color_line_offset.0, this.format == 5)
        },
    }
}

table! {
    @position
    /// A paint with a radial gradient.
    pub RadialGradient { // PaintRadialGradient, PaintVarRadialGradient
        format            (u8 ), // format
        color_line_offset (u24), // colorLineOffset
        x0                (i16), // x0
        y0                (i16), // y0
        radius0           (u16), // radius0
        x1                (i16), // x1
        y1                (i16), // y1
        radius1           (u16), // radius1

        variation_index (Option<u32>) |this, tape, _| { // varIndexBase
            variation!(this, tape, 7)
        },

        color_line (color_line::Record) |this, tape, position| {
            jump_take_given!(tape, position, this.color_line_offset.0, this.format == 7)
        },
    }
}

table! {
    @position
    /// A paint with a sweep gradient.
    pub SweepGradient { // PaintSweepGradient, PaintVarSweepGradient
        format            (u8 ), // format
        color_line_offset (u24), // colorLineOffset
        center_x          (i16), // centerX
        center_y          (i16), // centerY
        start_angle       (q16), // startAngle
        end_angle         (q16), // endAngle

        variation_index (Option<u32>) |this, tape, _| { // varIndexBase
            variation!(this, tape, 9)
        },

        color_line (color_line::Record) |this, tape, position| {
            jump_take_given!(tape, position, this.color_line_offset.0, this.format == 9)
        },
    }
}

table! {
    /// A paint filling a glyph with another paint.
    #[derive(Copy)]
    pub Glyph { // PaintGlyph
        format       (u8     ) = { 10 }, // format
        paint_offset (u24    ), // paintOffset
        glyph_id     (GlyphID), // glyphID
    }
}

table! {
    /// A paint referring to a glyph paint.
    #[derive(Copy)]
    pub GlyphReference { // PaintColrGlyph
        format   (u8     ) = { 11 }, // format
        glyph_id (GlyphID), // glyphID
    }
}

table! {
    @position
    /// A paint applying an affine transformation.
    #[derive(Copy)]
    pub Transform { // PaintTransform, PaintVarTransform
        format           (u8 ), // format
        paint_offset     (u24), // paintOffset
        transform_offset (u24), // transformOffset

        transform (affine::Record) |this, tape, position| {
            jump_take_given!(tape, position, this.transform_offset.0, this.format == 13)
        },
    }
}

table! {
    /// A paint applying a translation.
    #[derive(Copy)]
    pub Translate { // PaintTranslate, PaintVarTranslate
        format       (u8 ), // format
        paint_offset (u24), // paintOffset
        dx           (i16), // dx
        dy           (i16), // dy

        variation_index (Option<u32>) |this, tape| { // varIndexBase
            variation!(this, tape, 15)
        },
    }
}

table! {
    /// A paint applying a scaling.
    #[derive(Copy)]
    pub Scale { // PaintScale, PaintVarScale
        format       (u8 ), // format
        paint_offset (u24), // paintOffset
        scale_x      (q16), // scaleX
        scale_y      (q16), // scaleY

        variation_index (Option<u32>) |this, tape| { // varIndexBase
            variation!(this, tape, 17)
        },
    }
}

table! {
    /// A paint applying a scaling around a center.
    #[derive(Copy)]
    pub ScaleAroundCenter { // PaintScaleAroundCenter, PaintVarScaleAroundCenter
        format       (u8 ), // format
        paint_offset (u24), // paintOffset
        scale_x      (q16), // scaleX
        scale_y      (q16), // scaleY
        center_x     (i16), // centerX
        center_y     (i16), // centerY

        variation_index (Option<u32>) |this, tape| { // varIndexBase
            variation!(this, tape, 19)
        },
    }
}

table! {
    /// A paint applying a uniform scaling.
    #[derive(Copy)]
    pub ScaleUniform { // PaintScaleUniform, PaintVarScaleUniform
        format       (u8 ), // format
        paint_offset (u24), // paintOffset
        scale        (q16), // scale

        variation_index (Option<u32>) |this, tape| { // varIndexBase
            variation!(this, tape, 21)
        },
    }
}

table! {
    /// A paint applying a uniform scaling around a center.
    #[derive(Copy)]
    pub ScaleUniformAroundCenter { // PaintScaleUniformAroundCenter, PaintVarScaleUniformAroundCenter
        format       (u8 ), // format
        paint_offset (u24), // paintOffset
        scale        (q16), // scale
        center_x     (i16), // centerX
        center_y     (i16), // centerY

        variation_index (Option<u32>) |this, tape| { // varIndexBase
            variation!(this, tape, 23)
        },
    }
}

table! {
    /// A paint applying a rotation.
    #[derive(Copy)]
    pub Rotate { // PaintRotate, PaintVarRotate
        format       (u8 ), // format
        paint_offset (u24), // paintOffset
        angle        (q16), // angle

        variation_index (Option<u32>) |this, tape| { // varIndexBase
            variation!(this, tape, 25)
        },
    }
}

table! {
    /// A paint applying a rotation around a center.
    #[derive(Copy)]
    pub RotateAroundCenter { // PaintRotateAroundCenter, PaintVarRotateAroundCenter
        format       (u8 ), // format
        paint_offset (u24), // paintOffset
        angle        (q16), // angle
        center_x     (i16), // centerX
        center_y     (i16), // centerY

        variation_index (Option<u32>) |this, tape| { // varIndexBase
            variation!(this, tape, 27)
        },
    }
}

table! {
    /// A paint applying a skew.
    #[derive(Copy)]
    pub Skew { // PaintSkew, PaintVarSkew
        format       (u8 ), // format
        paint_offset (u24), // paintOffset
        angle_x      (q16), // xSkewAngle
        angle_y      (q16), // ySkewAngle

        variation_index (Option<u32>) |this, tape| { // varIndexBase
            variation!(this, tape, 29)
        },
    }
}

table! {
    /// A paint applying a skew around a center.
    #[derive(Copy)]
    pub SkewAroundCenter { // PaintSkewAroundCenter, PaintVarSkewAroundCenter
        format       (u8 ), // format
        paint_offset (u24), // paintOffset
        angle_x      (q16), // xSkewAngle
        angle_y      (q16), // ySkewAngle
        center_x     (i16), // centerX
        center_y     (i16), // centerY

        variation_index (Option<u32>) |this, tape| { // varIndexBase
            variation!(this, tape, 31)
        },
    }
}

table! {
    /// A paint compositing two other paints.
    #[derive(Copy)]
    pub Composite { // PaintComposite
        format                (u8             ) = { 32 }, // format
        source_paint_offset   (u24            ), // sourcePaintOffset
        mode                  (composite::Mode), // compositeMode
        backdrop_paint_offset (u24            ), // backdropPaintOffset
    }
}

impl Record {
    /// Return the offsets of the nested paints relative to this one.
    pub(crate) fn paint_offsets(&self) -> [Option<u32>; 2] {
        match self {
            Self::LayerReference(_)
            | Self::Solid(_)
            | Self::LinearGradient(_)
            | Self::RadialGradient(_)
            | Self::SweepGradient(_)
            | Self::GlyphReference(_) => [None, None],
            Self::Glyph(value) => [Some(value.paint_offset.into()), None],
            Self::Transform(value) => [Some(value.paint_offset.into()), None],
            Self::Translate(value) => [Some(value.paint_offset.into()), None],
            Self::Scale(value) => [Some(value.paint_offset.into()), None],
            Self::ScaleAroundCenter(value) => [Some(value.paint_offset.into()), None],
            Self::ScaleUniform(value) => [Some(value.paint_offset.into()), None],
            Self::ScaleUniformAroundCenter(value) => [Some(value.paint_offset.into()), None],
            Self::Rotate(value) => [Some(value.paint_offset.into()), None],
            Self::RotateAroundCenter(value) => [Some(value.paint_offset.into()), None],
            Self::Skew(value) => [Some(value.paint_offset.into()), None],
            Self::SkewAroundCenter(value) => [Some(value.paint_offset.into()), None],
            Self::Composite(value) => [
                Some(value.source_paint_offset.into()),
                Some(value.backdrop_paint_offset.into()),
            ],
        }
    }
}

impl crate::value::Read for Record {
    fn read<T: crate::tape::Read>(tape: &mut T) -> Result<Self> {
        Ok(match tape.peek::<u8>()? {
            1 => Self::LayerReference(tape.take()?),
            2 | 3 => Self::Solid(tape.take()?),
            4 | 5 => Self::LinearGradient(tape.take()?),
            6 | 7 => Self::RadialGradient(tape.take()?),
            8 | 9 => Self::SweepGradient(tape.take()?),
            10 => Self::Glyph(tape.take()?),
            11 => Self::GlyphReference(tape.take()?),
            12 | 13 => Self::Transform(tape.take()?),
            14 | 15 => Self::Translate(tape.take()?),
            16 | 17 => Self::Scale(tape.take()?),
            18 | 19 => Self::ScaleAroundCenter(tape.take()?),
            20 | 21 => Self::ScaleUniform(tape.take()?),
            22 | 23 => Self::ScaleUniformAroundCenter(tape.take()?),
            24 | 25 => Self::Rotate(tape.take()?),
            26 | 27 => Self::RotateAroundCenter(tape.take()?),
            28 | 29 => Self::Skew(tape.take()?),
            30 | 31 => Self::SkewAroundCenter(tape.take()?),
            32 => Self::Composite(tape.take()?),
            value => raise!("found an unknown format of the paint ({value})"),
        })
    }
}
