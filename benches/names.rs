#![feature(test)]

extern crate test;

use std::fs::File;
use std::io::{Cursor, Read};
use std::path::PathBuf;

use font::Case;
use test::{Bencher, black_box};

macro_rules! ok(($result:expr) => ($result.unwrap()));

#[bench]
fn read(bencher: &mut Bencher) {
    use font::formats::opentype::read;

    let path = PathBuf::from("tests")
        .join("fixtures")
        .join("OpenSans-Italic.ttf");
    let mut file = ok!(File::open(&path));
    let mut data = vec![];
    ok!(file.read_to_end(&mut data));

    bencher.iter(|| {
        let cursor = Cursor::new(data.clone());
        let mut font = ok!(ok!(read(cursor)).pop());
        black_box(ok!(font.names()));
    });
}
