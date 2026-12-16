use std::io::Result;
use std::ops::DerefMut;

use crate::formats::opentype::cache::{Cache, Reference};
use crate::formats::opentype::{
    axes, characters, features, metrics, names, palettes, tables, timestamps,
};

/// A font.
pub struct Font<T> {
    cache: Reference<Cache<T>>,
    flavor: Flavor,
}

enum Flavor {
    TrueType,
    PostScript(usize),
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
    fn glyph(&mut self, character: char) -> Result<Option<crate::Glyph>> {
        self.glyph_at(character, &[])
    }

    fn glyph_at(
        &mut self,
        character: char,
        position: &[(crate::axes::Type, crate::Number)],
    ) -> Result<Option<crate::Glyph>> {
        let mut cache = self.cache.borrow_mut();
        match self.flavor {
            Flavor::TrueType => super::truetype::draw(&mut cache, position, character),
            Flavor::PostScript(id) => super::postscript::draw(&mut cache, id, character),
        }
    }
}

pub fn read<T: crate::Read>(tape: Reference<T>, backend: opentype::Parser) -> Result<Vec<Font<T>>> {
    use opentype::postscript::compact1::FontSet;
    use opentype::truetype::tables::GlyphData;

    let truetype = backend.exists::<GlyphData>();
    let postscript = {
        let mut tape = tape.borrow_mut();
        let tape = tape.deref_mut();
        backend
            .position::<_, FontSet>(tape)?
            .map(|_| FontSet::count(tape))
            .transpose()?
            .unwrap_or(0)
    };
    let cache = Reference::new(Cache::new(tape, backend));
    let mut fonts = vec![];
    if truetype {
        fonts.push(Font {
            cache: cache.clone(),
            flavor: Flavor::TrueType,
        });
    }
    for id in 0..postscript {
        fonts.push(Font {
            cache: cache.clone(),
            flavor: Flavor::PostScript(id),
        });
    }
    Ok(fonts)
}
