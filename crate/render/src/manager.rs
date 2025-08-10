use crate::parley;
use crate::peniko;
use peniko::Color;

use crate::face::{Face, FaceError, FaceId, FamilyOwned};
use crate::map::FaceMap;

#[derive(Debug)]
pub struct FaceManager {
    pub default_line_height: f32,
    pub default_width: f32,
    faces: FaceMap,
}

impl FaceManager {
    pub fn new() -> anyhow::Result<Self> {
        let default_bg = Color::WHITE;
        let default_fg = Color::BLACK;
        let default_font_family = vec![
            FamilyOwned::Named("Fira Code".to_string()),
            FamilyOwned::Generic(parley::GenericFamily::SansSerif),
        ];

        let font_size = 24.0;
        let mut default_face = Face::new("default", default_fg, default_bg, font_size);
        default_face.font_family = Some(default_font_family);

        let mut cursor_face = default_face.clone();
        cursor_face.name = "cursor".to_string();
        cursor_face.foregroud_color = default_face.background_color;
        cursor_face.background_color = default_face.foregroud_color;

        // faces.insert(default_face.name.hash(), v)
        let mut faces = FaceMap::default();
        faces.insert(default_face);
        faces.insert(cursor_face);
        let facemap = FaceManager {
            faces,
            default_line_height: 0.,
            default_width: 0.,
        };

        Ok(facemap)
    }

    pub fn set_default_face(&mut self, face: Face) {
        self.faces.get_mut("default").map(|x| *x = face);
    }

    // pub fn default_face(&self) -> &RealizedFace {
    //     &self.realized.get("default").unwrap()
    // }

    // pub fn cursor_face(&self) -> &RealizedFace {
    //     &self.realized.get(&self.cursor_face_id()).unwrap()
    // }
}
