//! Actions.

table! {
    @write
    /// A sequence-lookup record.
    #[derive(Copy)]
    pub Record { // SequenceLookupRecord
        position_index (u16), // sequenceIndex
        lookup_index   (u16), // lookupListIndex
    }
}
