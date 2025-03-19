use std::{
    collections::{hash_map::Entry, HashMap},
    fmt::Debug,
    path::PathBuf,
    sync::Arc,
};

use fontdb::{Query, Source};
use fontique::{Collection, SourceCache};
use thiserror::Error;

#[derive(Debug, Clone)]
pub struct Font {
    pub data: peniko::Font,
    pub id: fontdb::ID,
}

impl Font {
    pub fn to_ref(&self) -> skrifa::raw::FontRef {
        to_skrifa_font_ref(&self.data).unwrap()
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Key {
    pub id: fontdb::ID,
}

pub fn skrifa_font_ref_to_owned(font_ref: &skrifa::raw::FontRef) -> peniko::Font {
    let data = font_ref.data.as_bytes().to_vec();
    let data = peniko::Blob::from(data);
    peniko::Font::new(data, 0)
}

pub fn to_skrifa_font_ref(font: &peniko::Font) -> Option<skrifa::raw::FontRef> {
    let file_ref = skrifa::raw::FileRef::new(font.data.as_ref()).unwrap();
    match file_ref {
        skrifa::raw::FileRef::Collection(c) => c.get(0).ok(),
        skrifa::raw::FileRef::Font(f) => Some(f),
    }
}

#[derive(Debug, Default)]
pub struct FontSystem {
    pub db: fontdb::Database,
}

#[derive(Debug, Clone)]
pub struct FontRes {
    pub index: u32,
    pub source: PathBuf,
}

impl FontSystem {

    pub fn load_system_fonts(&mut self) {
        self.db.load_system_fonts();
    }

    pub fn set_font_family(&mut self, font_family: fontdb::Family, family: &str) {
        match font_family {
            fontdb::Family::Name(_) => (),
            fontdb::Family::Serif => self.db.set_serif_family(family),
            fontdb::Family::SansSerif => self.db.set_sans_serif_family(family),
            fontdb::Family::Cursive => self.db.set_cursive_family(family),
            fontdb::Family::Fantasy => self.db.set_fantasy_family(family),
            fontdb::Family::Monospace => self.db.set_monospace_family(family),
        }
    }

    pub fn get_or_load(&mut self, key: Key) -> anyhow::Result<FontRes> {
        let (path, index) = self.db.face_source(key.id).ok_or(FontError::FontdbError)?;
        let fontdb::Source::File(path) = path else {
            return Err(FontError::FontNotFound.into());
        };
        Ok(FontRes {
            index,
            source: path,
        })
    }

    /// a function for simple test
    pub fn get_default(&mut self) -> anyhow::Result<FontRes> {
        self.query_and_load(&Query {
            families: &[fontdb::Family::Name("Fira Code")],
            weight: fontdb::Weight::NORMAL,
            stretch: fontdb::Stretch::Normal,
            style: fontdb::Style::Normal,
        })
    }

    pub fn query_and_load(&mut self, query: &Query) -> anyhow::Result<FontRes> {
        let id = self.db.query(query).ok_or(FontError::FontdbError)?;
        let loaded_font = self.get_or_load(Key { id });
        loaded_font
    }
}

#[derive(Debug, Error)]
pub enum FontError {
    #[error("Font not found")]
    FontNotFound,
    #[error("Invalid font")]
    InvalidFontData,
    #[error("Font loading error: {0}")]
    FontLoadingError(String),
    #[error("Fontdb error")]
    FontdbError,
}
