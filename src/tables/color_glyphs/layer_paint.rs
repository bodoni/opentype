//! Layer paints.

table! {
    @read
    /// Layer-paint records.
    pub struct Records { // LayerList
        count: u32, // numLayers

        offsets: Vec<u32> |this, tape| { // paintOffsets
            (0..this.count).map(|_| tape.take()).collect()
        },
    }
}
