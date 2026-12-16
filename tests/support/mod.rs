#![allow(dead_code, unused_macros)]

use std::fs::File;
use std::io::{Seek, SeekFrom};
use std::path::PathBuf;

macro_rules! ok(($result:expr) => ($result.unwrap()));

macro_rules! setup(
    ($fixture:ident) => (
        crate::support::setup(crate::support::Fixture::$fixture, None)
    );
    ($fixture:ident, $table:expr) => (
        crate::support::setup(crate::support::Fixture::$fixture, Some($table))
    );
);

macro_rules! tags(
    ($($name:expr,)*) => (vec![$(::truetype::Tag(*$name),)*]);
    ($($name:expr),*) => (tags!($($name,)*));
);

pub enum Fixture {
    AdobeVFPrototypeCFF,
    AdobeVFPrototypeTTF,
    CrimsonText,
    Gingham,
    KalniaGlaze,
    KaushanScript,
    LondrinaSolid,
    NotoColorEmoji,
    OpenSans,
    SourceSerifPro,
}

impl Fixture {
    pub fn path(&self) -> PathBuf {
        let file_name = match *self {
            Fixture::AdobeVFPrototypeCFF => "AdobeVFPrototype.otf",
            Fixture::AdobeVFPrototypeTTF => "AdobeVFPrototype.ttf",
            Fixture::CrimsonText => "CrimsonText-Regular.ttf",
            Fixture::Gingham => "Gingham.ttf",
            Fixture::KalniaGlaze => "KalniaGlaze[wdth,wght].ttf",
            Fixture::KaushanScript => "KaushanScript-Regular.ttf",
            Fixture::LondrinaSolid => "LondrinaSolid-Regular.ttf",
            Fixture::NotoColorEmoji => "NotoColorEmoji-Regular.ttf",
            Fixture::OpenSans => "OpenSans-Italic.ttf",
            Fixture::SourceSerifPro => "SourceSerifPro-Regular.otf",
        };
        PathBuf::from("tests").join("fixtures").join(file_name)
    }

    pub fn offset(&self, table: &str) -> u64 {
        match *self {
            Fixture::AdobeVFPrototypeCFF => unreachable!(),
            Fixture::AdobeVFPrototypeTTF => match table {
                "GDEF" => 183148,
                "GPOS" => 137912,
                "GSUB" => 136752,
                "HVAR" => 135728,
                "MVAR" => 135608,
                "avar" => 183640,
                "fvar" => 41556,
                "gvar" => 41960,
                _ => unreachable!(),
            },
            Fixture::CrimsonText => match table {
                "GDEF" => 94536,
                "GPOS" => 94952,
                "GSUB" => 105340,
                _ => unreachable!(),
            },
            Fixture::Gingham => match table {
                "GSUB" => 10268,
                "gvar" => 10620,
                _ => unreachable!(),
            },
            Fixture::KalniaGlaze => match table {
                "GDEF" => 148708,
                "COLR" => 118428,
                "CPAL" => 148600,
                "HVAR" => 166876,
                "avar" => 170200,
                "gvar" => 170396,
                _ => unreachable!(),
            },
            Fixture::KaushanScript => unreachable!(),
            Fixture::LondrinaSolid => match table {
                "GDEF" => 300,
                "GSUB" => 12236,
                _ => unreachable!(),
            },
            Fixture::NotoColorEmoji => match table {
                "COLR" => 458792,
                "CPAL" => 10976,
                "GSUB" => 34572,
                _ => unreachable!(),
            },
            Fixture::OpenSans => match table {
                "GDEF" => 206348,
                _ => unreachable!(),
            },
            Fixture::SourceSerifPro => match table {
                "GPOS" => 60412,
                "GSUB" => 57648,
                _ => unreachable!(),
            },
        }
    }
}

// Return the paths to all the fixtures in the order of their names.
pub fn fixtures() -> Vec<PathBuf> {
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

// Read a table of a fixture, write it, check that it reads back equivalent to the original one,
// ignoring offsets, and check that writing it again gives the same.
pub fn round_trip<T>(fixture: Fixture, table: &str)
where
    T: opentype::value::Read + opentype::value::Write + std::fmt::Debug,
{
    use std::io::Cursor;

    let one: T = ok!(opentype::value::Read::read(&mut setup(
        fixture,
        Some(table)
    )));
    let data = ok!(opentype::value::Write::to_bytes(&one));
    let other: T = ok!(opentype::value::Read::read(&mut Cursor::new(&data)));
    assert_eq!(ok!(opentype::value::Write::to_bytes(&other)), data);
    assert_eq!(
        strip_offsets(&format!("{other:?}")),
        strip_offsets(&format!("{one:?}")),
    );
}

pub fn setup(fixture: Fixture, table: Option<&str>) -> File {
    let mut file = ok!(File::open(fixture.path()));
    ok!(file.seek(SeekFrom::Start(
        table.map(|table| fixture.offset(table)).unwrap_or(0)
    )));
    file
}

// Remove the fields with offsets from a debug representation, which differ legitimately between
// tables that are otherwise equivalent.
pub fn strip_offsets(text: &str) -> String {
    let mut result = String::new();
    let mut rest = text;
    while let Some(index) = rest.find(": ") {
        let (head, tail) = rest.split_at(index);
        let start = head
            .rfind(|character: char| !(character.is_alphanumeric() || character == '_'))
            .map(|index| index + 1)
            .unwrap_or(0);
        if head[start..].contains("offset") {
            result.push_str(&head[..start]);
            let mut depth = 0;
            let mut end = tail.len();
            for (index, character) in tail[2..].char_indices() {
                match character {
                    '(' | '[' | '{' => depth += 1,
                    ')' | ']' | '}' if depth > 0 => depth -= 1,
                    ',' | '}' if depth == 0 => {
                        end = index + 2;
                        break;
                    }
                    _ => {}
                }
            }
            rest = tail[end..].strip_prefix(", ").unwrap_or(&tail[end..]);
        } else {
            result.push_str(head);
            result.push_str(": ");
            rest = &tail[2..];
        }
    }
    result.push_str(rest);
    result
}
