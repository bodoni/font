use std::io::Result;

use opentype::tables::{GlyphVariations, HorizontalMetricsVariations};
use opentype::truetype::GlyphID;
use opentype::truetype::tables::GlyphData;
use opentype::truetype::tables::glyph_data::{description, glyph, point};

use crate::Number;
use crate::axes::Type;
use crate::formats::opentype::cache::Cache;
use crate::formats::opentype::metrics::Metrics;
use crate::formats::opentype::variations::{points, position};
use crate::glyph::{Builder, Glyph};
use crate::offset::Offset;

macro_rules! expect(
    ($condition:expr) => (
        if !$condition {
            raise!("found a malformed glyph");
        }
    )
);

// Variations of glyphs at a position in the design space.
struct Variations<'l> {
    // The glyph variations.
    table: &'l GlyphVariations,
    // The horizontal-metrics variations.
    metrics: Option<&'l HorizontalMetricsVariations>,
    // The normalized coordinates of the position.
    coordinates: &'l [Number],
}

/// Draw a glyph at a position in the design space.
pub(super) fn draw<T: crate::Read>(
    cache: &mut Cache<T>,
    position: &[(Type, Number)],
    character: char,
) -> Result<Option<Glyph>> {
    let mapping = cache.forward_mapping()?.clone();
    let metrics = cache.metrics()?.clone();
    // An empty position is the default one, which needs no variations.
    let coordinates = match position.is_empty() {
        false => position::normalize(cache, position)?,
        _ => vec![],
    };
    let (glyph_variations, metrics_variations) = match coordinates.iter().any(|value| *value != 0.0)
    {
        true => (
            cache.try_glyph_variations()?.cloned(),
            cache.try_horizontal_metrics_variations()?.cloned(),
        ),
        _ => (None, None),
    };
    let glyph_variations = glyph_variations.as_ref().map(|table| table.borrow());
    let metrics_variations = metrics_variations.as_ref().map(|table| table.borrow());
    let variations = glyph_variations.as_ref().map(|table| Variations {
        table,
        metrics: metrics_variations.as_deref(),
        coordinates: &coordinates,
    });
    let variations = variations.as_ref();
    let glyph_data = cache.glyph_data()?.clone();
    let glyph_data = glyph_data.borrow();
    let mut builder = Builder::default();
    let glyph_id = match mapping.get(character) {
        Some(glyph_id) => glyph_id,
        _ => return Ok(None),
    };
    let glyph = match glyph_data.get(glyph_id as usize) {
        Some(glyph) => glyph,
        _ => raise!(
            "found no data for character {} with glyph {}",
            character,
            glyph_id,
        ),
    };
    let (advance_width, left_side_bearing) = metrics.get(glyph_id);
    builder.set_horizontal_metrics((advance_width, left_side_bearing));
    let phantoms = match glyph {
        Some(glyph) => {
            let phantoms = draw_glyph(
                &glyph_data,
                &metrics,
                variations,
                &mut builder,
                glyph_id,
                glyph,
            )?;
            builder.set_bounding_box((glyph.min_x, glyph.min_y, glyph.max_x, glyph.max_y));
            phantoms
        }
        // A glyph without an outline has only the phantom points to move.
        _ => match variations {
            Some(variations) => {
                let phantoms = points::phantoms(0.0, (advance_width, left_side_bearing));
                let phantoms = vary(variations, glyph_id, &[], &phantoms)?;
                Some((phantoms[0], phantoms[1]))
            }
            _ => None,
        },
    };
    // The metrics at a position other than the default one follow the outline there.
    if let (Some(variations), Some((origin, end))) = (variations, phantoms) {
        let advance_width = variations
            .metrics
            .and_then(|table| table.advance_width(glyph_id, variations.coordinates))
            .map(|delta| advance_width + delta)
            .unwrap_or(end.0 - origin.0);
        let left_side_bearing = match builder.bound() {
            Some(bounding_box) => {
                builder.set_bounding_box(bounding_box);
                bounding_box.0 - origin.0
            }
            _ => left_side_bearing,
        };
        builder.set_horizontal_metrics((advance_width, left_side_bearing));
    }
    Ok(Some(builder.into()))
}

// Draw a glyph and return the origin and the end of its horizontal advance, which are the first
// two phantom points, when there are variations.
fn draw_glyph(
    glyph_data: &GlyphData,
    metrics: &Metrics,
    variations: Option<&Variations>,
    builder: &mut Builder,
    glyph_id: GlyphID,
    glyph: &glyph::Record,
) -> Result<Option<(Offset, Offset)>> {
    match &glyph.description {
        description::Record::Composite(description) => draw_composite(
            glyph_data,
            metrics,
            variations,
            builder,
            glyph_id,
            glyph,
            description,
        ),
        description::Record::Simple(description) => {
            expect!(description.x.len() == description.y.len());
            let mut points = description
                .x
                .iter()
                .zip(description.y.iter())
                .map(|(x, y)| Offset::from((*x, *y)))
                .collect::<Vec<_>>();
            let mut phantoms = None;
            if let Some(variations) = variations {
                let located = points::locate(&points, glyph.min_x.into(), metrics.get(glyph_id));
                let located = vary(variations, glyph_id, &description.end_points, &located)?;
                phantoms = Some((located[points.len()], located[points.len() + 1]));
                let mut previous = Offset::default();
                for (point, current) in points.iter_mut().zip(located) {
                    *point = current - previous;
                    previous = current;
                }
            }
            draw_simple(
                builder,
                &description.end_points,
                &description.flags,
                &points,
            )?;
            Ok(phantoms)
        }
    }
}

fn draw_composite(
    glyph_data: &GlyphData,
    metrics: &Metrics,
    variations: Option<&Variations>,
    builder: &mut Builder,
    glyph_id: GlyphID,
    glyph: &glyph::Record,
    description: &description::Composite,
) -> Result<Option<(Offset, Offset)>> {
    use opentype::truetype::tables::glyph_data::component::{Arguments, Options};

    let component_count = description.components.len();
    let mut offsets = Vec::with_capacity(component_count + points::PHANTOM_COUNT);
    let mut phantoms = None;
    for component in description.components.iter() {
        offsets.push(match &component.arguments {
            &Arguments::Offsets(x, y) => Offset::from((x, y)),
            arguments => raise!("found a unknown component with arguments {arguments:?}"),
        });
    }
    // The components stand for points, and their offsets are what the variations move.
    if let Some(variations) = variations {
        offsets.extend(points::phantoms(glyph.min_x.into(), metrics.get(glyph_id)));
        offsets = vary(variations, glyph_id, &[], &offsets)?;
        phantoms = Some((offsets[component_count], offsets[component_count + 1]));
    }
    for (component, offset) in description.components.iter().zip(offsets) {
        let glyph_id = component.glyph_id;
        let scale = match component.options {
            Options::None => (1.0, 0.0, 0.0, 1.0),
            Options::Scalar(value) => (value.into(), 0.0, 0.0, value.into()),
            Options::Vector(x, y) => (x.into(), 0.0, 0.0, y.into()),
            Options::Matrix(xx, xy, yx, yy) => (xx.into(), yx.into(), xy.into(), yy.into()),
        };
        let glyph = match glyph_data.get(glyph_id as usize) {
            Some(Some(glyph)) => glyph,
            Some(&None) => continue,
            _ => raise!("found no data for glyph {}", glyph_id),
        };
        if component.flags.should_use_metrics() {
            builder.set_horizontal_metrics(metrics.get(glyph_id));
        }
        builder.nest(offset, scale, |builder| {
            draw_glyph(glyph_data, metrics, variations, builder, glyph_id, glyph)
        })?;
    }
    Ok(phantoms)
}

// Draw the contours of a simple glyph given its points, each relative to the previous one.
fn draw_simple(
    builder: &mut Builder,
    end_points: &[u16],
    flags: &[point::Flags],
    points: &[Offset],
) -> Result<()> {
    let point_count = flags.len();
    expect!(point_count == points.len());
    let mut i = 0;
    let mut sum = Offset::default();
    for k in end_points.iter().map(|&k| k as usize) {
        expect!(i < point_count);
        let start = points[i];
        let mut control = match flags[i].is_on_curve() {
            false => Some(Offset::default()),
            _ => None,
        };
        let mut sum_delta = start;
        let mut offset = Offset::default();
        for j in (i + 1)..=k {
            expect!(j < point_count);
            let current = points[j];
            sum_delta += current;
            match (flags[j].is_on_curve(), &mut control) {
                (false, control @ &mut None) => {
                    *control = Some(current);
                }
                (false, &mut Some(ref mut control)) => {
                    let current = current / 2.0;
                    builder.add_quadratic(*control, current);
                    offset += *control + current;
                    *control = current;
                }
                (true, &mut None) => {
                    builder.add_linear(current);
                    offset += current;
                }
                (true, control @ &mut Some(_)) => {
                    let control = control.take().unwrap();
                    builder.add_quadratic(control, current);
                    offset += control + current;
                }
            }
        }
        match (flags[i].is_on_curve(), control) {
            (false, None) => {
                let control = (sum + start) - (sum + sum_delta);
                builder.move_control(control);
                offset += control;
                builder.move_absolute(sum + sum_delta);
            }
            (false, Some(control)) => {
                let current = ((sum + start) - (sum + sum_delta)) / 2.0;
                if !control.is_zero() || !current.is_zero() {
                    builder.add_quadratic(control, current);
                }
                offset += control + current;
                builder.move_control(current);
                offset += current;
                builder.move_absolute(sum + sum_delta + current);
            }
            (true, None) => {
                let current = -offset;
                if !current.is_zero() {
                    builder.add_linear(current);
                }
                offset += current;
                builder.move_absolute(sum + start);
            }
            (true, Some(control)) => {
                let current = -offset - control;
                if !control.is_zero() || !current.is_zero() {
                    builder.add_quadratic(control, current);
                }
                offset += control + current;
                builder.move_absolute(sum + start);
            }
        }
        debug_assert!(offset.0.abs() < 0.1 && offset.1.abs() < 0.1);
        builder.flush();
        sum += sum_delta;
        i = k + 1;
    }
    Ok(())
}

// Move the points of a glyph, which are followed by the phantom ones, as the variations tell.
fn vary(
    variations: &Variations,
    glyph_id: GlyphID,
    end_points: &[u16],
    points: &[Offset],
) -> Result<Vec<Offset>> {
    use opentype::variations::tuple;

    let points = points
        .iter()
        .map(|point| (*point).into())
        .collect::<Vec<(Number, Number)>>();
    let records = variations.table.get(glyph_id, points.len())?;
    let points = tuple::apply(&records, variations.coordinates, &points, end_points)?;
    Ok(points.into_iter().map(|(x, y)| Offset(x, y)).collect())
}
