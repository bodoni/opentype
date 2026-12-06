use std::collections::BTreeSet;
use std::io::Cursor;
use std::path::PathBuf;

use opentype::layout::mapping::{Mapping, Remap};
use opentype::tables::{GlyphDefinition, GlyphPositioning, GlyphSubstitution};
use opentype::truetype::GlyphID;
use opentype::truetype::tables::CharacterMapping;
use opentype::value::{Read, Write};
use opentype::{File, Table};

macro_rules! ok(($result:expr) => ($result.unwrap()));

#[test]
fn glyph_definition() {
    let mut count = 0;
    for (path, glyph_ids) in requests() {
        let Some(table) = take::<GlyphDefinition>(&path) else {
            continue;
        };
        for mapping in mappings(&glyph_ids) {
            let mut other = table.clone();
            assert!(other.remap(&mapping));
            round_trip(&table, &other);
            // The classes of the glyphs kept stay.
            for (one, other_glyph_id) in mapping.iter() {
                let class = |table: &GlyphDefinition, glyph_id| {
                    table.glyph_class().map(|class| class.get(glyph_id))
                };
                assert_eq!(
                    class(&other, other_glyph_id).unwrap_or(0),
                    class(&table, one).unwrap_or(0),
                    "{path:?}",
                );
            }
        }
        count += 1;
    }
    assert!(count > 0);
}

#[test]
fn glyph_positioning() {
    let mut count = 0;
    for (path, glyph_ids) in requests() {
        let Some(table) = take::<GlyphPositioning>(&path) else {
            continue;
        };
        for mapping in mappings(&glyph_ids) {
            let mut other = table.clone();
            assert!(other.remap(&mapping));
            round_trip(&table, &other);
        }
        count += 1;
    }
    assert!(count > 0);
}

#[test]
fn glyph_substitution() {
    let mut count = 0;
    for (path, glyph_ids) in requests() {
        let Some(table) = take::<GlyphSubstitution>(&path) else {
            continue;
        };
        // The closure over the table pruned to the closure of a request equals the closure over
        // the original table, with glyphs renumbered as the mapping prescribes.
        let closure = table.closure(&glyph_ids);
        for mapping in mappings(&closure) {
            let mut other = table.clone();
            assert!(other.remap(&mapping));
            round_trip(&table, &other);
            let map = |glyph_ids: &BTreeSet<GlyphID>| {
                glyph_ids
                    .iter()
                    .filter_map(|glyph_id| mapping.get(*glyph_id))
                    .collect::<BTreeSet<_>>()
            };
            assert_eq!(other.closure(&map(&glyph_ids)), map(&closure), "{path:?}");
        }
        count += 1;
    }
    assert!(count > 0);
}

fn fixtures() -> Vec<PathBuf> {
    let mut paths = ok!(std::fs::read_dir("tests/fixtures"))
        .map(|entry| ok!(entry).path())
        .filter(|path| {
            matches!(
                path.extension().and_then(|value| value.to_str()),
                Some("otf" | "ttf"),
            )
        })
        .collect::<Vec<_>>();
    paths.sort();
    paths
}

// Return the mappings keeping the glyphs with their identifiers and renumbering them, with the
// glyph zero always kept.
fn mappings(glyph_ids: &BTreeSet<GlyphID>) -> [Mapping; 2] {
    let glyph_ids = glyph_ids
        .iter()
        .copied()
        .chain([0])
        .collect::<BTreeSet<_>>();
    [
        Mapping::identity(glyph_ids.iter().copied()),
        Mapping::consecutive(glyph_ids),
    ]
}

// Return the glyphs of the printable ASCII characters of each fixture.
fn requests() -> Vec<(PathBuf, BTreeSet<GlyphID>)> {
    fixtures()
        .into_iter()
        .filter_map(|path| {
            let table = take::<CharacterMapping>(&path)?;
            let mapping = table.select().ok()?.mapping::<u32>().ok()?;
            let glyph_ids = (0x20..0x7F)
                .filter_map(|code| mapping.get(&code).copied())
                .collect::<BTreeSet<_>>();
            Some((path, glyph_ids))
        })
        .collect()
}

// Check that a remapped table can be written and read back the same and is not larger than the
// original one.
fn round_trip<T: Read + Write>(one: &T, other: &T) {
    let data = ok!(other.to_bytes());
    let another = ok!(T::read(&mut Cursor::new(&data)));
    assert_eq!(ok!(another.to_bytes()), data);
    assert!(data.len() <= ok!(one.to_bytes()).len());
}

fn take<T: Table + Read>(path: &PathBuf) -> Option<T> {
    let mut tape = ok!(std::fs::File::open(path));
    let file = ok!(File::read(&mut tape));
    file.fonts[0].take::<_, T>(&mut tape).ok()?
}
