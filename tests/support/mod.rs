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
                "fvar" => 41556,
                "gvar" => 41960,
                _ => unreachable!(),
            },
            Fixture::CrimsonText => match table {
                "GDEF" => 94536,
                "GPOS" => 94952,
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

pub fn setup(fixture: Fixture, table: Option<&str>) -> File {
    let mut file = ok!(File::open(fixture.path()));
    ok!(file.seek(SeekFrom::Start(
        table.map(|table| fixture.offset(table)).unwrap_or(0)
    )));
    file
}
