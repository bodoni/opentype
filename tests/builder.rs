#[macro_use]
mod support;

use std::io::Cursor;

use opentype::truetype::Tag;
use opentype::truetype::tables::{FontHeader, Names};
use opentype::{Builder, File};

#[test]
fn read() {
    let mut tape = setup!(OpenSans);
    let file = ok!(File::read(&mut tape));
    let builder = ok!(Builder::read(&mut setup!(OpenSans)));
    assert_eq!(builder.version, Tag::from(file[0].offsets.version));
    assert_eq!(
        builder
            .tables
            .iter()
            .map(|(tag, _)| *tag)
            .collect::<Vec<_>>(),
        file[0]
            .offsets
            .records
            .iter()
            .map(|record| record.tag)
            .collect::<Vec<_>>(),
    );
    for (record, (_, data)) in file[0].offsets.records.iter().zip(builder.tables.iter()) {
        assert_eq!(data.len(), record.size as usize);
    }

    // A table is the same whichever way it is read.
    let font_header = ok!(ok!(file[0].take::<_, FontHeader>(&mut tape)));
    let other = ok!(ok!(builder.take::<FontHeader>()));
    assert_eq!(font_header.units_per_em, other.units_per_em);
    assert_eq!(font_header.checksum_adjustment, other.checksum_adjustment);
    assert!(builder.get(b"CFF ").is_none());
}

#[test]
#[cfg_attr(not(feature = "ignore-invalid-checksums"), should_panic)]
fn read_corrupted() {
    ok!(Builder::read(&mut setup!(KaushanScript)));
}

#[test]
fn build() {
    for mut tape in [
        setup!(AdobeVFPrototypeCFF),
        setup!(AdobeVFPrototypeTTF),
        setup!(CrimsonText),
        setup!(OpenSans),
        setup!(SourceSerifPro),
    ] {
        let builder = ok!(Builder::read(&mut tape));
        let mut tape = Cursor::new(vec![]);
        ok!(builder.build(&mut tape));
        // The checksums are verified when reading. The one of the font, which is in the font
        // header, depends on where the builder are.
        tape.set_position(0);
        let other = ok!(Builder::read(&mut tape));
        assert_eq!(other.version, builder.version);
        assert_eq!(other.tables.len(), builder.tables.len());
        for ((tag, one), (_, other)) in builder.tables.iter().zip(other.tables.iter()) {
            if tag == b"head" {
                assert!(one[..8] == other[..8] && one[12..] == other[12..]);
            } else {
                assert!(one == other);
            }
        }
    }
}

#[test]
fn update() {
    let mut builder = ok!(Builder::read(&mut setup!(SourceSerifPro)));
    let count = builder.tables.len();

    // A table is replaced in place.
    let names = ok!(ok!(builder.take::<Names>()));
    let records = names
        .iter()
        .map(|(id, value)| (id, ok!(value).to_uppercase()))
        .collect::<Vec<_>>();
    let language_tags = names.language_tags().map(Option::unwrap);
    let names = ok!(Names::from_records(
        records.clone(),
        language_tags,
        &mut Default::default(),
    ));
    let position = ok!(builder.tables.iter().position(|(tag, _)| tag == b"name"));
    ok!(builder.set(&names));
    assert_eq!(builder.tables.len(), count);
    assert_eq!(
        ok!(builder.tables.iter().position(|(tag, _)| tag == b"name")),
        position,
    );

    // A table is removed, and a new one goes last.
    assert!(builder.remove(b"GPOS").is_some());
    assert!(builder.remove(b"GPOS").is_none());
    assert!(builder.insert(b"test", vec![1, 2, 3, 4, 5]).is_none());
    assert_eq!(
        builder.insert(b"test", vec![6, 7, 8]),
        Some(vec![1, 2, 3, 4, 5])
    );
    assert_eq!(ok!(builder.tables.last()), &(Tag(*b"test"), vec![6, 7, 8]));

    let mut tape = Cursor::new(vec![]);
    ok!(builder.build(&mut tape));
    tape.set_position(0);
    let other = ok!(Builder::read(&mut tape));
    assert!(other.get(b"GPOS").is_none());
    assert_eq!(other.get(b"test"), Some(&[6, 7, 8][..]));
    let names = ok!(ok!(other.take::<Names>()));
    assert_eq!(
        names
            .iter()
            .map(|(_, value)| ok!(value))
            .collect::<Vec<_>>(),
        records
            .into_iter()
            .map(|(_, value)| value)
            .collect::<Vec<_>>(),
    );
    // The builder are read as usual from the font written.
    tape.set_position(0);
    let file = ok!(File::read(&mut tape));
    let _ = ok!(ok!(file[0].take::<_, FontHeader>(&mut tape)));
}
