//! Layer paints.

table! {
    @read
    /// Layer-paint records.
    pub struct Records { // LayerList
        offset_count: u32, // numLayers
        #[count(offset_count)]
        offsets: Vec<u32>, // paintOffsets
    }
}
