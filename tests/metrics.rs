#[macro_use]
mod support;

use font::axes::Type;
use font::opentype::truetype::Tag;

use crate::support::{Fixture, setup};

#[test]
fn adobe_vf_prototype() {
    let mut file = setup(Fixture::AdobeVFPrototype);
    let values = ok!(file[0].metrics());
    assert_eq!(values.granularity, 1000.0);
    assert_eq!(values.clipping_ascender, 918.0);
    assert_eq!(values.ascender, 730.0);
    assert_eq!(values.cap_height, 670.0);
    assert_eq!(values.x_height, 474.0);
    assert_eq!(values.baseline, 0.0);
    assert_eq!(values.descender, -270.0);
    assert_eq!(values.clipping_descender, -335.0);
    assert_eq!(values.line_gap, 0.0);
}

#[test]
fn adobe_vf_prototype_at_position() {
    let mut file = setup(Fixture::AdobeVFPrototype);
    let contrast = Type::Other(Tag(*b"CNTR"));
    let default = ok!(file[0].metrics());
    #[rustfmt::skip]
    let cases = [
        (vec![(Type::Weight, 200.0), (contrast.clone(), 100.0)], 475.0),
        (vec![(Type::Weight, 900.0), (contrast.clone(), 50.0)], 487.0),
        (vec![(Type::Weight, 300.0)], 474.5924),
        (vec![(Type::Weight, 600.0), (contrast.clone(), 25.0)], 478.7717),
        (vec![(contrast.clone(), 0.0)], 474.0),
    ];
    for (position, x_height) in cases {
        let mut values = ok!(file[0].metrics_at(&position));
        assert!((values.x_height - x_height).abs() < 0.01, "{position:?}");
        // Only the x-height varies in this font.
        values.x_height = default.x_height;
        assert_eq!(values, default);
    }
}

#[test]
fn crimson_text() {
    let mut file = setup(Fixture::CrimsonText);
    let values = ok!(file[0].metrics());
    assert_eq!(values.granularity, 1024.0);
    assert_eq!(values.clipping_ascender, 1106.0);
    assert_eq!(values.ascender, 972.0);
    assert_eq!(values.cap_height, 656.0);
    assert_eq!(values.x_height, 430.0);
    assert_eq!(values.baseline, 0.0);
    assert_eq!(values.descender, -359.0);
    assert_eq!(values.clipping_descender, -297.0);
    assert_eq!(values.line_gap, 0.0);
}

#[test]
fn noto_naskh_arabic() {
    let mut file = setup(Fixture::NotoNaskhArabic);
    let values = ok!(file[0].metrics());
    assert_eq!(values.granularity, 2048.0);
}

#[test]
fn noto_naskh_arabic_at_position() {
    let mut file = setup(Fixture::NotoNaskhArabic);
    let default = ok!(file[0].metrics());
    assert_eq!(ok!(file[0].metrics_at(&[(Type::Weight, 700.0)])), default);
}

#[test]
fn noto_serif_thai_at_position() {
    let mut file = setup(Fixture::NotoSerifThai);
    let default = ok!(file[0].metrics());
    let position = [(Type::Weight, 650.0), (Type::Width, 90.0)];
    assert_eq!(ok!(file[0].metrics_at(&position)), default);
}

#[test]
fn open_sans() {
    let mut file = setup(Fixture::OpenSans);
    let values = ok!(file[0].metrics());
    assert_eq!(values.granularity, 2048.0);
    assert_eq!(values.clipping_ascender, 2189.0);
    assert_eq!(values.ascender, 1567.0);
    assert_eq!(values.cap_height, 1462.0);
    assert_eq!(values.x_height, 1096.0);
    assert_eq!(values.baseline, 0.0);
    assert_eq!(values.descender, -492.0);
    assert_eq!(values.clipping_descender, -600.0);
    assert_eq!(values.line_gap, 132.0);
}

#[test]
fn source_serif() {
    let mut file = setup(Fixture::SourceSerif);
    let values = ok!(file[0].metrics());
    assert_eq!(values.granularity, 1000.0);
    assert_eq!(values.clipping_ascender, 918.0);
    assert_eq!(values.ascender, 730.0);
    assert_eq!(values.cap_height, 670.0);
    assert_eq!(values.x_height, 475.0);
    assert_eq!(values.baseline, 0.0);
    assert_eq!(values.descender, -270.0);
    assert_eq!(values.clipping_descender, -335.0);
    assert_eq!(values.line_gap, 0.0);
}

#[test]
fn source_serif_at_position() {
    let mut file = setup(Fixture::SourceSerif);
    let default = ok!(file[0].metrics());
    assert_eq!(ok!(file[0].metrics_at(&[(Type::Weight, 700.0)])), default);
}
