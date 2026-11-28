use bevy::ecs::component::Component;
use regex::Regex;
use serde_json::Value;
use std::collections::{HashMap, VecDeque};
use std::fs::File;
use std::io::BufReader;
use std::path::PathBuf;
use std::time::Duration;
use tiled::ObjectShape;

use crate::map::interactions::map_changing::load_tiled_map;
use crate::map::{is_object_layer, GridCords2D};

#[derive(Clone)]
pub struct SceneNode {
    id: String,
    scene: Scene,
}

impl SceneNode {
    pub fn make_scene_node(id: String, scene: Scene) -> Self {
        SceneNode { id, scene }
    }

    pub fn get_id(&self) -> &String {
        &self.id
    }

    pub fn get_scene(&self) -> &Scene {
        &self.scene
    }
}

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
pub enum SceneContents {
    ImageCutscene(PathBuf),
    MapCutscene(PathBuf, Vec<MapAction>),
}

#[derive(Debug, Clone, PartialEq)]
pub struct MapAction {
    map_instructions: VecDeque<MapInstruction>,
}
impl MapAction {
    pub fn get_instructions_mut(&mut self) -> &mut VecDeque<MapInstruction> {
        &mut self.map_instructions
    }

    pub fn get_instructions(&self) -> &VecDeque<MapInstruction> {
        &self.map_instructions
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum MapInstruction {
    Wait(Duration),
    Place(Character, MapLocation),
    Move(Character, MapPath),
    Loop(Character, MapPath),
    Read(String),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Character {
    name: String,
}

impl Character {
    pub fn new(name: String) -> Self {
        Self { name }
    }

    pub fn get_name(&self) -> &String {
        &self.name
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct MapLocation {
    name: String,
    cords: GridCords2D,
}
impl MapLocation {
    pub fn new(name: String) -> Self {
        // MapLocation's coordinates are set by another source
        // this default should be replaced using the setter
        let default_cords = GridCords2D::new(0, 0);

        Self {
            name,
            cords: default_cords,
        }
    }

    pub fn get_name(&self) -> &String {
        &self.name
    }

    pub fn get_cords(&self) -> &GridCords2D {
        &self.cords
    }

    pub fn set_cords(&mut self, new_cords: GridCords2D) {
        self.cords = new_cords
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct MapPath {
    name: String,
    map_path: Vec<GridCords2D>,
}
impl MapPath {
    pub fn new(name: String) -> Self {
        // MapPath's map_path is set by another source
        // this default should be replaced using the setter
        let default_map_path: Vec<GridCords2D> = Vec::new();

        Self {
            name,
            map_path: default_map_path,
        }
    }

    pub fn get_name(&self) -> &String {
        &self.name
    }

    pub fn get_path(&self) -> &Vec<GridCords2D> {
        &self.map_path
    }

    pub fn set_path(&mut self, new_map_path: Vec<GridCords2D>) {
        self.map_path = new_map_path;
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Dialogue {
    pub lines: Vec<Line>,
}

impl Dialogue {
    pub fn new() -> Self {
        Self { lines: Vec::new() }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Line {
    speaker_name: String,
    text: String,
    character_image: PathBuf,
}
impl Line {
    pub fn new(speaker_name: String, text: String, character_image: PathBuf) -> Self {
        Self {
            speaker_name,
            text,
            character_image,
        }
    }

    pub fn get_speaker_name(&self) -> &String {
        &self.speaker_name
    }

    pub fn get_text(&self) -> &String {
        &self.text
    }

    pub fn get_character_image(&self) -> &PathBuf {
        &self.character_image
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum SceneType {
    ImageCutscene,
    MapCutscene,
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

#[derive(Debug, Component, Clone)]
pub struct Act {
    scenes: Vec<Scene>,
    current_scene_idx: usize,
    scene_locations: HashMap<String, usize>,
    scene_connections: Vec<Vec<usize>>,
}
impl Act {
    pub fn new() -> Self {
        let scenes = Vec::new();
        let current_scene_idx = 0;
        let scene_locations = HashMap::new();
        let scene_connections = Vec::new();

        Self {
            scenes,
            current_scene_idx,
            scene_locations,
            scene_connections,
        }
    }

    pub fn get_current_scene(&self) -> &Scene {
        &self.scenes.get(self.current_scene_idx).expect(
            &format!(
                "get_current_scene: Scene {} does not exist in scenes. Did you call move_to_next_scene too many times?",
                self.current_scene_idx,
            )
        )
    }

    pub fn get_scene_by_title(&self, title: &String) -> &Scene {
        let found_scene_idx = self.scene_locations.get(title);
        let scene_index = found_scene_idx.expect(&format!(
            "get_scene: Scene with title '{}' not found",
            title
        ));

        &self.scenes[*scene_index]
    }

    pub fn get_scene_idx(&self, scene_to_find: &Scene) -> usize {
        let scene_location = self.scene_locations[&scene_to_find.get_title()];
        scene_location
    }

    pub fn get_current_scene_idx(&self) -> usize {
        self.current_scene_idx
    }

    pub fn get_scene_connections(&self, scene_to_check: &Scene) -> Vec<&Scene> {
        let checked_scene_idx = self.get_scene_idx(scene_to_check);

        let mut found_scene_connections = Vec::new();

        let checked_scene_connections = &self.scene_connections[checked_scene_idx];
        for connected_scene_idx in checked_scene_connections {
            let found_scene = &self.scenes[*connected_scene_idx];
            found_scene_connections.push(found_scene);
        }

        found_scene_connections
    }

    pub fn add_scene(&mut self, scene: Scene) {
        let scene_title = scene.get_title();

        if self.scene_locations.contains_key(&scene_title) {
            return;
        }

        let index_to_add_at = self.scenes.len();
        self.scene_locations.insert(scene_title, index_to_add_at);

        self.scene_connections.push(Vec::new());

        self.scenes.push(scene);
    }

    pub fn add_scene_connection(&mut self, first_scene: &Scene, second_scene: &Scene) {
        let first_scene_location = self.get_scene_idx(first_scene);
        let second_scene_location = self.get_scene_idx(second_scene);

        self.scene_connections[first_scene_location].push(second_scene_location);
    }

    pub fn set_to_scene(&mut self, next_scene_id: usize) {
        // TODO: Dynamically change scenes via scene connections + user input
        self.current_scene_idx = next_scene_id;
    }

    pub fn has_more_scenes(&self) -> bool {
        // TODO: Should check if the current scene has any valid connections,
        // a node with no connections being a dead end thus the end of the act
        self.current_scene_idx < self.scenes.len() - 1
    }
}

pub struct ActLoader {
    arcweave_act_json: Value,
    maps_folder: PathBuf,
}

impl ActLoader {
    pub fn new(act_file: PathBuf, maps_folder: PathBuf) -> Self {
        let arcweave_act_json = load_json_file(act_file);

        Self {
            arcweave_act_json,
            maps_folder,
        }
    }

    /// Converts an arcweave file into a list of Scenes
    pub fn read_act_from(&self) -> Act {
        let mut read_act = Act::new();

        // Make the first scene in the act
        let starting_scene_name = String::from("startingElement");
        let starting_scene = self.create_starting_scene(starting_scene_name);

        // Loop to add all scenes to the act
        // TODO:
        // We will need to track node visits to prevent
        // infinite loops once we have bi-directional edges
        let mut scenes_to_investigate = vec![starting_scene];
        while let Some(current_scene_node) = scenes_to_investigate.pop() {
            read_act.add_scene(current_scene_node.get_scene().clone());

            let next_scenes = self.create_connected_scenes(&current_scene_node);
            for next_scene in next_scenes {
                read_act.add_scene(next_scene.get_scene().clone());
                read_act
                    .add_scene_connection(current_scene_node.get_scene(), next_scene.get_scene());
                scenes_to_investigate.push(next_scene);
            }
        }

        read_act
    }

    /// Creates a SceneNode from the starting scene name
    fn create_starting_scene(&self, scene_name: String) -> SceneNode {
        let scene_value = self.arcweave_act_json.get(scene_name).unwrap();
        let id = get_string_from_json_value(scene_value);

        self.create_scene_from_id(id)
    }

    /// Creates a SceneNode from a given id
    fn create_scene_from_id(&self, id: String) -> SceneNode {
        let title = get_title_from_id(&self.arcweave_act_json, &id);
        let scene_type = self.get_scene_type_from_id(&id);
        let scene_contents = SceneContents::parse_from(
            &self.arcweave_act_json,
            &scene_type,
            &id,
            self.maps_folder.clone(),
        );

        let scene = Scene::make_scene(title, scene_type, scene_contents);
        SceneNode::make_scene_node(id, scene)
    }

    /// Gets an Arcweave nodes type name
    fn get_scene_type_from_id(&self, id: &String) -> SceneType {
        // Array(Vec<Value>)
        let components_list = self
            .arcweave_act_json
            .get("elements")
            .and_then(|elements| elements.get(&id))
            .and_then(|componenets| componenets.get("components"))
            .expect(&format!(
                "get_scene_type_from_id: Unable to get components list for item {}",
                id
            ));

        let component_id = components_list.as_array().unwrap().first().unwrap();

        let id_string = get_string_from_json_value(&component_id);

        let component_name = self
            .arcweave_act_json
            .get("components")
            .and_then(|component| component.get(id_string))
            .and_then(|name| name.get("name"))
            .expect(&format!(
                "get_scene_type_from_id: Unable to get component name for item {}",
                id
            ));

        let type_name = get_string_from_json_value(component_name);

        match type_name.as_str() {
            "Image Cutscene" => return SceneType::ImageCutscene,
            "Map Cutscene" => return SceneType::MapCutscene,
            _ => panic!(
                "get_scene_type_from_id: Unrecognized scene type found: {}",
                type_name
            ),
        }
    }

    /// Returns a list of SceneNodes connected to a given SceneNode
    fn create_connected_scenes(&self, current_scene_node: &SceneNode) -> Vec<SceneNode> {
        let mut connected_scenes = Vec::new();

        let current_scene_id = current_scene_node.get_id();

        let scene_connection_collection = self.get_list_of_scene_connections(current_scene_id);

        // For each connection, get the scene it connects to and add it to the final list
        for connection in scene_connection_collection {
            let connection_id = get_string_from_json_value(&connection);

            let target_scene_id = self.get_target_id(connection_id);
            let connected_scene = self.create_scene_from_id(target_scene_id);

            connected_scenes.push(connected_scene);
        }

        connected_scenes
    }

    /// Gets an Arcweave connection target
    fn get_target_id(&self, connection_id: String) -> String {
        let target_scene_id = self
            .arcweave_act_json
            .get("connections")
            .and_then(|connections| connections.get(&connection_id))
            .and_then(|connection| connection.get("targetid"))
            .expect(&format!(
                "create_connected_scenes: Unable to get connection targetid for item {}",
                connection_id
            ));

        get_string_from_json_value(target_scene_id)
    }

    /// Gets an Arcweave nodes list of outputs
    fn get_list_of_scene_connections(&self, current_scene_id: &String) -> Vec<Value> {
        // Get list of connections for this scene
        let scene_connections = self
            .arcweave_act_json
            .get("elements")
            .and_then(|elements| elements.get(&current_scene_id))
            .and_then(|element| element.get("outputs"))
            .expect(&format!(
                "create_connected_scenes: Unable to get scene outputs for item {}",
                current_scene_id
            ));
        self.get_vec_from_json_value(scene_connections)
    }

    fn get_vec_from_json_value(&self, json_value: &Value) -> Vec<Value> {
        json_value
            .as_array()
            .expect("Unable to convert value to array.")
            .clone()
    }
}

struct ImageCutsceneLoader {
    act: Value,
    scene_id: String,
}

impl ImageCutsceneLoader {
    pub fn new(act: Value, scene_id: String) -> Self {
        Self { act, scene_id }
    }

    fn get_image_cutscene(&self) -> SceneContents {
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

struct MapCutsceneLoader {
    act: Value,
    scene_id: String,
    maps_folder: PathBuf,
}

impl MapCutsceneLoader {
    pub fn new(act: Value, scene_id: String, maps_folder: PathBuf) -> Self {
        Self {
            act,
            scene_id,
            maps_folder,
        }
    }

    fn get_map_cutscene(&self) -> SceneContents {
        let map_path = self.get_map_path_from_id();

        let incomplete_map_actions = self.get_map_actions_from_id();

        let tiled_map = load_tiled_map(map_path.clone());
        let scene_name = get_title_from_id(&self.act, &self.scene_id);

        let finalized_map_actions =
            self.get_map_actions_from_map(incomplete_map_actions, tiled_map, scene_name);

        SceneContents::MapCutscene(map_path, finalized_map_actions)
    }

    fn get_map_path_from_id(&self) -> PathBuf {
        let content_value = self
            .act
            .get("elements")
            .and_then(|elements| elements.get(&self.scene_id))
            .and_then(|content| content.get("content"))
            .expect(&format!(
                "get_map_path_from_id: Unable to get content for item {}",
                self.scene_id
            ));

        let content_string = get_string_from_json_value(content_value);
        let regex = Regex::new(r#"data-id=\"([0-9a-f-]+)\""#).unwrap();

        let map_component_id = regex
            .captures(&content_string)
            .and_then(|cap| cap.get(1))
            .map(|m| m.as_str().to_string())
            .unwrap();

        let map_component_attributes_list = self
            .act
            .get("components")
            .and_then(|component| component.get(map_component_id))
            .and_then(|attributes| attributes.get("attributes"))
            .expect(&format!(
                "get_map_path_from_id: Unable to get component attribute id for item {}",
                self.scene_id
            ));

        let map_component_attribute = map_component_attributes_list
            .as_array()
            .unwrap()
            .first()
            .unwrap();

        let map_path_id = get_string_from_json_value(map_component_attribute);

        let map_path_value = self
            .act
            .get("attributes")
            .and_then(|attribute| attribute.get(map_path_id))
            .and_then(|value| value.get("value"))
            .and_then(|data| data.get("data"))
            .expect(&format!(
                "get_map_path_from_id: Unable to get attribute data for item {}",
                self.scene_id
            ));

        let map_path_name = get_string_from_json_value(map_path_value);

        // Need to prefix folder path
        //let folder_path = PathBuf::from("assets/map/");
        //let full_path = folder_path.join(map_path_name);

        let full_path = self.maps_folder.join(map_path_name);

        PathBuf::from(full_path)
    }

    /// This is called first and extracts all map actions from an Arcweave File
    /// without information from the map such as coordinates
    fn get_map_actions_from_id(&self) -> Vec<MapAction> {
        let content_value = self
            .act
            .get("elements")
            .and_then(|elements| elements.get(&self.scene_id))
            .and_then(|content| content.get("content"))
            .expect(&format!(
                "get_map_actions_from_id: Unable to get content for item {}",
                self.scene_id
            ));

        let content_string = get_string_from_json_value(content_value);

        // Strip HTML + other noise
        let cleaned_map_cutscene_content = self.strip_html_for_map_actions(content_string.as_str());

        // Send cleaned content to parse_map_actions
        let map_actions = self.parse_map_actions(cleaned_map_cutscene_content.as_str());

        map_actions
    }

    fn strip_html_for_map_actions(&self, input: &str) -> String {
        let remove_simple_tags = input
            .replace("<p>", "")
            .replace("</p>", "")
            .replace("</span>", "");

        let remove_span_tags = Regex::new(r#"<span[^>]*>"#)
            .unwrap()
            .replace_all(&remove_simple_tags, "")
            .to_string();

        let stripped_before_first_bracket = remove_span_tags
            .split_once('[')
            .map(|(_before, after)| format!("[{}", after))
            .unwrap_or(remove_span_tags);

        let remove_outer_whitespace = Regex::new(r"\]\s*\[")
            .unwrap()
            .replace_all(&stripped_before_first_bracket, "][")
            .to_string();

        remove_outer_whitespace
    }

    /// Takes a batch of map actions, each enclosed within brackets,
    /// and converts them into proper MapActions
    fn parse_map_actions(&self, map_cutscene_contents: &str) -> Vec<MapAction> {
        let mut collected_map_actions: Vec<MapAction> = Vec::new();

        let trimmed_map_cutscene_contents = map_cutscene_contents.trim_matches(['[', ']']);
        let split_map_cutscene_contents: Vec<&str> =
            trimmed_map_cutscene_contents.split("][").collect();

        for batch in split_map_cutscene_contents {
            let cleaned_batch = batch.replace("[", "").replace("]", "");
            let map_action = MapAction {
                map_instructions: self.parse_map_instructions(cleaned_batch.as_str()),
            };
            collected_map_actions.push(map_action);
        }

        collected_map_actions
    }

    /// Takes a batch of comma separated map instructions and
    /// converts them into their MapInstruction equivalent
    fn parse_map_instructions(&self, map_instruction_batch: &str) -> VecDeque<MapInstruction> {
        let mut parsed_map_instructions: VecDeque<MapInstruction> = VecDeque::new();

        let split_map_instruction_batch: Vec<&str> = map_instruction_batch.split(',').collect();

        for single_map_instruction in split_map_instruction_batch {
            let split_map_instruction: Vec<&str> =
                single_map_instruction.split_whitespace().collect();

            let instruction_action = split_map_instruction[1];

            match instruction_action {
                "@" => {
                    parsed_map_instructions.push_back(MapInstruction::Place(
                        Character::new(split_map_instruction[0].to_string()),
                        MapLocation::new(split_map_instruction[2].to_string()),
                    ));
                    continue;
                }
                ">" => {
                    parsed_map_instructions.push_back(MapInstruction::Move(
                        Character::new(split_map_instruction[0].to_string()),
                        MapPath::new(split_map_instruction[2].to_string()),
                    ));
                    continue;
                }
                "<->" => {
                    parsed_map_instructions.push_back(MapInstruction::Loop(
                        Character::new(split_map_instruction[0].to_string()),
                        MapPath::new(split_map_instruction[2].to_string()),
                    ));
                    continue;
                }
                _ => {}
            }

            let special_instruction = split_map_instruction[0];
            let instruction_duration = split_map_instruction[1];

            match special_instruction {
                "Wait" => {
                    let duration = self.str_to_duration(instruction_duration);
                    parsed_map_instructions.push_back(MapInstruction::Wait(duration));
                    continue;
                }
                "Read" => {
                    // Current issue: [0] is Read, [1] is Dialogue, [2] is Test
                    // because we're split on whitespace
                    //
                    // Options:
                    // Enforce no spaces, Bypass the strip to get the component ID
                    // Rebuild the string <- easiest & least ripples

                    // TODO: Simply rebild string here, the rest needs to move to where
                    // we're parcing the lines
                    // This section should just store the name of the dialogue to trigger

                    // Make helper to rebuild string, look up component by name, and return
                    // all info as a DialogueLine, then extract it below
                    //
                    // Get speaker name
                    // Get text
                    // Get character image
                    // Push all into the map instructions and continue
                }
                _ => panic!(
                    "parse_map_instructions: Unrecognized instruction found: {}",
                    special_instruction
                ),
            }
        }

        parsed_map_instructions
    }

    /// Takes an str in the format of: [number]s and returns a duration in seconds
    /// Example: "16s" would return a Duration of 16 seconds
    fn str_to_duration(&self, duration_str: &str) -> Duration {
        let trimmed_duration_str = duration_str.trim_end_matches("s").parse::<u64>().unwrap();
        let duration = Duration::from_secs(trimmed_duration_str);

        duration
    }

    /// This is called second and extracts all map information from a Tiled Map
    /// such as coordinates, returning a finalized collection of MapActions
    fn get_map_actions_from_map(
        &self,
        incomplete_map_actions: Vec<MapAction>,
        tiled_map: tiled::Map,
        scene_name: String,
    ) -> Vec<MapAction> {
        let tile_width = tiled_map.tile_width;
        let tile_height = tiled_map.tile_height;
        let mut complete_map_actions = Vec::new();

        for z in 0..tiled_map.layers().len() {
            let is_object_layer = is_object_layer(&tiled_map, z);
            if !is_object_layer {
                continue;
            }

            let layer = tiled_map
                .get_layer(z)
                .expect("get_map_actions_from_map: Failed to unwrap layer.");
            if layer.name != scene_name {
                continue;
            }

            let object_layer = layer
                .as_object_layer()
                .expect("get_map_actions_from_map: Failed to unwrap layer as object layer.");

            let actions_list = incomplete_map_actions.clone();

            for action in actions_list {
                let mut new_instructions = VecDeque::new();
                for instruction in action.get_instructions() {
                    match instruction {
                        MapInstruction::Place(character, map_location) => {
                            let placement_object = object_layer
                                .objects()
                                .find(|object| {
                                    object.user_type == "Placement"
                                        && object.name == *map_location.get_name()
                                })
                                .expect(&format!(
                                    "get_map_actions_from_map: No placement object with name {} found",
                                    map_location.get_name(),
                                ));

                            let new_x = (placement_object.x as u32 / tile_width) as usize;
                            let new_y = (placement_object.y as u32 / tile_height) as usize;

                            let new_cords = GridCords2D::new(new_x, new_y);

                            let mut new_map_location = map_location.clone();
                            new_map_location.set_cords(new_cords);

                            new_instructions.push_back(MapInstruction::Place(
                                character.clone(),
                                new_map_location,
                            ));
                        }
                        MapInstruction::Move(character, map_path) => {
                            let move_path_object = object_layer
                                .objects()
                                .find(|object| {
                                    object.user_type == "Path" && object.name == *map_path.get_name()
                                })
                                .expect(&format!(
                                    "get_map_actions_from_map: No placement object with name {} found",
                                    map_path.get_name(),
                                ));

                            if let ObjectShape::Polyline { points } = &move_path_object.shape {
                                let new_map_path_vec = self.get_path_from_points(
                                    move_path_object,
                                    points,
                                    tile_height,
                                    tile_width,
                                );

                                let mut new_map_path = map_path.clone();
                                new_map_path.set_path(new_map_path_vec);

                                new_instructions.push_back(MapInstruction::Move(
                                    character.clone(),
                                    new_map_path,
                                ));
                            }
                        }
                        MapInstruction::Loop(character, map_path) => {
                            let loop_path_object = object_layer
                                .objects()
                                .find(|object| {
                                    object.user_type == "Loop" && object.name == *map_path.get_name()
                                })
                                .expect(&format!(
                                    "get_map_actions_from_map: No looping object with name {} found",
                                    map_path.get_name(),
                                ));

                            if let ObjectShape::Polygon { points } = &loop_path_object.shape {
                                let new_map_path_vec = self.get_loop_from_points(
                                    loop_path_object,
                                    points,
                                    tile_height,
                                    tile_width,
                                );

                                let mut new_map_path = map_path.clone();
                                new_map_path.set_path(new_map_path_vec);

                                new_instructions.push_back(MapInstruction::Loop(
                                    character.clone(),
                                    new_map_path,
                                ));
                            }
                        }
                        MapInstruction::Wait(duration) => {
                            new_instructions.push_back(MapInstruction::Wait(*duration));
                        }
                        MapInstruction::Read(content) => {
                            new_instructions.push_back(MapInstruction::Read(content.clone()));
                        }
                    }
                }
                complete_map_actions.push(MapAction {
                    map_instructions: new_instructions,
                });
            }
        }
        complete_map_actions
    }

    fn get_path_from_points(
        &self,
        move_path_object: tiled::Object<'_>,
        points: &[(f32, f32)],
        tile_height: u32,
        tile_width: u32,
    ) -> Vec<GridCords2D> {
        let tile_width_float = tile_width as f32;
        let tile_height_float = tile_height as f32;

        let mut final_path = self.calculate_point_path(
            points,
            move_path_object,
            tile_width_float,
            tile_height_float,
        );

        // The final point is added to finish the path
        let last_point_x = (move_path_object.x + points[points.len() - 1].0) / tile_width_float;
        let last_point_y = (move_path_object.y + points[points.len() - 1].1) / tile_height_float;
        let last_point = GridCords2D::new(last_point_x as usize, last_point_y as usize);
        final_path.push(last_point);

        final_path
    }

    fn get_loop_from_points(
        &self,
        loop_path_object: tiled::Object<'_>,
        points: &[(f32, f32)],
        tile_height: u32,
        tile_width: u32,
    ) -> Vec<GridCords2D> {
        let tile_width_float = tile_width as f32;
        let tile_height_float = tile_height as f32;

        // A looping path is defined by ending where it began, so we append
        // the first point to the end to close the loop
        let mut new_points = points.to_vec();
        new_points.push(points[0]);
        let new_points_slice = &new_points[..];

        let final_path = self.calculate_point_path(
            new_points_slice,
            loop_path_object,
            tile_width_float,
            tile_height_float,
        );

        final_path
    }

    fn calculate_point_path(
        &self,
        points: &[(f32, f32)],
        move_path_object: tiled::Object<'_>,
        tile_width: f32,
        tile_height: f32,
    ) -> Vec<GridCords2D> {
        let origin_x = move_path_object.x;
        let origin_y = move_path_object.y;
        let mut final_path = Vec::new();

        let line_segments = points.len() - 1;
        for i in 0..line_segments {
            let from_point_x = (origin_x + points[i].0) / tile_width;
            let from_point_y = (origin_y + points[i].1) / tile_height;
            let from_point = GridCords2D::new(from_point_x as usize, from_point_y as usize);

            let to_point_x = (origin_x + points[i + 1].0) / tile_width;
            let to_point_y = (origin_y + points[i + 1].1) / tile_height;
            let to_point = GridCords2D::new(to_point_x as usize, to_point_y as usize);

            let x_diff = to_point.get_x() as isize - from_point.get_x() as isize;
            let y_diff = to_point.get_y() as isize - from_point.get_y() as isize;

            let absolute_x_diff = x_diff.abs();
            let absolute_y_diff = y_diff.abs();

            if absolute_x_diff > 0 {
                if x_diff > 0 {
                    // pos x movement
                    for i in 0..absolute_x_diff {
                        let tile =
                            GridCords2D::new(from_point.get_x() + i as usize, from_point.get_y());
                        final_path.push(tile);
                    }
                } else if x_diff < 0 {
                    // neg x movement
                    for i in 0..absolute_x_diff {
                        let tile =
                            GridCords2D::new(from_point.get_x() - i as usize, from_point.get_y());
                        final_path.push(tile);
                    }
                }
            } else if absolute_y_diff > 0 {
                if y_diff > 0 {
                    // pos y movement
                    for i in 0..absolute_y_diff {
                        let tile =
                            GridCords2D::new(from_point.get_x(), from_point.get_y() + i as usize);
                        final_path.push(tile);
                    }
                } else if y_diff < 0 {
                    // neg y movement
                    for i in 0..absolute_y_diff {
                        let tile =
                            GridCords2D::new(from_point.get_x(), from_point.get_y() - i as usize);
                        final_path.push(tile);
                    }
                }
            }
        }
        final_path
    }
}

pub fn parse_dialogue(json_file: PathBuf, dialogue_name: String) -> Option<Dialogue> {
    let loaded_json = load_json_file(json_file);

    // Go to components and search for component with dialogue_name
    // From this component we get the attributes value/id which is the text's id
    let components = loaded_json
        .get("components")
        .and_then(|found_components| found_components.as_object())?;
    let mut text_id = None;
    for (_, component) in components {
        if component.get("name").and_then(|name| name.as_str()) == Some(&dialogue_name) {
            if let Some(attribute) = component.get("attributes").and_then(|a| a.as_array()) {
                if let Some(first_attribute) = attribute.first() {
                    if let Some(attribute_id) = first_attribute.as_str() {
                        text_id = Some(attribute_id.to_string());
                        break;
                    }
                }
            }
        }
    }

    let text_id = match text_id {
        Some(id) => id,
        None => return None,
    };

    // Under the attributes list we use this id to find our dialogue and extract its data as a single chunk
    let dialogue_raw = loaded_json
        .get("attributes")?
        .get(&text_id)?
        .get("value")?
        .get("data")?
        .as_str()?;

    // We strip <p> and </p> tags
    let dialogue_stripped = dialogue_raw.replace("<p>", "").replace("</p>", "");

    // We then take this data and split it on [ to get our indivual lines (first spot will be empty, trim that)
    let mut dialogue = Dialogue::new();
    for part in dialogue_stripped.split('[').skip(1) {
        let line_str = part.trim().to_string();
        if line_str.is_empty() {
            continue;
        }

        if let Some(line) = parse_dialogue_line(line_str, &loaded_json) {
            dialogue.lines.push(line);
        }
    }

    Some(dialogue)
}

fn parse_dialogue_line(line: String, json: &Value) -> Option<Line> {
    // Split on ]
    let parts: Vec<&str> = line.split(']').collect();
    if parts.len() < 2 {
        return None;
    }

    // The second half is our text, nice and clean already, store this as-is
    // The first half needs further processing
    let text = parts[1].trim().to_string();
    let first_part = parts[0];

    // Extract data-label, the first word of this is our speaker name (we're enforcing this)
    let label_regex = Regex::new(r#"data-label="([^"]*)"#).ok()?;
    let data_label = label_regex.captures(first_part)?.get(1)?.as_str();
    let speaker_name = data_label.split_whitespace().next()?.to_string();

    // Find component with full data-label
    let components = json.get("components")?.as_object()?;
    let mut component_id = None;
    for (id, component) in components {
        if component.get("name").and_then(|n| n.as_str()) == Some(&data_label) {
            component_id = Some(id.clone());
            break;
        }
    }

    let component_id = component_id?;
    let component = components.get(&component_id)?;

    // Dig into this component; assets->cover->id
    let image_id = component.get("assets")?.get("cover")?.get("id")?.as_str()?;

    // In assets find asset with this id and extract name, this is our image file name
    let image_file_name = json.get("assets")?.get(image_id)?.get("name")?.as_str()?;

    Some(Line::new(
        speaker_name,
        text,
        PathBuf::from(image_file_name.to_string()),
    ))
}

/// Modified version of from_reader example of serde_json
fn load_json_file(act_file: PathBuf) -> Value {
    let file = File::open(act_file.clone()).expect("load_json_file: Unable to open file");
    let reader = BufReader::new(file);

    let json_value = serde_json::from_reader(reader)
        .expect("load_json_file: Unable to parse JSON file passed in.");

    json_value
}

fn get_string_from_json_value(json_value: &Value) -> String {
    json_value
        .as_str()
        .expect("Unable to convert value to string.")
        .to_string()
}

/// Gets an Arcweave nodes title
fn get_title_from_id(act: &Value, id: &String) -> String {
    let title_value = act
        .get("elements")
        .and_then(|elements| elements.get(&id))
        .and_then(|element| element.get("title"))
        .expect(&format!(
            "get_title_from_id: Unable to get scene title for item {}",
            id
        ));

    let title = get_string_from_json_value(title_value);

    // These titles have html tags which need to be stripped
    strip_html_tags_simple(title)
}

/// Removes HTML tags added by Arcweave | ex. <p>text<\/p>
pub fn strip_html_tags_simple(line: String) -> String {
    // Create a regex to match HTML tags
    let regex = Regex::new(r"<[^>]*>").unwrap();

    // Replace HTML tags with the empty string
    let cleaned_line = regex.replace_all(&line, "");

    // Turn the line back into a String
    cleaned_line.to_string()
}
