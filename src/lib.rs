use bevy::prelude::*;

pub mod adapters;
pub mod audio;
pub mod map;
pub mod narrative;
pub mod plugins;
pub mod scenes;
pub mod ui;

#[derive(Debug, Clone, Copy, Default, Eq, PartialEq, Hash, States)]
pub enum AppState {
    #[default]
    MainMenu,
    SettingsMenu,
    InScene,
    Transitioning,
}
