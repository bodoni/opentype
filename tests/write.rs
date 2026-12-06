use std::path::PathBuf;

use opentype::tables::{ColorGlyphs, GlyphDefinition, GlyphPositioning, GlyphSubstitution};
use opentype::truetype::tables::{CharacterMapping, Names};
use opentype::{File, Table};

macro_rules! ok(($result:expr) => ($result.unwrap()));

#[test]
fn character_mapping() {
    deterministic::<CharacterMapping>();
}

#[test]
fn color_glyphs() {
    deterministic::<ColorGlyphs>();
}

#[test]
fn glyph_definition() {
    deterministic::<GlyphDefinition>();
}

#[test]
fn glyph_positioning() {
    deterministic::<GlyphPositioning>();
}

#[test]
fn glyph_substitution() {
    deterministic::<GlyphSubstitution>();
}

#[test]
fn names() {
    deterministic::<Names>();
}

// Read a table of every fixture having it several times, each on a thread of its own, write each
// copy, and check that the results are identical, which the patches of incremental font transfer
// rely on. Fixtures whose table cannot be read with the enabled features are skipped.
fn deterministic<T>()
where
    T: Table + opentype::value::Read + opentype::value::Write,
{
    let mut count = 0;
    for path in fixtures() {
        let results = std::thread::scope(|scope| {
            let threads = (0..4)
                .map(|_| scope.spawn(|| write::<T>(&path)))
                .collect::<Vec<_>>();
            threads
                .into_iter()
                .map(|thread| ok!(thread.join()))
                .collect::<Vec<_>>()
        });
        let Some(first) = results[0].clone() else {
            continue;
        };
        for other in &results[1..] {
            assert_eq!(other.as_ref(), Some(&first), "{path:?}");
        }
        assert_eq!(write::<T>(&path), Some(first), "{path:?}");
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

fn write<T>(path: &PathBuf) -> Option<Vec<u8>>
where
    T: Table + opentype::value::Read + opentype::value::Write,
{
    let mut tape = ok!(std::fs::File::open(path));
    let file = ok!(File::read(&mut tape));
    let table = file.fonts[0].take::<_, T>(&mut tape).ok()??;
    Some(ok!(opentype::value::Write::to_bytes(&table)))
}
