//! Colors.

table! {
    @read
    /// A color record.
    #[derive(Copy)]
    pub struct Record { // ColorRecord
        blue: u8,  // blue
        green: u8, // green
        red: u8,   // red
        alpha: u8, // alpha
    }
}
