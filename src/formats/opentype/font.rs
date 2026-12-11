use std::io::Result;
use std::ops::DerefMut;

use bytewise::value::Write as _;
use opentype::truetype::Tag;

use crate::formats::opentype::cache::{Cache, Reference};
use crate::formats::opentype::{
    axes, characters, features, metrics, names, palettes, tables, timestamps,
};

/// A font.
pub struct Font<T> {
    cache: Reference<Cache<T>>,
    index: (bool, usize),
}

/// A disposition.
#[derive(Eq, PartialEq)]
pub enum Disposition {
    Retain,
    Update,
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
        metrics::read(&mut self.cache.borrow_mut())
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
        let coordinates = super::variations::position::normalize(&mut cache, position)?;
        if coordinates.iter().any(|value| *value != 0.0) {
            raise!("working with positions in the design space is not supported yet");
        }
        let mapping = cache.forward_mapping()?.clone();
        let metrics = cache.metrics()?.clone();
        match self.index {
            (true, _) => {
                super::truetype::draw(&cache.glyph_data()?.borrow(), &mapping, &metrics, character)
            }
            (false, id) => super::postscript::draw(
                &cache.font_set()?.borrow(),
                &mapping,
                &metrics,
                id,
                character,
            ),
        }
    }
}

pub fn read<T: crate::Read>(tape: Reference<T>, backend: opentype::Font) -> Result<Vec<Font<T>>> {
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
            index: (true, 0),
        });
    }
    for id in 0..postscript {
        fonts.push(Font {
            cache: cache.clone(),
            index: (false, id),
        });
    }
    Ok(fonts)
}

/// Write a font.
pub fn write<T, U, F>(font: Font<T>, tape: &mut U, dispose: F) -> Result<()>
where
    T: crate::Read + 'static,
    U: crate::Read + crate::Write,
    F: Fn(&Tag) -> Disposition,
{
    let mut cache = font.cache.borrow_mut();
    let version = Tag::from(cache.backend.offsets.version);
    let records = cache.backend.offsets.records.clone();
    let mut tables = Vec::with_capacity(records.len());
    for record in records {
        let disposition = if record.tag == b"head" {
            Disposition::Update
        } else {
            dispose(&record.tag)
        };
        let data = match disposition {
            Disposition::Retain => {
                let mut other = cache.tape.borrow_mut();
                other.jump(record.offset as u64)?;
                other.take_bytes(record.size as usize)?
            }
            Disposition::Update => match &*record.tag {
                b"head" => cache.font_header()?.borrow().to_bytes()?,
                b"name" => match cache.names.as_ref() {
                    Some(table) => table.borrow().to_bytes()?,
                    _ => raise!("found no update for {:?}", record.tag),
                },
                _ => raise!("updating {:?} is not supported yet", record.tag),
            },
        };
        tables.push((record.tag, data));
    }
    opentype::truetype::write(tape, version, tables)
}
