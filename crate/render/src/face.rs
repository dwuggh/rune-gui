use std::ops::RangeBounds;

use crate::peniko::Color;
use fxhash::FxHashSet;
use masonry::{
    parley::{
        self, FontFamily, FontStyle, FontWeight, FontWidth, GenericFamily, RangedBuilder,
        StyleProperty, fontique::FontInfo,
    },
    peniko::{self, Brush, color},
};
use thiserror::Error;

// pub use crate::manager::FaceManager;
pub use crate::map::FaceMap;

#[derive(Debug, Clone, Copy, Hash, Eq, PartialEq)]
#[repr(transparent)]
pub struct FaceId(pub u64);
// include!("default_face_id.rs");

impl Default for FaceId {
    fn default() -> Self {
        Self(0)
    }
}

impl std::fmt::Display for FaceId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// see xfaces.c
#[derive(Debug, Clone, Default)]
pub struct Face {
    pub name: String,

    /// 3. Relative proportionate width, aka character set width or set
    /// width (swidth), e.g. `semi-compressed'.
    pub swidth: u64,
    /// font height, in emacs, it is a integer in 1/10 pt. we just use a float number.
    pub font_height: f32,

    pub foregroud_color: Option<Color>,
    pub background_color: Option<Color>,
    // settings: Option<swash::Setting<u16>>,
    pub font_size: Option<f32>,
    pub font_family: Option<Vec<FamilyOwned>>,

    // f: fontdb::Family,
    pub stretch: Option<FontWidth>,
    pub weight: Option<FontWeight>,
    pub style: Option<FontStyle>,

    /// 9. Whether or not characters should be underlined, and in what color.
    pub underlined_color: Option<Color>,

    /// 12. Whether or not characters should be overlined, and in what color.
    pub overlined_color: Option<Color>,

    /// 13. Whether or not characters should be strike-through, and in what color.
    pub strike_through_color: Option<Color>,

    /// 10. Whether or not characters should be displayed in inverse video.
    // pub inverse_video: bool,

    // pub box_around: bool,
    // pub box_type: bool,
    // pub box_color: Option<Color>,

    // 15. Font-spec, or nil.  This is a special attribute.
    // pub font_spec: usize,
    /// 16. A face name or list of face names from which to inherit attributes.
    pub inherit: FxHashSet<String>,
    // 18. A "distant background" color, to be used when the foreground
    // is too close to the background and is hard to read.
    // pub distant_background: Option<Color>,

    // 19. Whether to extend the face to end of line when the face
    // "covers" the newline that ends the line.
    // pub extend_to_eol: bool,
    // pub metadata: usize,
}

impl Face {
    /// Convert Color to hex string format
    pub fn color_to_string(color: &Color) -> String {
        let color = color.to_rgba8();
        format!(
            "#{:02X}{:02X}{:02X}{:02X}",
            color.r, color.g, color.b, color.a
        )
    }

    /// Parse hex string to Color
    pub fn string_to_color(s: &str) -> Option<Color> {
        let color = color::parse_color(s).ok()?;
        let color = Color::new(color.components);
        Some(color)
    }

    pub fn families_to_string(&self) -> String {
        match &self.font_family {
            Some(family) => family
                .iter()
                .map(|f| f.into())
                .reduce(|a, b| format!("{a} {b}"))
                .unwrap_or_default(),
            None => String::new(),
        }
    }

    pub fn new(name: &str, fg: Color, bg: Color, font_size: f32) -> Self {
        Self {
            name: name.to_string(),
            foregroud_color: Some(fg),
            background_color: Some(bg),
            font_size: Some(font_size),
            stretch: Some(FontWidth::NORMAL),
            weight: Some(FontWeight::NORMAL),
            style: Some(FontStyle::Normal),
            ..Default::default()
        }
    }

    pub fn set_font_families(&mut self, font_families: &[FontFamily]) {
        self.font_family = Some(font_families.into_iter().map(FamilyOwned::from).collect())
    }
}

/// Realized face. see dispextern.h:1705
#[derive(Debug, Clone)]
pub struct RealizedFace {
    pub id: u64,
    pub font: FontInfo,
    /// in emacs, this is determined by the height attribute in face
    /// and font_size attribute in font.
    /// We directly use one font size for one face.
    pub font_size: f32,
    pub fg: Color,
    pub bg: Color,
    // pub box_color: Color,
}

impl Face {
    pub fn build_style<B: masonry::parley::Brush>(
        &self,
        builder: &mut RangedBuilder<'_, B>,
        range: impl RangeBounds<usize> + Clone,
    ) {
        if let Some(families) = &self.font_family {
            for f in families {
                builder.push(f, range.clone());
            }
        }
        if let Some(font_size) = self.font_size {
            builder.push(StyleProperty::FontSize(font_size), range.clone());
        }

        if let Some(width) = self.stretch {
            builder.push(StyleProperty::FontWidth(width), range.clone());
        }
        if let Some(weight) = self.weight {
            builder.push(StyleProperty::FontWeight(weight), range.clone());
        }
        if let Some(style) = self.style {
            builder.push(StyleProperty::FontStyle(style), range.clone());
        }
        if let Some(fg) = self.foregroud_color {
            // builder.push(StyleProperty::Brush(Brush::Solid(fg)), range.clone());
        }
        // builder.push_default();
        // builder.push(StyleProperty::FontSize(self.font_size), range);
    }
}

#[derive(Debug, Clone)]
pub enum FamilyOwned {
    /// The name of a font family of choice.
    ///
    /// This must be a *Typographic Family* (ID 16) or a *Family Name* (ID 1) in terms of TrueType.
    /// Meaning you have to pass a family without any additional suffixes like _Bold_, _Italic_,
    /// _Regular_, etc.
    ///
    /// Localized names are allowed.
    Named(String),
    Generic(GenericFamily),
}

impl FamilyOwned {
    pub fn new(name: &str) -> Self {
        Self::Named(name.to_string())
    }
}

impl<'a> Into<FontFamily<'a>> for &'a FamilyOwned {
    fn into(self) -> FontFamily<'a> {
        match self {
            FamilyOwned::Named(name) => FontFamily::Named(name.into()),
            FamilyOwned::Generic(generic_family) => FontFamily::Generic(*generic_family),
        }
    }
}

impl<'a> From<&FontFamily<'a>> for FamilyOwned {
    fn from(value: &FontFamily<'a>) -> Self {
        match value {
            FontFamily::Named(cow) => FamilyOwned::Named(cow.to_string()),
            FontFamily::Generic(generic_family) => FamilyOwned::Generic(*generic_family),
        }
    }
}

impl<'a, B: parley::Brush> Into<StyleProperty<'a, B>> for &'a FamilyOwned {
    fn into(self) -> StyleProperty<'a, B> {
        let f: FontFamily = self.into();
        f.into()
    }
}

impl Into<String> for &FamilyOwned {
    fn into(self) -> String {
        match self {
            FamilyOwned::Named(name) => name.clone(),
            FamilyOwned::Generic(family) => family.to_string(),
        }
    }
}

pub enum FaceAttribute {
    Foreground(Color),
    Background(Color),
    FontSize(f32),
    Family(Vec<FamilyOwned>),
    Attribute {
        stretch: u16,
        weight: u16,
        style: u16,
    },
}

#[derive(Debug, Error)]
pub enum FaceError {
    #[error("Face not found")]
    NotFound,
    #[error("Invalid face")]
    Invalid,
    #[error("Face not resolved: font did not load")]
    NotResolved,
    #[error("Other face error: {0}")]
    Other(String),
}

// Calculate line height and width given a font reference and a font size.

// The calculation takes into account the font size and the font's metrics.
// The line height is the sum of the ascent, descent, and leading of the font.
// The width is the average width of the font.

// The function returns a tuple of two values:

// - The first value is the line height.
// - The second value is the width, don't know when it is None.
// pub(crate) fn calc_line_height_and_width(
//     font_ref: skrifa::FontRef,
//     font_size: f32,
// ) -> (f32, Option<f32>) {
//     let settings: Vec<(&str, f32)> = Vec::new();
//     let var_loc = font_ref.axes().location(settings.iter().copied());
//     let font_metric = font_ref.metrics(skrifa::instance::Size::new(font_size), &var_loc);
//     let line_height = font_metric.ascent - font_metric.descent + font_metric.leading;
//     let width = font_metric.average_width;
//     (line_height, width)
// }
