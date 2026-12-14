use std::path::PathBuf;

use serde_json::Value;

use crate::{adapters::arcweave::get_string_from_json_value, scenes::SceneContents};

pub struct ImageCutsceneLoader {
    act: Value,
    scene_id: String,
}

impl ImageCutsceneLoader {
    pub fn new(act: Value, scene_id: String) -> Self {
        Self { act, scene_id }
    }

    pub fn get_image_cutscene(&self) -> SceneContents {
        let image_id = self.get_scene_image_id();
        let image_name = self.get_image_from_id(image_id);
        let image_path = PathBuf::from(image_name);

        SceneContents::ImageCutscene(image_path)
    }

    /// Gets an Arcweave nodes image id
    fn get_scene_image_id(&self) -> String {
        let image_id_value = self
            .act
            .get("elements")
            .and_then(|elements| elements.get(&self.scene_id))
            .and_then(|element| element.get("assets"))
            .and_then(|assets| assets.get("cover"))
            .and_then(|cover| cover.get("id"))
            .expect(&format!(
                "get_scene_image_id: Unable to get scene image id for item {}",
                self.scene_id
            ));

        get_string_from_json_value(image_id_value)
    }

    /// Gets an Arcweave nodes image name | ex. Image1.png
    fn get_image_from_id(&self, image_id: String) -> String {
        let image_value = self
            .act
            .get("assets")
            .and_then(|assets| assets.get(&image_id))
            .and_then(|name| name.get("name"))
            .expect(&format!(
                "get_image_from_id: Unable to get image id for item {}",
                image_id
            ));

        get_string_from_json_value(image_value)
    }
}
