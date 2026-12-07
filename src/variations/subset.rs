use std::collections::{BTreeMap, BTreeSet};

use crate::layout::subset::count;
use crate::variations::item::{NO_VARIATION, Store};

impl Store {
    /// Keep only the delta sets with the given outer and inner indices, and return a mapping from
    /// their original indices to the new ones.
    ///
    /// Records left with no delta sets are dropped. The index referring to no variation maps to
    /// itself.
    pub fn prune(&mut self, indices: &BTreeSet<(u16, u16)>) -> BTreeMap<(u16, u16), (u16, u16)> {
        let mut mapping = BTreeMap::from([(NO_VARIATION, NO_VARIATION)]);
        let mut records = Vec::with_capacity(self.records.len());
        for (outer, mut record) in std::mem::take(&mut self.records).into_iter().enumerate() {
            let size = record.size();
            let mut deltas = vec![];
            let mut inner_count = 0;
            for (outer, inner) in indices.range((outer as u16, 0)..=(outer as u16, u16::MAX)) {
                let start = *inner as usize * size;
                let Some(value) = record.deltas.get(start..start + size) else {
                    continue;
                };
                deltas.extend_from_slice(value);
                mapping.insert((*outer, *inner), (records.len() as u16, inner_count));
                inner_count += 1;
            }
            if inner_count > 0 {
                record.item_count = inner_count;
                record.deltas = deltas;
                records.push(record);
            }
        }
        self.record_count = count(records.len());
        self.records = records;
        mapping
    }
}
