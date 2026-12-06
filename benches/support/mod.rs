#![allow(dead_code, unused_macros)]

use std::io::Cursor;
use std::path::PathBuf;

macro_rules! ok(($result:expr) => ($result.unwrap()));

// Benchmark reading and writing a table of a fixture at an offset, with the fixture in memory.
macro_rules! benchmark(
    ($table:ident, $fixture:ident, $file_name:expr, $offset:expr) => (
        mod $fixture {
            use opentype::tables::$table;
            use opentype::value::{Read, Write};
            use test::{Bencher, black_box};

            #[bench]
            fn read(bencher: &mut Bencher) {
                let mut tape = crate::support::setup($file_name);
                bencher.iter(|| {
                    tape.set_position($offset);
                    black_box(ok!($table::read(&mut tape)));
                });
            }

            #[bench]
            fn write(bencher: &mut Bencher) {
                let mut tape = crate::support::setup($file_name);
                tape.set_position($offset);
                let table = ok!($table::read(&mut tape));
                bencher.iter(|| black_box(ok!(table.to_bytes())));
            }
        }
    );
);

pub fn setup(file_name: &str) -> Cursor<Vec<u8>> {
    let path = PathBuf::from("tests").join("fixtures").join(file_name);
    Cursor::new(ok!(std::fs::read(path)))
}
