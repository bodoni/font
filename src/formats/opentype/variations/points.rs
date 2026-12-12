use crate::Number;
use crate::offset::Offset;

/// The number of phantom points, which follow the points of a glyph and stand for its metrics.
pub(crate) const PHANTOM_COUNT: usize = 4;

/// Locate the points of a simple glyph and append the phantom points.
///
/// The points are given relative to one another, as they are stored, and the result is relative to
/// the origin of the glyph.
pub(crate) fn locate(
    points: &[Offset],
    min_x: Number,
    (advance_width, left_side_bearing): (Number, Number),
) -> Vec<Offset> {
    let mut values = Vec::with_capacity(points.len() + PHANTOM_COUNT);
    let mut sum = Offset::default();
    for point in points {
        sum += *point;
        values.push(sum);
    }
    values.extend(phantoms(min_x, (advance_width, left_side_bearing)));
    values
}

/// Compute the phantom points.
///
/// The first two are the origin and the end of the horizontal advance. The last two stand for the
/// vertical advance, which is not supported and left at zero.
pub(crate) fn phantoms(
    min_x: Number,
    (advance_width, left_side_bearing): (Number, Number),
) -> [Offset; PHANTOM_COUNT] {
    let origin = min_x - left_side_bearing;
    [
        Offset(origin, 0.0),
        Offset(origin + advance_width, 0.0),
        Offset::default(),
        Offset::default(),
    ]
}

#[cfg(test)]
mod tests {
    use crate::offset::Offset;

    #[test]
    fn locate() {
        let points = [Offset(10.0, 20.0), Offset(5.0, 5.0), Offset(-3.0, 0.0)];
        assert_eq!(
            super::locate(&points, 10.0, (50.0, 4.0)),
            [
                Offset(10.0, 20.0),
                Offset(15.0, 25.0),
                Offset(12.0, 25.0),
                Offset(6.0, 0.0),
                Offset(56.0, 0.0),
                Offset(0.0, 0.0),
                Offset(0.0, 0.0),
            ],
        );
        assert_eq!(
            super::locate(&[], 0.0, (250.0, 0.0)),
            [
                Offset(0.0, 0.0),
                Offset(250.0, 0.0),
                Offset(0.0, 0.0),
                Offset(0.0, 0.0),
            ],
        );
    }
}
