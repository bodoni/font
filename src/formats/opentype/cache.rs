use std::io::Result;
use std::ops::DerefMut;
use std::sync::{Arc, RwLock, RwLockReadGuard, RwLockWriteGuard};

use opentype;

use crate::formats::opentype::mapping;
use crate::formats::opentype::metrics::Metrics;

pub struct Reference<T>(Arc<RwLock<T>>);

impl<T> Reference<T> {
    #[inline]
    pub fn new(value: T) -> Self {
        Self(Arc::new(RwLock::new(value)))
    }

    #[inline]
    pub fn borrow(&self) -> RwLockReadGuard<'_, T> {
        match self.0.read() {
            Ok(value) => value,
            // Poisoning only records that another holder panicked. The wrapped
            // value remains memory-safe. Therefore, keep exposing the state.
            Err(error) => error.into_inner(),
        }
    }

    #[inline]
    pub fn borrow_mut(&self) -> RwLockWriteGuard<'_, T> {
        match self.0.write() {
            Ok(value) => value,
            // Poisoning only records that another holder panicked. The wrapped
            // value remains memory-safe. Therefore, keep exposing the state.
            Err(error) => error.into_inner(),
        }
    }
}

impl<T> Clone for Reference<T> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

macro_rules! cache(
    ($(($field:ident -> $try_field:ident($($argument:tt)*), $type:ty, $name:literal,),)+) => (
        cache!(@define $($field, $type),+);

        impl<T: crate::Read> Cache<T> {
            #[inline]
            pub fn new(tape: Reference<T>, backend: opentype::Parser) -> Self {
                Self {
                    tape,
                    backend,

                    forward_mapping: Default::default(),
                    reverse_mapping: Default::default(),
                    metrics: Default::default(),

                    $($field: Default::default(),)+
                }
            }

            $(cache!(@implement $field -> $try_field($($argument)*), $type, $name);)+
        }
    );
    (@define $($field:ident, $type:ty),+) => (
        pub struct Cache<T> {
            pub tape: Reference<T>,
            pub backend: opentype::Parser,

            forward_mapping: Option<Arc<mapping::Forward>>,
            reverse_mapping: Option<Arc<mapping::Reverse>>,
            metrics: Option<Arc<Metrics>>,

            $(pub $field: Option<Reference<$type>>,)+
        }
    );
    (@implement $field:ident -> $try_field:ident(), $type:ty, $name:literal) => (
        #[allow(dead_code)]
        pub fn $field(&mut self) -> Result<&Reference<$type>> {
            match self.$try_field()? {
                Some(table) => Ok(table),
                _ => raise!(concat!("cannot find ", $name)),
            }
        }

        #[allow(dead_code)]
        pub fn $try_field(&mut self) -> Result<Option<&Reference<$type>>> {
            if self.$field.is_none() {
                self.$field = match self.backend.take::<_, $type>(
                    self.tape.borrow_mut().deref_mut(),
                )? {
                    Some(value) => Some(Reference::new(value)),
                    _ => None,
                };
            }
            Ok(self.$field.as_ref())
        }
    );
    (@implement $field:ident -> $try_field:ident($($argument:ident),+), $type:ty, $name:literal) => (
        #[allow(dead_code)]
        pub fn $field(&mut self) -> Result<&Reference<$type>> {
            match self.$try_field()? {
                Some(table) => Ok(table),
                _ => raise!(concat!("cannot find ", $name)),
            }
        }

        #[allow(dead_code)]
        pub fn $try_field(&mut self) -> Result<Option<&Reference<$type>>> {
            if self.$field.is_none() {
                $(
                    let $argument = match self.$argument()? {
                        Some(argument) => argument.clone(),
                        _ => return Ok(None),
                    };
                )+
                self.$field = match self.backend.take_given::<_, $type, _>(
                    self.tape.borrow_mut().deref_mut(),
                    ($(&$argument.borrow()),+)
                )? {
                    Some(value) => Some(Reference::new(value)),
                    _ => None,
                };
            }
            Ok(self.$field.as_ref())
        }
    );
);

dereference! { Cache<T>::backend => opentype::Parser }

cache! {
    (
        axis_variations -> try_axis_variations(),
        opentype::tables::AxisVariations,
        "the axis variations",
    ),
    (
        character_mapping -> try_character_mapping(),
        opentype::truetype::tables::CharacterMapping,
        "the character-to-glyph mapping",
    ),
    (
        color_palettes -> try_color_palettes(),
        opentype::tables::ColorPalettes,
        "the color-palette table",
    ),
    (
        font_header -> try_font_header(),
        opentype::truetype::tables::FontHeader,
        "the font header",
    ),
    (
        font_set -> try_font_set(),
        opentype::postscript::compact1::FontSet,
        "the font set",
    ),
    (
        font_variations -> try_font_variations(),
        opentype::tables::FontVariations,
        "the font variations",
    ),
    (
        glyph_data -> try_glyph_data(try_glyph_mapping),
        opentype::truetype::tables::GlyphData,
        "the glyph data",
    ),
    (
        glyph_mapping -> try_glyph_mapping(try_font_header, try_maximum_profile),
        opentype::truetype::tables::GlyphMapping,
        "the glyph-to-location mapping",
    ),
    (
        glyph_positioning -> try_glyph_positioning(),
        opentype::tables::GlyphPositioning,
        "the glyph positioning",
    ),
    (
        glyph_substitution -> try_glyph_substitution(),
        opentype::tables::GlyphSubstitution,
        "the glyph substitution",
    ),
    (
        glyph_variations -> try_glyph_variations(),
        opentype::tables::GlyphVariations,
        "the glyph variations",
    ),
    (
        horizontal_header -> try_horizontal_header(),
        opentype::truetype::tables::HorizontalHeader,
        "the horizontal header",
    ),
    (
        horizontal_metrics -> try_horizontal_metrics(try_horizontal_header, try_maximum_profile),
        opentype::truetype::tables::HorizontalMetrics,
        "the horizontal metrics",
    ),
    (
        horizontal_metrics_variations -> try_horizontal_metrics_variations(),
        opentype::tables::HorizontalMetricsVariations,
        "the horizontal-metrics variations",
    ),
    (
        maximum_profile -> try_maximum_profile(),
        opentype::truetype::tables::MaximumProfile,
        "the maximum profile",
    ),
    (
        metrics_variations -> try_metrics_variations(),
        opentype::tables::MetricsVariations,
        "the metrics variations",
    ),
    (
        names -> try_names(),
        opentype::truetype::tables::Names,
        "the naming table",
    ),
    (
        postscript -> try_postscript(),
        opentype::truetype::tables::PostScript,
        "the PostScript table",
    ),
    (
        windows_metrics -> try_windows_metrics(),
        opentype::truetype::tables::WindowsMetrics,
        "the OS/2 and Windows metrics",
    ),
}

impl<T: crate::Read> Cache<T> {
    pub fn forward_mapping(&mut self) -> Result<&Arc<mapping::Forward>> {
        if self.forward_mapping.is_none() {
            let value = mapping::Forward::new(&self.character_mapping()?.borrow())?;
            self.forward_mapping = Some(Arc::new(value));
        }
        Ok(self.forward_mapping.as_ref().unwrap())
    }

    pub fn reverse_mapping(&mut self) -> Result<&Arc<mapping::Reverse>> {
        if self.reverse_mapping.is_none() {
            let value = mapping::Reverse::new(&self.forward_mapping()?.clone());
            self.reverse_mapping = Some(Arc::new(value));
        }
        Ok(self.reverse_mapping.as_ref().unwrap())
    }

    pub fn metrics(&mut self) -> Result<&Arc<Metrics>> {
        if self.metrics.is_none() {
            let value = Metrics::new(self.horizontal_metrics()?.clone());
            self.metrics = Some(Arc::new(value));
        }
        Ok(self.metrics.as_ref().unwrap())
    }
}
