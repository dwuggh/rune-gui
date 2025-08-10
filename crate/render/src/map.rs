use std::hash::BuildHasher;

use fxhash::FxHashMap;

use crate::face::{Face, FaceId};

/// a wrapper of hashmap of faces, with ID generation.
#[derive(Debug, Clone, Default)]
pub struct FaceMap {
    inner: FxHashMap<FaceId, Face>,
}

impl FaceMap {
    pub fn insert(&mut self, face: Face) -> Option<Face> {
        let id = self.get_id_from_name(&face.name);
        self.inner.insert(id, face)
    }

    pub fn get_id_from_name(&self, name: &str) -> FaceId {
        let id = self.inner.hasher().hash_one(name);
        FaceId(id)
    }

    pub fn get(&self, name: &str) -> Option<&Face> {
        let id = self.get_id_from_name(name);
        self.inner.get(&id)
    }

    pub fn get_mut(&mut self, name: &str) -> Option<&mut Face> {
        let id = self.get_id_from_name(name);
        self.inner.get_mut(&id)
    }
}
