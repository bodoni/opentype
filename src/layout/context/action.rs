//! Actions.

table! {
    /// A sequence-lookup record.
    #[derive(Copy)]
    pub struct Record { // SequenceLookupRecord
        position_index: u16, // sequenceIndex
        lookup_index: u16,   // lookupListIndex
    }
}
