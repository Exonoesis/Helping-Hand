use std::{collections::HashMap, ffi::OsString, path::PathBuf};

pub mod npc;
pub mod player;
pub mod render;

use bevy::prelude::*;

pub mod interactions;
pub mod movement;

#[derive(Debug)]
pub struct Tile {
    tile_dimensions: PxDimensions,
    px_cords: PxCords,
    grid_cords: GridCords3D,
    tile_texture: Option<TileTexture>,
    tile_properties: HashMap<String, String>,
}

impl Tile {
    pub fn new(
        tile_dimensions: PxDimensions,
        px_cords: PxCords,
        grid_cords: GridCords3D,
        tile_texture: Option<TileTexture>,
        tile_properties: HashMap<String, String>,
    ) -> Tile {
        Tile {
            tile_dimensions,
            px_cords,
            grid_cords,
            tile_texture,
            tile_properties,
        }
    }

    pub fn get_tile_spritesheet_filename(&self) -> OsString {
        let tiles_texture = self.tile_texture.as_ref().unwrap();
        let spritesheet_name = tiles_texture.spritesheet.file_name().unwrap();

        spritesheet_name.into()
    }

    pub fn get_spritesheet_dimensions(&self) -> &PxDimensions {
        let tile_texture = self.tile_texture.as_ref().unwrap();
        &tile_texture.spritesheet_dimensions
    }

    pub fn get_tile_dimensions(&self) -> &PxDimensions {
        &self.tile_dimensions
    }

    pub fn get_px_cords(&self) -> &PxCords {
        &self.px_cords
    }

    pub fn get_grid_coordinates(&self) -> &GridCords3D {
        &self.grid_cords
    }

    pub fn get_sprite_index(&self) -> usize {
        self.tile_texture.as_ref().unwrap().sprite_index
    }

    pub fn get_tile_texture(&self) -> &Option<TileTexture> {
        &self.tile_texture
    }

    pub fn get_properties(&self) -> &HashMap<String, String> {
        &self.tile_properties
    }
}

#[derive(Component, Copy, Clone, Debug, Default, PartialEq)]
pub struct GridDimensions {
    columns: u32,
    rows: u32,
    layers: u32,
}

impl GridDimensions {
    pub fn new(columns: u32, rows: u32, layers: u32) -> GridDimensions {
        GridDimensions {
            columns,
            rows,
            layers,
        }
    }

    pub fn get_layers(&self) -> u32 {
        self.layers
    }

    pub fn get_columns(&self) -> u32 {
        self.columns
    }

    pub fn get_rows(&self) -> u32 {
        self.rows
    }
}

#[derive(Component, Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct PxDimensions {
    px_width: usize,
    px_height: usize,
}

impl PxDimensions {
    pub fn new(px_width: u32, px_height: u32) -> Self {
        PxDimensions {
            px_width: px_width as usize,
            px_height: px_height as usize,
        }
    }

    pub fn get_width(&self) -> usize {
        self.px_width
    }

    pub fn get_height(&self) -> usize {
        self.px_height
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct PxCords {
    px_x: usize,
    px_y: usize,
    px_z: usize,
}

impl PxCords {
    pub fn new(px_x: usize, px_y: usize, px_z: usize) -> Self {
        PxCords { px_x, px_y, px_z }
    }

    pub fn new_u32(px_x: u32, px_y: u32, px_z: usize) -> Self {
        Self::new(px_x as usize, px_y as usize, px_z)
    }

    pub fn get_x(&self) -> usize {
        self.px_x
    }

    pub fn get_y(&self) -> usize {
        self.px_y
    }

    pub fn get_z(&self) -> usize {
        self.px_z
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GridCords2D {
    grid_x: usize,
    grid_y: usize,
}

impl GridCords2D {
    pub fn new(grid_x: usize, grid_y: usize) -> Self {
        GridCords2D { grid_x, grid_y }
    }

    pub fn get_x(&self) -> usize {
        self.grid_x
    }

    pub fn get_y(&self) -> usize {
        self.grid_y
    }
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct GridCords3D {
    grid_x: usize,
    grid_y: usize,
    grid_z: usize,
}

impl GridCords3D {
    pub fn new(grid_x: usize, grid_y: usize, grid_z: usize) -> Self {
        GridCords3D {
            grid_x,
            grid_y,
            grid_z,
        }
    }

    pub fn new_u32(grid_x: u32, grid_y: u32, grid_z: usize) -> Self {
        Self::new(grid_x as usize, grid_y as usize, grid_z)
    }

    pub fn get_x(&self) -> usize {
        self.grid_x
    }

    pub fn get_y(&self) -> usize {
        self.grid_y
    }

    pub fn get_z(&self) -> usize {
        self.grid_z
    }
}

#[derive(Debug)]
pub struct TileTexture {
    spritesheet: PathBuf,
    sprite_index: usize,
    spritesheet_dimensions: PxDimensions,
}
impl TileTexture {
    pub fn new(
        spritesheet: PathBuf,
        sprite_index: usize,
        spritesheet_dimensions: PxDimensions,
    ) -> Self {
        TileTexture {
            spritesheet,
            sprite_index,
            spritesheet_dimensions,
        }
    }
}

pub fn flip_y_axis(map_height: usize, tile_y: f32, tile_height: usize) -> f32 {
    map_height as f32 - tile_y - tile_height as f32
}
