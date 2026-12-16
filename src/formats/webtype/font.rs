use std::io::{Cursor, Result};

use crate::formats::opentype::cache::{Cache, Reference};
use crate::formats::opentype::{
    axes, characters, features, metrics, names, palettes, tables, timestamps,
};

/// A font.
pub struct Font<T> {
    cache: Reference<Cache<Cursor<Vec<u8>>>>,
    #[allow(unused_variables)]
    tape: std::marker::PhantomData<T>,
}

impl<T: crate::Read> crate::font::Case for Font<T> {
    #[inline]
    fn axes(&mut self) -> Result<crate::Axes> {
        axes::read(&mut self.cache.borrow_mut())
    }

    #[inline]
    fn characters(&mut self) -> Result<crate::Characters> {
        characters::read(&mut self.cache.borrow_mut())
    }

    #[inline]
    fn features(&mut self) -> Result<crate::Features> {
        features::read(&mut self.cache.borrow_mut())
    }

    #[inline]
    fn metrics(&mut self) -> Result<crate::Metrics> {
        self.metrics_at(&[])
    }

    #[inline]
    fn metrics_at(
        &mut self,
        position: &[(crate::axes::Type, crate::Number)],
    ) -> Result<crate::Metrics> {
        metrics::read(&mut self.cache.borrow_mut(), position)
    }

    #[inline]
    fn names(&mut self) -> Result<crate::Names> {
        names::read(&mut self.cache.borrow_mut())
    }

    #[inline]
    fn palettes(&mut self) -> Result<crate::Palettes> {
        palettes::read(&mut self.cache.borrow_mut())
    }

    #[inline]
    fn tables(&mut self) -> Result<crate::Tables> {
        tables::read(&mut self.cache.borrow_mut())
    }

    #[inline]
    fn timestamps(&mut self) -> Result<crate::Timestamps> {
        timestamps::read(&mut self.cache.borrow_mut())
    }

    #[inline]
    fn glyph(&mut self, _: char) -> Result<Option<crate::Glyph>> {
        error!("working with glyphs is not supported yet")
    }

    #[inline]
    fn glyph_at(
        &mut self,
        _: char,
        _: &[(crate::axes::Type, crate::Number)],
    ) -> Result<Option<crate::Glyph>> {
        error!("working with glyphs is not supported yet")
    }
}

pub fn read<T>(tape: Reference<Cursor<Vec<u8>>>, backend: webtype::Parser) -> Result<Vec<Font<T>>>
where
    T: crate::Read,
{
    let cache = Reference::new(Cache::new(tape, backend));
    let tape = std::marker::PhantomData;
    Ok(vec![Font { cache, tape }])
}
