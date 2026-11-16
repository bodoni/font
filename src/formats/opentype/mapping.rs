use std::collections::{BTreeSet, HashMap};
use std::io::Result;

use opentype::truetype::GlyphID;
use opentype::truetype::tables::character_mapping::{CharacterMapping, Encoding};

pub struct Forward(HashMap<u32, GlyphID>);

pub struct Reverse(HashMap<GlyphID, BTreeSet<u32>>);

impl Forward {
    pub fn new(character_mapping: &CharacterMapping) -> Result<Self> {
        match select(character_mapping)? {
            Encoding::Format0(encoding) => Ok(Self(encoding.mapping())),
            Encoding::Format4(encoding) => Ok(Self(encoding.mapping())),
            Encoding::Format6(encoding) => Ok(Self(encoding.mapping())),
            Encoding::Format12(encoding) => Ok(Self(encoding.mapping())),
            _ => unreachable!(),
        }
    }

    #[inline]
    pub fn get(&self, character: char) -> Option<GlyphID> {
        self.0.get(&(character as u32)).copied()
    }
}

impl Reverse {
    pub fn new(mapping: &Forward) -> Self {
        let mut values = HashMap::<_, BTreeSet<_>>::default();
        for (character_id, glyph_id) in &mapping.0 {
            values.entry(*glyph_id).or_default().insert(*character_id);
        }
        Self(values)
    }

    #[inline]
    pub fn get(&self, glyph_id: GlyphID) -> Option<char> {
        self.0
            .get(&glyph_id)
            .and_then(BTreeSet::first)
            .cloned()
            .and_then(char::from_u32)
    }
}

pub fn select(character_mapping: &CharacterMapping) -> Result<&Encoding> {
    let candidate = character_mapping
        .records
        .iter()
        .zip(character_mapping.encodings.iter())
        .filter_map(|(record, encoding)| {
            rank(record.platform_id, record.encoding_id, encoding).map(|rank| (rank, encoding))
        })
        // Ties are broken by the order of appearance.
        .min_by_key(|(rank, _)| *rank);
    match candidate {
        Some((_, encoding)) => Ok(encoding),
        _ => raise!("found no known character-to-glyph encoding"),
    }
}

fn rank(platform_id: u16, encoding_id: u16, encoding: &Encoding) -> Option<usize> {
    let full = match encoding {
        Encoding::Format0(_) | Encoding::Format4(_) | Encoding::Format6(_) => false,
        Encoding::Format12(_) => true,
        // Other formats support neither characters nor mapping.
        _ => return None,
    };
    let value = match (platform_id, encoding_id) {
        // Unicode with the full repertoire goes first.
        (0, _) | (3, 1) | (3, 10) if full => 0,
        // Unicode limited to the Basic Multilingual Plane goes second.
        (0, _) | (3, 1) | (3, 10) => 1,
        // Windows Symbol goes third.
        (3, 0) => 2,
        // Anything else, such as Macintosh, is the last resort.
        _ => 3,
    };
    Some(value)
}
