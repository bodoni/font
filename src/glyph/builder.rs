use crate::glyph::{Contour, Glyph, Segment};
use crate::{Number, Offset};

pub struct Builder {
    contour: Contour,
    glyph: Glyph,

    offset: Offset,
    scale: (Number, Number, Number, Number),
}

impl Builder {
    /// Compute the bounding box of the contours, which is the one of their points, including the
    /// control ones, if any.
    pub fn bound(&self) -> Option<(Number, Number, Number, Number)> {
        let (mut min, mut max) = (Offset::undefined(), Offset::undefined());
        for contour in self.glyph.iter() {
            let mut position = contour.position;
            let mut update = |offset: Offset| {
                position += offset;
                min = min.min(position);
                max = max.max(position);
            };
            update(Offset::default());
            for segment in contour.iter() {
                match *segment {
                    Segment::Linear(a) => update(a),
                    Segment::Quadratic(a, b) => {
                        update(a);
                        update(b);
                    }
                    Segment::Cubic(a, b, c) => {
                        update(a);
                        update(b);
                        update(c);
                    }
                }
            }
        }
        match min.0.is_nan() {
            false => Some((min.0, min.1, max.0, max.1)),
            _ => None,
        }
    }

    pub fn flush(&mut self) {
        if self.contour.is_empty() {
            return;
        }
        self.glyph.contours.push(std::mem::take(&mut self.contour));
    }

    pub fn nest<T, U, V, F>(&mut self, offset: T, scale: (U, U, U, U), build: F) -> V
    where
        T: Into<Offset>,
        U: Into<Number>,
        F: Fn(&mut Builder) -> V,
    {
        let offset = offset.into();
        let scale = (
            scale.0.into(),
            scale.1.into(),
            scale.2.into(),
            scale.3.into(),
        );
        let previous_offset = self.offset;
        let previous_scale = self.scale;
        self.offset += self.transform(offset);
        self.scale = (
            previous_scale.0 * scale.0 + previous_scale.1 * scale.2,
            previous_scale.0 * scale.1 + previous_scale.1 * scale.3,
            previous_scale.2 * scale.0 + previous_scale.3 * scale.2,
            previous_scale.2 * scale.1 + previous_scale.3 * scale.3,
        );
        let result = build(self);
        self.scale = previous_scale;
        self.offset = previous_offset;
        result
    }

    #[inline]
    pub fn transform<T: Into<Offset>>(&self, value: T) -> Offset {
        let value = value.into();
        Offset(
            self.scale.0 * value.0 + self.scale.1 * value.1,
            self.scale.2 * value.0 + self.scale.3 * value.1,
        )
    }
}

impl Builder {
    pub fn move_absolute<T: Into<Offset>>(&mut self, a: T) {
        let last_position = match self.glyph.len() {
            0 => Offset::default(),
            count => self.glyph[count - 1].position,
        };
        let a = self.offset + self.transform(a);
        self.contour.offset = a - last_position;
        self.contour.position = a;
    }

    pub fn move_relative<T: Into<Offset>>(&mut self, a: T) {
        let a = self.transform(a);
        self.contour.offset += a;
        self.contour.position += a;
    }

    pub fn move_control<T: Into<Offset>>(&mut self, a: T) {
        let a = self.transform(a);
        let b = match self.contour.segments.get_mut(0) {
            Some(&mut Segment::Quadratic(ref mut b, _)) => b,
            Some(&mut Segment::Cubic(ref mut b, _, _)) => b,
            _ => return,
        };
        *b = a;
    }
}

impl Builder {
    pub fn add_linear<T: Into<Offset>>(&mut self, a: T) {
        self.contour
            .segments
            .push(Segment::Linear(self.transform(a)));
    }

    pub fn add_quadratic<T: Into<Offset>>(&mut self, a: T, b: T) {
        self.contour
            .segments
            .push(Segment::Quadratic(self.transform(a), self.transform(b)));
    }

    pub fn add_cubic<T: Into<Offset>>(&mut self, a: T, b: T, c: T) {
        self.contour.segments.push(Segment::Cubic(
            self.transform(a),
            self.transform(b),
            self.transform(c),
        ));
    }
}

impl Builder {
    #[inline]
    pub fn set_bounding_box<T: Into<Number>>(
        &mut self,
        (min_x, min_y, max_x, max_y): (T, T, T, T),
    ) {
        self.glyph.bounding_box = (min_x.into(), min_y.into(), max_x.into(), max_y.into());
    }

    #[inline]
    pub fn set_horizontal_metrics(&mut self, (advance_width, left_side_bearing): (Number, Number)) {
        self.glyph.advance_width = advance_width;
        self.glyph.side_bearings.0 = left_side_bearing;
    }
}

impl Default for Builder {
    #[inline]
    fn default() -> Self {
        Self {
            contour: Default::default(),
            glyph: Default::default(),

            offset: Default::default(),
            scale: (1.0, 0.0, 0.0, 1.0),
        }
    }
}

impl From<Builder> for Glyph {
    fn from(builder: Builder) -> Glyph {
        let Builder { mut glyph, .. } = builder;
        let width = glyph.bounding_box.2 - glyph.bounding_box.0;
        glyph.side_bearings.1 = glyph.advance_width - (glyph.side_bearings.0 + width);
        glyph
    }
}

#[cfg(test)]
mod tests {
    use super::Builder;
    use crate::Offset;

    #[test]
    fn nest() {
        let mut builder = Builder::default();
        // Rotate by a quarter counterclockwise and shift, and then scale and shift.
        let point = builder.nest((10.0, 20.0), (0.0f32, -1.0, 1.0, 0.0), |builder| {
            assert_eq!(builder.transform((3.0, 1.0)), Offset(-1.0, 3.0));
            builder.nest((5.0, 0.0), (2.0f32, 0.0, 0.0, 4.0), |builder| {
                builder.move_absolute((3.0, 1.0));
                builder.transform((3.0, 1.0))
            })
        });
        assert_eq!(point, Offset(-4.0, 6.0));
        assert_eq!(builder.contour.position, Offset(6.0, 31.0));
        assert_eq!(builder.transform((3.0, 1.0)), Offset(3.0, 1.0));
    }
}
