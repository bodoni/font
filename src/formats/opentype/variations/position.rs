use std::io::Result;

use opentype::truetype::q16;

use crate::Number;
use crate::axes::Type;
use crate::formats::opentype::cache::Cache;

/// Normalize a position in the design space.
///
/// The result has one coordinate per axis in the order of the font variations, each from –1 to 1
/// with 0 at the default, and it is empty when the font has no variations. An axis that is not
/// mentioned takes its default value, a value outside the range of its axis is clamped, and an
/// axis the font does not have is ignored.
pub(crate) fn normalize<T: crate::Read>(
    cache: &mut Cache<T>,
    position: &[(Type, Number)],
) -> Result<Vec<Number>> {
    let font_variations = match cache.try_font_variations()? {
        Some(table) => table.clone(),
        _ => return Ok(vec![]),
    };
    let axis_variations = cache.try_axis_variations()?.cloned();
    let font_variations = font_variations.borrow();
    let axis_variations = axis_variations.as_ref().map(|table| table.borrow());
    let segments = axis_variations.as_ref().map(|table| table.segments());
    let mut coordinates = Vec::with_capacity(font_variations.axis_records.len());
    for (i, record) in font_variations.axis_records.iter().enumerate() {
        let r#type = Type::from_tag(&record.tag);
        let (min, default, max) = (
            Number::from(record.min_value),
            Number::from(record.default_value),
            Number::from(record.max_value),
        );
        let value = position
            .iter()
            .find(|(other, value)| *other == r#type && !value.is_nan())
            .map(|(_, value)| value.max(min).min(max))
            .unwrap_or(default);
        let mut coordinate = if value < default {
            (value - default) / (default - min)
        } else if value > default {
            (value - default) / (max - default)
        } else {
            0.0
        };
        coordinate = q16::from(coordinate).into();
        if let Some(segment) = segments.and_then(|segments| segments.get(i)) {
            coordinate = q16::from(segment.apply(coordinate)).into();
        }
        coordinates.push(coordinate.clamp(-1.0, 1.0));
    }
    Ok(coordinates)
}

#[cfg(test)]
mod tests {
    use opentype::truetype::{Tag, q16};

    use crate::axes::Type;
    use crate::formats::opentype::cache::{Cache, Reference};

    macro_rules! ok(($result:expr) => ($result.unwrap()));

    fn normalize(path: &str, position: &[(Type, f32)]) -> Vec<i32> {
        let mut tape = ok!(std::fs::File::open(path));
        let font = ok!(opentype::File::read(&mut tape)).fonts.remove(0);
        let mut cache = Cache::new(Reference::new(tape), font);
        ok!(super::normalize(&mut cache, position))
            .into_iter()
            .map(|value| q16::from(value).0 as i32)
            .collect()
    }

    #[test]
    fn adobe_vf_prototype() {
        let path = "tests/fixtures/AdobeVFPrototype.ttf";
        let contrast = Type::Other(Tag(*b"CNTR"));
        for (position, coordinates) in [
            (vec![], [0, 0]),
            (
                vec![(Type::Weight, 200.0), (contrast.clone(), 100.0)],
                [-16384, 16384],
            ),
            (
                vec![(contrast.clone(), 50.0), (Type::Weight, 900.0)],
                [16384, 8192],
            ),
            (vec![(Type::Weight, 300.0)], [-9706, 0]),
            (
                vec![(Type::Weight, 600.0), (contrast.clone(), 25.0)],
                [6014, 4096],
            ),
            // The values are clamped.
            (
                vec![(Type::Weight, 1000.0), (contrast.clone(), -5.0)],
                [16384, 0],
            ),
            // An axis that the font does not have is ignored.
            (vec![(Type::Width, 50.0)], [0, 0]),
        ] {
            assert_eq!(normalize(path, &position), coordinates);
        }
    }

    #[test]
    fn noto_serif_thai() {
        let path = "tests/fixtures/NotoSerifThai[wdth,wght].ttf";
        for (position, coordinates) in [
            (
                vec![(Type::Weight, 100.0), (Type::Width, 62.5)],
                [-16384, -16384],
            ),
            (
                vec![(Type::Weight, 900.0), (Type::Width, 100.0)],
                [16384, 0],
            ),
            (
                vec![(Type::Weight, 250.0), (Type::Width, 80.0)],
                [-10178, -9284],
            ),
            (
                vec![(Type::Weight, 650.0), (Type::Width, 90.0)],
                [7701, -4806],
            ),
        ] {
            assert_eq!(normalize(path, &position), coordinates);
        }
    }

    #[test]
    fn source_serif() {
        let path = "tests/fixtures/SourceSerifPro-Regular.otf";
        assert!(normalize(path, &[(Type::Weight, 700.0)]).is_empty());
    }
}
