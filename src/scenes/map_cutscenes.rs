use std::{collections::VecDeque, path::PathBuf, time::Duration};

use regex::Regex;
use serde_json::Value;
use tiled::ObjectShape;

use crate::{
    map::{interactions::map_changing::load_tiled_map, is_object_layer, GridCords2D},
    narrative::acts::{get_string_from_json_value, get_title_from_id, Action, Instruction},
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

    /// This is called second and extracts all map information from a Tiled Map
    /// such as coordinates, returning a finalized collection of MapActions
    fn get_map_actions_from_map(
        &self,
        incomplete_map_actions: Vec<Action>,
        tiled_map: tiled::Map,
        scene_name: String,
    ) -> Vec<Action> {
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
                        Instruction::Map(map_instruction) => match map_instruction {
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

                                let map_instruction =
                                    MapInstruction::Place(character.clone(), new_map_location);
                                let instruction = Instruction::new_map_instruction(map_instruction);

                                new_instructions.push_back(instruction);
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

                                    let map_instruction =
                                        MapInstruction::Move(character.clone(), new_map_path);
                                    let instruction =
                                        Instruction::new_map_instruction(map_instruction);

                                    new_instructions.push_back(instruction);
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

                                    let map_instruction =
                                        MapInstruction::Loop(character.clone(), new_map_path);
                                    let instruction =
                                        Instruction::new_map_instruction(map_instruction);

                                    new_instructions.push_back(instruction);
                                }
                            }
                            MapInstruction::Wait(duration) => {
                                let map_instruction = MapInstruction::Wait(*duration);
                                let instruction = Instruction::new_map_instruction(map_instruction);

                                new_instructions.push_back(instruction);
                            }
                        },
                        /*_ => {
                            new_instructions.push_back(instruction.clone());
                        }*/
                    }
                }
                complete_map_actions.push(Action::new(new_instructions));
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
