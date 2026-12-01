#[macro_use]
mod support;

use std::io::Cursor;

use opentype::tables::glyph_variations::GlyphVariations;
use opentype::tape::Read as TapeRead;
use opentype::value::{Read, Write};

use crate::support::Fixture;

#[test]
fn read() {
    let table: GlyphVariations = ok!(Read::read(&mut setup!(AdobeVFPrototypeTTF, "gvar")));
    assert_eq!(table.header.major_version, 1);
    assert_eq!(table.header.minor_version, 0);
    assert_eq!(table.header.axis_count, 2);
    assert_eq!(table.header.shared_tuple_count, 5);
    assert_eq!(table.header.glyph_count, 313);
    assert!(!table.header.flags.has_long_offsets());
    assert_eq!(table.shared_tuples.len(), 5);
    assert_eq!(table.shared_tuples[0].coordinates.len(), 2);
    assert_eq!(table.data.len(), 313);
    assert_eq!(
        table.data[..5]
            .iter()
            .map(|data| data.len())
            .collect::<Vec<_>>(),
        [124, 24, 228, 64, 144],
    );

    let table: GlyphVariations = ok!(Read::read(&mut setup!(KalniaGlaze, "gvar")));
    assert!(table.header.flags.has_long_offsets());
    assert_eq!(table.data.len(), 1138);
}

#[test]
fn write() {
    for fixture in [
        Fixture::AdobeVFPrototypeTTF,
        Fixture::Gingham,
        Fixture::KalniaGlaze,
    ] {
        let data = bytes(fixture);
        let table: GlyphVariations = ok!(Read::read(&mut Cursor::new(&data)));
        assert_eq!(ok!(table.to_bytes()), data);

        let mut other = table.clone();
        for data in other.data.iter_mut().skip(1).step_by(2) {
            data.clear();
        }
        let data = ok!(other.to_bytes());
        let other: GlyphVariations = ok!(Read::read(&mut Cursor::new(&data)));
        assert_eq!(other.header.axis_count, table.header.axis_count);
        assert_eq!(other.header.flags, table.header.flags);
        assert_eq!(other.data.len(), table.data.len());
        for (i, (data, original)) in other.data.iter().zip(table.data.iter()).enumerate() {
            if i % 2 == 0 {
                assert_eq!(data, original);
            } else {
                assert!(data.is_empty());
            }
        }
        assert_eq!(other.shared_tuples.len(), table.shared_tuples.len());
        for (tuple, original) in other.shared_tuples.iter().zip(table.shared_tuples.iter()) {
            assert_eq!(tuple.coordinates, original.coordinates);
        }
    }
}

fn bytes(fixture: Fixture) -> Vec<u8> {
    use opentype::File;
    use truetype::Tag;

    let mut tape = crate::support::setup(fixture, None);
    let file = ok!(File::read(&mut tape));
    let record = ok!(file[0]
        .offsets
        .records
        .iter()
        .find(|record| record.tag == Tag(*b"gvar")));
    ok!(tape.jump(record.offset as u64));
    ok!(tape.take_bytes(record.size as usize))
}
