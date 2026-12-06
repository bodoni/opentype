//! Values.

use bytewise::offset::Offset16;

use crate::layout::correction::{self, Visit};

table! {
    #[given(flags: Flags)]
    /// A value record.
    pub struct Record { // ValueRecord
        #[if(|_| flags.has_x_placement())]
        x_placement: i16,                                             // xPlacement
        #[if(|_| flags.has_y_placement())]
        y_placement: i16,                                             // yPlacement
        #[if(|_| flags.has_x_advance())]
        x_advance: i16,                                               // xAdvance
        #[if(|_| flags.has_y_advance())]
        y_advance: i16,                                               // yAdvance
        #[if(|_| flags.has_x_placement_correction())]
        x_placement_correction: Option<Offset16<correction::Record>>, // xPlaDeviceOffset
        #[if(|_| flags.has_y_placement_correction())]
        y_placement_correction: Option<Offset16<correction::Record>>, // yPlaDeviceOffset
        #[if(|_| flags.has_x_advance_correction())]
        x_advance_correction: Option<Offset16<correction::Record>>,   // xAdvDeviceOffset
        #[if(|_| flags.has_y_advance_correction())]
        y_advance_correction: Option<Offset16<correction::Record>>,   // yAdvDeviceOffset
    }
}

flags! {
    /// Value-record flags.
    pub struct Flags(u16) { // ValueFormat
        0b0000_0000_0000_0001 => has_x_placement,
        0b0000_0000_0000_0010 => has_y_placement,
        0b0000_0000_0000_0100 => has_x_advance,
        0b0000_0000_0000_1000 => has_y_advance,
        0b0000_0000_0001_0000 => has_x_placement_correction,
        0b0000_0000_0010_0000 => has_y_placement_correction,
        0b0000_0000_0100_0000 => has_x_advance_correction,
        0b0000_0000_1000_0000 => has_y_advance_correction,
        0b1111_1111_0000_0000 => is_invalid,
    }
}

impl Visit for Record {
    fn visit(&mut self, function: &mut dyn FnMut(&mut correction::Record)) {
        self.x_placement_correction.visit(function);
        self.y_placement_correction.visit(function);
        self.x_advance_correction.visit(function);
        self.y_advance_correction.visit(function);
    }
}
