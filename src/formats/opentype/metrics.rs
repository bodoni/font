use std::io::Result;

use opentype::truetype::tables::HorizontalMetrics;
use opentype::truetype::{GlyphID, Tag};

use crate::Number;
use crate::axes::Type;
use crate::formats::opentype::cache::{Cache, Reference};
use crate::formats::opentype::variations::position;

pub struct Metrics {
    horizontal_metrics: Reference<HorizontalMetrics>,
}

impl Metrics {
    #[inline]
    pub fn new(horizontal_metrics: Reference<HorizontalMetrics>) -> Self {
        Metrics { horizontal_metrics }
    }

    #[inline]
    pub fn get(&self, glyph_id: GlyphID) -> (Number, Number) {
        let (advance_width, left_side_bearing) = self.horizontal_metrics.borrow().get(glyph_id);
        (advance_width.into(), left_side_bearing.into())
    }
}

/// Read the metrics at a position in the design space.
pub fn read<T: crate::Read>(
    cache: &mut Cache<T>,
    position: &[(Type, Number)],
) -> Result<crate::Metrics> {
    use opentype::truetype::tables::WindowsMetrics;

    // An empty position is the default one, which needs no variations.
    let coordinates = match position.is_empty() {
        false => position::normalize(cache, position)?,
        _ => vec![],
    };
    let metrics_variations = match coordinates.iter().any(|value| *value != 0.0) {
        true => cache.try_metrics_variations()?.cloned(),
        _ => None,
    };
    let metrics_variations = metrics_variations.as_ref().map(|table| table.borrow());
    let delta = |tag: &[u8; 4]| -> Number {
        metrics_variations
            .as_ref()
            .and_then(|table| table.get(Tag(*tag), &coordinates))
            .unwrap_or(0.0)
    };
    let font_header = cache.font_header()?.clone();
    let font_header = font_header.borrow();
    let windows_metrics = cache.windows_metrics()?.borrow();
    macro_rules! get(
        (@version0 $($version:ident),+) => (
            match &*windows_metrics {
                $(WindowsMetrics::$version(table) => (
                    table.windows_ascent.into(),
                    table.typographic_ascender.into(),
                    table.typographic_descender.into(),
                    -Number::from(table.windows_descent),
                    table.typographic_line_gap.into(),
                ),)*
            }
        );
        (@version2 $($version:ident),+) => (
            match &*windows_metrics {
                $(WindowsMetrics::$version(table) => (
                    table.cap_height.into(),
                    table.x_height.into(),
                ),)*
                _ => (
                    Number::NAN,
                    Number::NAN,
                ),
            }
        );
    );
    let (clipping_ascender, ascender, descender, clipping_descender, line_gap) =
        get!(@version0 Version0, Version1, Version2, Version3, Version4, Version5);
    let (cap_height, x_height) = get!(@version2 Version2, Version3, Version4, Version5);
    let mut metrics = crate::Metrics {
        granularity: font_header.units_per_em.into(),
        clipping_ascender,
        ascender,
        cap_height,
        x_height,
        baseline: if font_header.flags.is_baseline_at_0() {
            0.0
        } else {
            Number::NAN
        },
        descender,
        clipping_descender,
        line_gap,
    };
    metrics.clipping_ascender += delta(b"hcla");
    metrics.ascender += delta(b"hasc");
    metrics.cap_height += delta(b"cpht");
    metrics.x_height += delta(b"xhgt");
    metrics.descender += delta(b"hdsc");
    // The descent is positive downward in the table, and so is its delta.
    metrics.clipping_descender -= delta(b"hcld");
    metrics.line_gap += delta(b"hlgp");
    Ok(metrics)
}
