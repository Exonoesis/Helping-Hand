use std::path::PathBuf;

use serde_json::Value;

use crate::{
    narrative::acts::MapAction,
    scenes::{image_cutscenes::ImageCutsceneLoader, map_cutscenes::MapCutsceneLoader},
};

pub mod image_cutscenes;
pub mod map_cutscenes;

#[derive(Debug, Clone, PartialEq)]
pub struct Scene {
    title: String,
    scene_type: SceneType,
    contents: SceneContents,
}
impl Scene {
    pub fn make_scene(title: String, scene_type: SceneType, scene_contents: SceneContents) -> Self {
        Scene {
            title,
            scene_type,
            contents: scene_contents,
        }
    }

    pub fn get_title(&self) -> String {
        self.title.clone()
    }

    pub fn get_contents(&self) -> &SceneContents {
        &self.contents
    }

    pub fn get_type(&self) -> &SceneType {
        &self.scene_type
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum SceneType {
    ImageCutscene,
    MapCutscene,
}

#[derive(Debug, Clone, PartialEq)]
pub enum SceneContents {
    ImageCutscene(PathBuf),
    MapCutscene(PathBuf, Vec<MapAction>),
}
impl SceneContents {
    pub fn get_image_path(&self) -> &PathBuf {
        if let SceneContents::ImageCutscene(path) = self {
            return path;
        }

        panic!("get_image_path: This was called on a Scene that isn't an Image Cutscene.");
    }

    pub fn get_map_path(&self) -> &PathBuf {
        if let SceneContents::MapCutscene(path, _) = self {
            return path;
        }

        panic!("get_map_path: This was called on a Scene that isn't an Map Cutscene.");
    }

    pub fn get_map_actions(&self) -> &Vec<MapAction> {
        if let SceneContents::MapCutscene(_, actions) = self {
            return actions;
        }

        panic!("get_map_actions: This was called on a Scene that isn't an Map Cutscene.");
    }

    pub fn parse_from(
        arcweave_act_json: &Value,
        scene_type: &SceneType,
        scene_id: &String,
        maps_folder: PathBuf,
    ) -> SceneContents {
        match scene_type {
            SceneType::ImageCutscene => {
                let image_cutscene_loader =
                    ImageCutsceneLoader::new(arcweave_act_json.clone(), scene_id.clone());
                return image_cutscene_loader.get_image_cutscene();
            }
            SceneType::MapCutscene => {
                let map_cutscene_loader = MapCutsceneLoader::new(
                    arcweave_act_json.clone(),
                    scene_id.clone(),
                    maps_folder,
                );
                return map_cutscene_loader.get_map_cutscene();
            }
        }
    }
}
