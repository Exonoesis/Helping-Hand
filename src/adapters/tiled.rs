use std::{
    collections::{HashMap, VecDeque},
    path::PathBuf,
};

use tiled::{Loader, Map, Object, ObjectShape, PropertyValue};

use crate::{
    map::{
        interactions::interactives::{InteractiveMarker, InteractiveType},
        GridCords2D, GridCords3D, GridDimensions, PxCords, PxDimensions, Tile, TileTexture,
    },
    narrative::acts::{Action, Instruction},
    scenes::map_cutscenes::MapInstruction,
};

#[derive(Debug)]
pub struct Tilemap {
    tiled_tiles: Vec<Tile>,
    grid_dimensions: GridDimensions,
    px_dimensions: PxDimensions,
}
impl Tilemap {
    pub fn from_tiled(tiled_map: &Map) -> Self {
        let num_layers = tiled_map.layers().len() as u32;

        let px_dimensions = Self::get_map_in_px(&tiled_map);
        let mut tiled_tiles = get_environmental_tiles(&tiled_map);
        let found_player = get_player(&tiled_map);
        let npcs = get_npcs(tiled_map);

        // There exist map cutscenes. Some map cutscenes can not have a
        // player on it, such as showing something that happened in the past
        // with unrelated characters.
        if let Some(player) = found_player {
            tiled_tiles.push(player);
        }

        tiled_tiles.extend(npcs);

        let num_rows = get_num_rows_from_map(&tiled_tiles);
        let num_columns = get_num_columns_from_map(&tiled_tiles);
        let grid_dimensions = GridDimensions::new(num_columns, num_rows, num_layers);

        Self {
            tiled_tiles,
            grid_dimensions,
            px_dimensions,
        }
    }

    pub fn get_tiles(&self) -> &Vec<Tile> {
        &self.tiled_tiles
    }

    pub fn get_grid_dimensions(&self) -> &GridDimensions {
        &self.grid_dimensions
    }

    pub fn get_px_dimensions(&self) -> &PxDimensions {
        &self.px_dimensions
    }

    pub fn tiles_overlap(&self, first_tile_index: usize, second_tile_index: usize) -> bool {
        let first_tile_px_position = &self.tiled_tiles[first_tile_index].get_px_cords();
        let second_tile_px_position = &self.tiled_tiles[second_tile_index].get_px_cords();

        first_tile_px_position.get_x() == second_tile_px_position.get_x()
            && first_tile_px_position.get_y() == second_tile_px_position.get_y()
    }

    fn get_map_in_px(tiled_map: &Map) -> PxDimensions {
        PxDimensions::new(
            tiled_map.width * tiled_map.tile_width,
            tiled_map.height * tiled_map.tile_height,
        )
    }

    pub fn get_players(&self) -> Vec<&Tile> {
        let mut found_players = Vec::new();

        for tile in &self.tiled_tiles {
            if let Some(tile_type) = tile.get_properties().get("type") {
                if tile_type == "Player" {
                    found_players.push(tile);
                }
            }
        }

        found_players
    }
}
impl Default for Tilemap {
    fn default() -> Self {
        Self {
            tiled_tiles: Vec::new(),
            grid_dimensions: GridDimensions::new(0, 0, 0),
            px_dimensions: PxDimensions::new(0, 0),
        }
    }
}

/// Returns a loaded Tiled map.
pub fn load_tiled_map(map_location: PathBuf) -> Map {
    let mut loader = Loader::new();
    loader.load_tmx_map(map_location).unwrap()
}

pub fn is_tile_layer(tiled_map: &Map, idx: usize) -> bool {
    let found_tile_layer = tiled_map.get_layer(idx).unwrap().as_tile_layer();

    found_tile_layer.is_some()
}

pub fn is_object_layer(tiled_map: &Map, idx: usize) -> bool {
    let found_object_layer = tiled_map.get_layer(idx).unwrap().as_object_layer();

    found_object_layer.is_some()
}

pub fn get_tile_texture(object: &Object) -> TileTexture {
    let tile = object
        .get_tile()
        .expect("get_player_tile_texture: Player does not have a tile.");
    let sprite_index = tile.id() as usize;
    let spritesheet = tile.get_tileset().image.clone().unwrap().source;
    let spritesheet_px_width = tile.get_tileset().image.as_ref().unwrap().width as u32;
    let spritesheet_px_height = tile.get_tileset().image.as_ref().unwrap().height as u32;

    TileTexture::new(
        spritesheet,
        sprite_index,
        PxDimensions::new(spritesheet_px_width, spritesheet_px_height),
    )
}

fn get_environmental_tiles(tiled_map: &Map) -> Vec<Tile> {
    let tile_width = tiled_map.tile_width;
    let tile_height = tiled_map.tile_height;

    let map_width = tiled_map.width;
    let map_height = tiled_map.height;

    let mut tiles = Vec::new();

    for z in 0..tiled_map.layers().len() {
        let is_tile_layer = is_tile_layer(&tiled_map, z);
        if !is_tile_layer {
            continue;
        }

        for y in 0..map_height {
            for x in 0..map_width {
                let tile_dimensions = PxDimensions::new(tile_width, tile_height);
                let px_cords = PxCords::new_u32(x * tile_width, y * tile_height, z);
                let grid_cords = GridCords3D::new_u32(x, y, z);
                let tile_texture = get_environmental_tile_texture(&tiled_map, x, y, z);
                let tile_properties = get_environmental_tile_properties(&tiled_map, x, y, z);

                let tile = Tile::new(
                    tile_dimensions,
                    px_cords,
                    grid_cords,
                    tile_texture,
                    tile_properties,
                );
                tiles.push(tile);
            }
        }
    }

    tiles
}

pub fn get_environmental_tile_texture(
    tiled_map: &Map,
    x_grid_cord: u32,
    y_grid_cord: u32,
    layer_num: usize,
) -> Option<TileTexture> {
    let tile_layer = tiled_map
        .get_layer(layer_num)
        .unwrap()
        .as_tile_layer()
        .unwrap();

    if let Some(tile) = tile_layer.get_tile(x_grid_cord as i32, y_grid_cord as i32) {
        tile_layer
            .get_tile(x_grid_cord as i32, y_grid_cord as i32)
            .unwrap();

        let sprite_index = tile.id() as usize;
        let spritesheet = tile.get_tileset().image.clone().unwrap().source;
        let spritesheet_px_width = tile.get_tileset().image.as_ref().unwrap().width as u32;
        let spritesheet_px_height = tile.get_tileset().image.as_ref().unwrap().height as u32;

        Some(TileTexture::new(
            spritesheet,
            sprite_index,
            PxDimensions::new(spritesheet_px_width, spritesheet_px_height),
        ))
    } else {
        None
    }
}

pub fn get_environmental_tile_properties(
    tiled_map: &Map,
    x_grid_cord: u32,
    y_grid_cord: u32,
    layer_num: usize,
) -> HashMap<String, String> {
    let tile_layer = tiled_map.get_layer(layer_num).unwrap();
    let layer_name = tile_layer.name.clone();

    /*
     "This is equivalent to a pit-stop, where we grab name along the way." - Exo

    let tile_layer = tiled_map
        .get_layer(layer_num)
        .unwrap() <- tile_layer, before the variable shadowing occurs.
        .as_tile_layer() <- tile_layer, after the variable shadowing occurs, getting this part and onward without having to redine the whole thing.
        .unwrap();
     */
    let tile_layer = tile_layer.as_tile_layer().unwrap();

    let has_tile_at_layer = tile_layer
        .get_tile(x_grid_cord as i32, y_grid_cord as i32)
        .is_some();

    let mut properties = HashMap::new();

    if !has_tile_at_layer {
        properties.insert(String::from("type"), String::from("Empty"));
        return properties;
    }

    return match layer_name.as_str() {
        "Collision" => {
            properties.insert(String::from("type"), String::from("Collision"));
            properties
        }
        _ => {
            properties.insert(String::from("type"), String::from("Environmental"));
            properties
        }
    };
}

/// Returns a player found on the map from the Interaction layer if it exists.
/// Returns None otherwise.
fn get_player(tiled_map: &Map) -> Option<Tile> {
    let tile_width = tiled_map.tile_width;
    let tile_height = tiled_map.tile_height;

    let tile_dimensions = PxDimensions::new(tile_width, tile_height);

    for z in 0..tiled_map.layers().len() {
        let is_object_layer = is_object_layer(&tiled_map, z);
        if !is_object_layer {
            continue;
        }

        let layer = tiled_map.get_layer(z).unwrap();
        if layer.name != "Interaction" {
            continue;
        }

        let object_layer = layer.as_object_layer().unwrap();

        for object in object_layer.objects() {
            if object.user_type == "Player" {
                let x = object.x as u32;
                let y = object.y as u32;
                let px_cords = PxCords::new_u32(x, y - tile_height, z);
                // We have to subtract 1 from the y due to the y position tiled reports for image
                // tiles being the bottom of the tile, while we consider it the top of the tile
                let grid_cords = GridCords3D::new_u32(x / tile_width, (y / tile_height) - 1, z);
                let tile_texture = Some(get_tile_texture(&object));
                let tile_properties = HashMap::from([
                    (String::from("type"), String::from("Player")),
                    (String::from("name"), object.name.clone()),
                ]);

                return Some(Tile::new(
                    tile_dimensions,
                    px_cords,
                    grid_cords,
                    tile_texture,
                    tile_properties,
                ));
            }
        }
    }

    None
}

/// Returns a vector containing all npcs found on the map from the Interaction layer.
/// If no npcs exist the vector will be empty.
fn get_npcs(tiled_map: &Map) -> Vec<Tile> {
    let tile_width = tiled_map.tile_width;
    let tile_height = tiled_map.tile_height;

    let tile_dimensions = PxDimensions::new(tile_width, tile_height);
    let mut npcs: Vec<Tile> = Vec::new();

    for z in 0..tiled_map.layers().len() {
        let is_object_layer = is_object_layer(&tiled_map, z);
        if !is_object_layer {
            continue;
        }

        let layer = tiled_map.get_layer(z).unwrap();
        if layer.name != "Interaction" {
            continue;
        }

        let object_layer = layer.as_object_layer().unwrap();

        for object in object_layer.objects() {
            if object.user_type == "NPC" {
                let x = object.x as u32;
                let y = object.y as u32;
                let px_cords = PxCords::new_u32(x, y - tile_height, z);
                // We have to subtract 1 from the y due to the y position tiled reports for image
                // tiles being the bottom of the tile, while we consider it the top of the tile
                let grid_cords = GridCords3D::new_u32(x / tile_width, (y / tile_height) - 1, z);
                let tile_texture = Some(get_tile_texture(&object));
                let tile_properties = HashMap::from([
                    (String::from("type"), String::from("NPC")),
                    (String::from("name"), object.name.clone()),
                ]);

                npcs.push(Tile::new(
                    tile_dimensions,
                    px_cords,
                    grid_cords,
                    tile_texture,
                    tile_properties,
                ));
            }
        }
    }

    npcs
}

fn get_num_columns_from_map(tiles: &[Tile]) -> u32 {
    let mut highest_x = 0;
    let tile_width = tiles[0].get_tile_dimensions().get_width();

    for tile in tiles {
        if tile.get_px_cords().get_x() >= highest_x {
            highest_x = tile.get_px_cords().get_x();
        } else {
            break;
        }
    }

    ((highest_x / tile_width) + 1) as u32
}

fn get_num_rows_from_map(tiles: &[Tile]) -> u32 {
    let mut highest_y = 0;
    let tile_height = tiles[0].get_tile_dimensions().get_height();

    for tile in tiles {
        if tile.get_px_cords().get_y() >= highest_y {
            highest_y = tile.get_px_cords().get_y();
        } else {
            break;
        }
    }

    ((highest_y / tile_height) + 1) as u32
}

pub fn get_interactives_from(tiled_map: &Map) -> Vec<InteractiveMarker> {
    let mut interactive_markers = Vec::new();

    for z in 0..tiled_map.layers().len() {
        let is_object_layer = is_object_layer(&tiled_map, z);
        if !is_object_layer {
            continue;
        }

        let layer = tiled_map.get_layer(z).unwrap();
        if layer.name != "Interaction" {
            continue;
        }

        let object_layer = tiled_map.get_layer(z).unwrap().as_object_layer().unwrap();

        for object in object_layer.objects() {
            if object.user_type == "Transition" {
                let position = PxCords::new(object.x as usize, object.y as usize, z);

                // Get properties and create interactive type from it
                let properties = &object.properties;
                let interactive_type = create_interactive_type(properties);

                // Get shape, check it's a Rect, get width and height
                if let ObjectShape::Rect { width, height } = object.shape {
                    let object_width = width as u32;
                    let object_height = height as u32;

                    let dimensions = PxDimensions::new(object_width, object_height);

                    let interactive_marker =
                        InteractiveMarker::new(position, dimensions, interactive_type);
                    interactive_markers.push(interactive_marker);
                }
            }
        }
    }

    interactive_markers
}

pub fn create_interactive_type(properties: &HashMap<String, PropertyValue>) -> InteractiveType {
    let property_value = properties.get("Destination");
    // We assume that there is only one destination property on a marker
    if let Some(PropertyValue::StringValue(property_string)) = property_value {
        InteractiveType::Transition(PathBuf::from(property_string))
    } else {
        panic!("create_interactive_type: Marker Type is invalid")
    }
}

/// This is called second and extracts all map information from a Tiled Map
/// such as coordinates, returning a finalized collection of MapActions
pub fn get_map_actions_from_map(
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
                                    object.user_type == "Path"
                                        && object.name == *map_path.get_name()
                                })
                                .expect(&format!(
                                "get_map_actions_from_map: No placement object with name {} found",
                                map_path.get_name(),
                            ));

                            if let ObjectShape::Polyline { points } = &move_path_object.shape {
                                let new_map_path_vec = get_path_from_points(
                                    move_path_object,
                                    points,
                                    tile_height,
                                    tile_width,
                                );

                                let mut new_map_path = map_path.clone();
                                new_map_path.set_path(new_map_path_vec);

                                let map_instruction =
                                    MapInstruction::Move(character.clone(), new_map_path);
                                let instruction = Instruction::new_map_instruction(map_instruction);

                                new_instructions.push_back(instruction);
                            }
                        }
                        MapInstruction::Loop(character, map_path) => {
                            let loop_path_object = object_layer
                                .objects()
                                .find(|object| {
                                    object.user_type == "Loop"
                                        && object.name == *map_path.get_name()
                                })
                                .expect(&format!(
                                "get_map_actions_from_map: No looping object with name {} found",
                                map_path.get_name(),
                            ));

                            if let ObjectShape::Polygon { points } = &loop_path_object.shape {
                                let new_map_path_vec = get_loop_from_points(
                                    loop_path_object,
                                    points,
                                    tile_height,
                                    tile_width,
                                );

                                let mut new_map_path = map_path.clone();
                                new_map_path.set_path(new_map_path_vec);

                                let map_instruction =
                                    MapInstruction::Loop(character.clone(), new_map_path);
                                let instruction = Instruction::new_map_instruction(map_instruction);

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
    move_path_object: tiled::Object<'_>,
    points: &[(f32, f32)],
    tile_height: u32,
    tile_width: u32,
) -> Vec<GridCords2D> {
    let tile_width_float = tile_width as f32;
    let tile_height_float = tile_height as f32;

    let mut final_path = calculate_point_path(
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

    let final_path = calculate_point_path(
        new_points_slice,
        loop_path_object,
        tile_width_float,
        tile_height_float,
    );

    final_path
}

fn calculate_point_path(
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
