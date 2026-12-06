use truetype::glyph::Mapping;

// Remap a coverage together with the values aligned with it, dropping the values of dropped
// glyphs and those for which the given function returns false, which is called on each value of
// a kept glyph and can remap the value.
pub(crate) fn aligned<T, F>(
    coverage: &mut crate::layout::coverage::Record,
    values: &mut Vec<T>,
    mapping: &Mapping,
    mut keep: F,
) where
    F: FnMut(&mut T) -> bool,
{
    let indices = coverage.remap_indices(mapping);
    retain(values, &indices);
    let mut glyph_ids = coverage
        .iter()
        .map(|(glyph_id, _)| glyph_id)
        .collect::<Vec<_>>()
        .into_iter();
    let mut kept = Vec::with_capacity(values.len());
    values.retain_mut(|value| {
        let glyph_id = glyph_ids.next();
        let keep = keep(value);
        if keep {
            kept.extend(glyph_id);
        }
        keep
    });
    *coverage = crate::layout::coverage::Record::from_glyph_ids(&kept);
}

// Convert a count, which cannot overflow when values are dropped.
#[inline]
pub(crate) fn count<T: TryFrom<usize> + Default>(value: usize) -> T {
    T::try_from(value).unwrap_or_default()
}

// Keep the values at the given indices, which are increasing, as with the data aligned with a
// coverage.
pub(crate) fn retain<T>(values: &mut Vec<T>, indices: &[usize]) {
    let mut indices = indices.iter().copied().peekable();
    let mut index = 0;
    values.retain(|_| {
        let keep = indices.peek() == Some(&index);
        if keep {
            indices.next();
        }
        index += 1;
        keep
    });
}

#[cfg(test)]
mod tests {
    use super::retain;

    #[test]
    fn retain_indices() {
        let mut values = vec![10, 11, 12, 13, 14];
        retain(&mut values, &[0, 2, 3]);
        assert_eq!(values, [10, 12, 13]);
    }
}
