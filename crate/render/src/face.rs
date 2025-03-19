use fxhash::FxHashSet;
use peniko::Color;
use skrifa::MetadataProvider;
use thiserror::Error;

use crate::font::{Font, FontRes, FontSystem};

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
    pub stretch: Option<fontdb::Stretch>,
    pub weight: Option<fontdb::Weight>,
    pub style: Option<fontdb::Style>,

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
        let color = peniko::color::parse_color(s).ok()?;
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

    /// Convert fontdb::Family to String
    pub fn family_to_string(family: &fontdb::Family) -> String {
        match family {
            fontdb::Family::Name(name) => name.to_string(),
            fontdb::Family::Serif => "serif".to_string(),
            fontdb::Family::SansSerif => "sans-serif".to_string(),
            fontdb::Family::Cursive => "cursive".to_string(),
            fontdb::Family::Fantasy => "fantasy".to_string(),
            fontdb::Family::Monospace => "monospace".to_string(),
        }
    }

    /// Convert String to fontdb::Family
    pub fn string_to_family(s: &str) -> fontdb::Family {
        match s.to_lowercase().as_str() {
            "serif" => fontdb::Family::Serif,
            "sans-serif" => fontdb::Family::SansSerif,
            "cursive" => fontdb::Family::Cursive,
            "fantasy" => fontdb::Family::Fantasy,
            "monospace" => fontdb::Family::Monospace,
            _ => fontdb::Family::Name(s),
        }
    }

    /// Convert stretch to String
    pub fn stretch_to_string(stretch: fontdb::Stretch) -> String {
        match stretch {
            fontdb::Stretch::UltraCondensed => "ultra-condensed",
            fontdb::Stretch::ExtraCondensed => "extra-condensed",
            fontdb::Stretch::Condensed => "condensed",
            fontdb::Stretch::SemiCondensed => "semi-condensed",
            fontdb::Stretch::Normal => "normal",
            fontdb::Stretch::SemiExpanded => "semi-expanded",
            fontdb::Stretch::Expanded => "expanded",
            fontdb::Stretch::ExtraExpanded => "extra-expanded",
            fontdb::Stretch::UltraExpanded => "ultra-expanded",
        }
        .to_string()
    }

    /// Convert String to stretch
    pub fn string_to_stretch(s: &str) -> Option<fontdb::Stretch> {
        match s.to_lowercase().as_str() {
            "ultra-condensed" => Some(fontdb::Stretch::UltraCondensed),
            "extra-condensed" => Some(fontdb::Stretch::ExtraCondensed),
            "condensed" => Some(fontdb::Stretch::Condensed),
            "semi-condensed" => Some(fontdb::Stretch::SemiCondensed),
            "normal" => Some(fontdb::Stretch::Normal),
            "semi-expanded" => Some(fontdb::Stretch::SemiExpanded),
            "expanded" => Some(fontdb::Stretch::Expanded),
            "extra-expanded" => Some(fontdb::Stretch::ExtraExpanded),
            "ultra-expanded" => Some(fontdb::Stretch::UltraExpanded),
            _ => None,
        }
    }

    /// Convert weight to String
    pub fn weight_to_string(weight: fontdb::Weight) -> String {
        weight.0.to_string()
    }

    /// Convert String to weight
    pub fn string_to_weight(s: &str) -> Option<fontdb::Weight> {
        s.parse::<u16>().ok().map(fontdb::Weight)
    }

    /// Convert style to String
    pub fn style_to_string(style: fontdb::Style) -> String {
        match style {
            fontdb::Style::Normal => "normal",
            fontdb::Style::Italic => "italic",
            fontdb::Style::Oblique => "oblique",
        }
        .to_string()
    }

    /// Convert String to style
    pub fn string_to_style(s: &str) -> Option<fontdb::Style> {
        match s.to_lowercase().as_str() {
            "normal" => Some(fontdb::Style::Normal),
            "italic" => Some(fontdb::Style::Italic),
            "oblique" => Some(fontdb::Style::Oblique),
            _ => None,
        }
    }

    pub fn new(name: &str, fg: Color, bg: Color, font_size: f32) -> Self {
        Self {
            name: name.to_string(),
            foregroud_color: Some(fg),
            background_color: Some(bg),
            font_size: Some(font_size),
            stretch: Some(fontdb::Stretch::Normal),
            weight: Some(fontdb::Weight::NORMAL),
            style: Some(fontdb::Style::Normal),
            ..Default::default()
        }
    }

    pub fn set_font_families(&mut self, font_families: &[fontdb::Family]) {
        self.font_family = Some(font_families.into_iter().map(FamilyOwned::from).collect())
    }

    fn resolve_font(&self, font_system: &mut FontSystem) -> anyhow::Result<FontRes> {
        let families_owned = match &self.font_family {
            Some(families_owned) => families_owned as &[FamilyOwned],
            _ => &[],
        };
        let families: Vec<fontdb::Family> = families_owned
            .into_iter()
            .map(FamilyOwned::as_ref)
            .collect();

        // TODO better defaults
        let weight = self.weight.unwrap_or_default();
        let stretch = self.stretch.unwrap_or_default();
        let style = self.style.unwrap_or_default();

        font_system.query_and_load(&fontdb::Query {
            families: &families,
            weight,
            stretch,
            style,
        })
    }

    // pub fn realize(&self, font_system: &mut FontSystem, facemap: &FaceMap) -> RealizedFace {
    //     let mut result = RealizedFace::empty();
    //     result.update_recursive(self, font_system, facemap);
    //     result
    // }
}

/// Realized face. see dispextern.h:1705
#[derive(Debug, Clone)]
pub struct RealizedFace {
    pub id: u64,
    pub font: Option<Font>,
    /// in emacs, this is determined by the height attribute in face
    /// and font_size attribute in font.
    /// We directly use one font size for one face.
    pub font_size: f32,
    pub fg: Color,
    pub bg: Color,
    // pub box_color: Color,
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
    Name(String),

    /// Serif fonts represent the formal text style for a script.
    Serif,

    /// Glyphs in sans-serif fonts, as the term is used in CSS, are generally low contrast
    /// and have stroke endings that are plain — without any flaring, cross stroke,
    /// or other ornamentation.
    SansSerif,

    /// Glyphs in cursive fonts generally use a more informal script style,
    /// and the result looks more like handwritten pen or brush writing than printed letterwork.
    Cursive,

    /// Fantasy fonts are primarily decorative or expressive fonts that
    /// contain decorative or expressive representations of characters.
    Fantasy,

    /// The sole criterion of a monospace font is that all glyphs have the same fixed width.
    Monospace,
}

impl FamilyOwned {
    pub fn new(name: &str) -> Self {
        Self::Name(name.to_string())
    }

    pub fn as_ref(&self) -> fontdb::Family {
        match &self {
            FamilyOwned::Name(name) => fontdb::Family::Name(name),
            FamilyOwned::Serif => fontdb::Family::Serif,
            FamilyOwned::SansSerif => fontdb::Family::SansSerif,
            FamilyOwned::Cursive => fontdb::Family::Cursive,
            FamilyOwned::Fantasy => fontdb::Family::Fantasy,
            FamilyOwned::Monospace => fontdb::Family::Monospace,
        }
    }
}

impl<'a> Into<fontdb::Family<'a>> for &'a FamilyOwned {
    fn into(self) -> fontdb::Family<'a> {
        self.as_ref()
    }
}

impl Into<String> for &FamilyOwned {
    fn into(self) -> String {
        match self {
            FamilyOwned::Name(name) => name.clone(),
            FamilyOwned::Serif => "serif".to_string(),
            FamilyOwned::SansSerif => "sans-serif".to_string(),
            FamilyOwned::Cursive => "cursive".to_string(),
            FamilyOwned::Fantasy => "fantasy".to_string(),
            FamilyOwned::Monospace => "monospace".to_string(),
        }
    }
}

impl From<&fontdb::Family<'_>> for FamilyOwned {
    fn from(value: &fontdb::Family) -> Self {
        match value {
            fontdb::Family::Name(name) => Self::Name(name.to_string()),
            fontdb::Family::Serif => Self::Serif,
            fontdb::Family::SansSerif => Self::SansSerif,
            fontdb::Family::Cursive => Self::Cursive,
            fontdb::Family::Fantasy => Self::Fantasy,
            fontdb::Family::Monospace => Self::Monospace,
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

/// Calculate line height and width given a font reference and a font size.
///
/// The calculation takes into account the font size and the font's metrics.
/// The line height is the sum of the ascent, descent, and leading of the font.
/// The width is the average width of the font.
///
/// The function returns a tuple of two values:
///
/// - The first value is the line height.
/// - The second value is the width, don't know when it is None.
pub(crate) fn calc_line_height_and_width(
    font_ref: skrifa::FontRef,
    font_size: f32,
) -> (f32, Option<f32>) {
    let settings: Vec<(&str, f32)> = Vec::new();
    let var_loc = font_ref.axes().location(settings.iter().copied());
    let font_metric = font_ref.metrics(skrifa::instance::Size::new(font_size), &var_loc);
    let line_height = font_metric.ascent - font_metric.descent + font_metric.leading;
    let width = font_metric.average_width;
    (line_height, width)
}
