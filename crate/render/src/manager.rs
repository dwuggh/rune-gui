use std::collections::HashMap;
use std::hash::BuildHasher;

use peniko::Color;

use crate::face::{calc_line_height_and_width, Face, FaceError, FaceId, FamilyOwned, RealizedFace};
use crate::font::FontSystem;
use crate::map::FaceMap;



#[derive(Debug)]
pub struct FaceManager {
    pub default_line_height: f32,
    pub default_width: f32,
    faces: FaceMap,
    realized: HashMap<FaceId, RealizedFace>,
}

impl FaceManager {
    pub fn new(font_system: &mut FontSystem) -> anyhow::Result<Self> {
        let default_bg = Color::WHITE;
        let default_fg = Color::BLACK;
        let default_font_family = vec![
            FamilyOwned::SansSerif,
            FamilyOwned::Name("Fira Code".to_string()),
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
        let mut facemap = FaceManager {
            faces,
            default_line_height: 0.,
            default_width: 0.,
            realized: HashMap::new(),
        };
        // let realized_default_face = facemap.get_realized(default_face_id, font_system)?;
        // let realized_cursor_face = facemap.get_realized(cursor_face_id, font_system)?;
        // let (default_line_height, width) =
        //     calc_line_height_and_width(realized_default_face.font()?.to_ref(), font_size);
        // facemap.realized.insert(default_face_id, realized_default_face);
        // facemap.realized.insert(cursor_face_id, realized_cursor_face);
        // facemap.default_line_height = default_line_height;
        // facemap.default_width = width.unwrap_or(10.);

        Ok(facemap)
    }

    pub fn set_default_face(&mut self, face: Face) {
        self.faces.get_mut("default").map(|x| *x = face);
    }

    pub fn default_face(&self) -> &RealizedFace {
        &self.realized.get("default").unwrap()
    }

    pub fn cursor_face(&self) -> &RealizedFace {
        &self.realized.get(&self.cursor_face_id()).unwrap()
    }

    pub fn default_face_id(&self) -> FaceId {
        self.default_face_id
    }

    pub fn cursor_face_id(&self) -> FaceId {
        FaceId(1)
    }

    pub fn get_unrealized(&self, mut id: FaceId) -> anyhow::Result<&Face> {
        if id.0 == 0 {
            id.0 = self.default_face_id.0;
        }
        self.faces.get(&id).ok_or(FaceError::NotFound.into())
    }

    pub fn get_realized(
        &self,
        id: FaceId,
        font_system: &mut FontSystem,
    ) -> anyhow::Result<RealizedFace> {
        // TODO check cache's validity
        if let Some(face) = self.realized.get(&id) {
            return Ok(face.clone());
        } else {
            match self.faces.get(&id) {
                Some(f) => {
                    let f = f.realize(font_system, &self);
                    Ok(f)
                }
                None => Err(FaceError::NotFound.into()),
            }
        }
    }

    fn get_id_from_name(&self, name: &str) -> FaceId {
        let id = self.faces.hasher().hash_one(name);
        FaceId(id)
    }

    pub fn insert(&mut self, face: Face) -> FaceId {
        let id = self.get_id_from_name(&face.name);
        self.faces.insert(id, face);
        id
    }
}