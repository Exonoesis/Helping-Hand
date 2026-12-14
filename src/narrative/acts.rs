use bevy::ecs::component::Component;
use regex::Regex;
use serde_json::Value;
use std::collections::{HashMap, VecDeque};
use std::fs::File;
use std::io::BufReader;
use std::path::PathBuf;

use crate::scenes::map_cutscenes::MapInstruction;
use crate::scenes::{Scene, SceneContents, SceneType};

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
pub enum Instruction {
    Map(MapInstruction),
}
impl Instruction {
    pub fn new_map_instruction(map_instruction: MapInstruction) -> Self {
        Self::Map(map_instruction)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Action {
    instructions: VecDeque<Instruction>,
}
impl Action {
    pub fn new(instructions: VecDeque<Instruction>) -> Self {
        Self { instructions }
    }

    pub fn get_instructions_mut(&mut self) -> &mut VecDeque<Instruction> {
        &mut self.instructions
    }

    pub fn get_instructions(&self) -> &VecDeque<Instruction> {
        &self.instructions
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

#[derive(Debug, Clone, PartialEq)]
pub struct Dialogue {
    pub lines: Vec<Line>,
}

impl Dialogue {
    pub fn new(lines: Vec<Line>) -> Self {
        Self { lines }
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

pub fn parse_dialogue(json_file: PathBuf, dialogue_name: String) -> Option<Dialogue> {
    let loaded_json = load_json_file(json_file);

    let Some(dialogue_raw) = get_raw_dialogue(&loaded_json, dialogue_name) else {
        return None;
    };

    let cleaned_dialogue = clean_dialogue(dialogue_raw);

    let mut lines = Vec::new();
    for line in cleaned_dialogue {
        lines.push(parse_dialogue_line(&line, &loaded_json)?);
    }

    Some(Dialogue::new(lines))
}

fn get_raw_dialogue(json: &Value, dialogue_name: String) -> Option<&str> {
    let text_id = json
        .get("components")
        .and_then(|components| components.as_object())
        .and_then(|components| {
            components
                .iter()
                .find_map(|(_, component)| dialog_text_id_from_component(component, &dialogue_name))
        })?;

    let dialogue_raw = json
        .get("attributes")?
        .get(&text_id)?
        .get("value")?
        .get("data")?
        .as_str()?;

    Some(dialogue_raw)
}

fn dialog_text_id_from_component(component: &Value, dialogue_name: &str) -> Option<String> {
    if component.get("name").and_then(Value::as_str) != Some(dialogue_name) {
        return None;
    }

    Some(
        component
            .get("attributes")?
            .as_array()?
            .first()?
            .as_str()?
            .to_string(),
    )
}

fn clean_dialogue(dialogue_raw: &str) -> Vec<String> {
    let dialogue_stripped = dialogue_raw.replace("<p>", "").replace("</p>", "");
    let dialogue_final: Vec<String> = dialogue_stripped
        .split('[')
        .skip(1)
        .map(|s| s.trim().to_string())
        .collect();
    dialogue_final
}

fn parse_dialogue_line(line: &str, json: &Value) -> Option<Line> {
    let parts = split_dialogue_line(&line)?;

    let text = parts[1].trim().to_string();

    let cleaned_label = clean_label(parts[0])?;

    let speaker_name = get_speaker_name(cleaned_label)?;
    let character_image = get_character_image(json, cleaned_label)?;

    Some(Line::new(
        speaker_name,
        text,
        PathBuf::from(character_image),
    ))
}

fn split_dialogue_line(line: &str) -> Option<Vec<&str>> {
    let parts: Vec<&str> = line.split(']').collect();
    if parts.len() < 2 {
        return None;
    }

    Some(parts)
}

fn get_speaker_name(cleaned_label: &str) -> Option<String> {
    let speaker_name = cleaned_label.split_whitespace().next()?.to_string();

    Some(speaker_name)
}

fn clean_label(character_label: &str) -> Option<&str> {
    let label_regex = Regex::new(r#"data-label="([^"]*)"#).ok()?;
    let label = label_regex.captures(character_label)?.get(1)?.as_str();

    Some(label)
}

fn get_character_image(json: &Value, label: &str) -> Option<String> {
    let components = json.get("components")?.as_object()?;
    let mut component_id = None;
    for (id, component) in components {
        if component.get("name").and_then(|n| n.as_str()) == Some(&label) {
            component_id = Some(id.clone());
            break;
        }
    }

    let component_id = component_id?;
    let component = components.get(&component_id)?;

    let image_id = component.get("assets")?.get("cover")?.get("id")?.as_str()?;
    let image_file_name = json.get("assets")?.get(image_id)?.get("name")?.as_str()?;

    Some(image_file_name.to_string())
}

/// Modified version of from_reader example of serde_json
fn load_json_file(act_file: PathBuf) -> Value {
    let file = File::open(act_file.clone()).expect("load_json_file: Unable to open file");
    let reader = BufReader::new(file);

    let json_value = serde_json::from_reader(reader)
        .expect("load_json_file: Unable to parse JSON file passed in.");

    json_value
}

pub fn get_string_from_json_value(json_value: &Value) -> String {
    json_value
        .as_str()
        .expect("Unable to convert value to string.")
        .to_string()
}

/// Gets an Arcweave nodes title
pub fn get_title_from_id(act: &Value, id: &String) -> String {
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
