use std::{collections::VecDeque, path::PathBuf, time::Duration};

use regex::Regex;
use serde_json::Value;

use crate::{
    adapters::{
        arcweave::{get_string_from_json_value, get_title_from_id},
        tiled::{get_map_actions_from_map, load_tiled_map},
    },
    map::GridCords2D,
    narrative::acts::{Action, Instruction},
    scenes::SceneContents,
};

pub struct MapCutsceneLoader {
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

    pub fn get_map_cutscene(&self) -> SceneContents {
        let map_path = self.get_map_path_from_id();

        let incomplete_map_actions = self.get_map_actions_from_id();

        let tiled_map = load_tiled_map(map_path.clone());
        let scene_name = get_title_from_id(&self.act, &self.scene_id);

        let finalized_map_actions =
            get_map_actions_from_map(incomplete_map_actions, tiled_map, scene_name);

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

        let full_path = self.maps_folder.join(map_path_name);

        PathBuf::from(full_path)
    }

    /// This is called first and extracts all map actions from an Arcweave File
    /// without information from the map such as coordinates
    fn get_map_actions_from_id(&self) -> Vec<Action> {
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
    fn parse_map_actions(&self, map_cutscene_contents: &str) -> Vec<Action> {
        let mut collected_map_actions: Vec<Action> = Vec::new();

        let trimmed_map_cutscene_contents = map_cutscene_contents.trim_matches(['[', ']']);
        let split_map_cutscene_contents: Vec<&str> =
            trimmed_map_cutscene_contents.split("][").collect();

        for batch in split_map_cutscene_contents {
            let cleaned_batch = batch.replace("[", "").replace("]", "");
            let map_action = Action::new(self.parse_map_instructions(cleaned_batch.as_str()));
            collected_map_actions.push(map_action);
        }

        collected_map_actions
    }

    /// Takes a batch of comma separated map instructions and
    /// converts them into their MapInstruction equivalent
    fn parse_map_instructions(&self, map_instruction_batch: &str) -> VecDeque<Instruction> {
        let mut parsed_map_instructions: VecDeque<Instruction> = VecDeque::new();

        let split_map_instruction_batch: Vec<&str> = map_instruction_batch.split(',').collect();

        for single_map_instruction in split_map_instruction_batch {
            let split_map_instruction: Vec<&str> =
                single_map_instruction.split_whitespace().collect();

            let instruction_action = split_map_instruction[1];

            match instruction_action {
                "@" => {
                    let placement = MapInstruction::Place(
                        Character::new(split_map_instruction[0].to_string()),
                        MapLocation::new(split_map_instruction[2].to_string()),
                    );
                    let map_instruction = Instruction::new_map_instruction(placement);

                    parsed_map_instructions.push_back(map_instruction);
                    continue;
                }
                ">" => {
                    let movement = MapInstruction::Move(
                        Character::new(split_map_instruction[0].to_string()),
                        MapPath::new(split_map_instruction[2].to_string()),
                    );
                    let map_instruction = Instruction::new_map_instruction(movement);

                    parsed_map_instructions.push_back(map_instruction);
                    continue;
                }
                "<->" => {
                    let looping = MapInstruction::Loop(
                        Character::new(split_map_instruction[0].to_string()),
                        MapPath::new(split_map_instruction[2].to_string()),
                    );

                    let map_instruction = Instruction::new_map_instruction(looping);

                    parsed_map_instructions.push_back(map_instruction);
                    continue;
                }
                _ => {}
            }

            let special_instruction = split_map_instruction[0];
            let instruction_duration = split_map_instruction[1];

            match special_instruction {
                "Wait" => {
                    let duration = self.str_to_duration(instruction_duration);
                    let wait = MapInstruction::Wait(duration);

                    let map_instruction = Instruction::new_map_instruction(wait);

                    parsed_map_instructions.push_back(map_instruction);
                    continue;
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
}

#[derive(Debug, Clone, PartialEq)]
pub enum MapInstruction {
    Wait(Duration),
    Place(Character, MapLocation),
    Move(Character, MapPath),
    Loop(Character, MapPath),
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
