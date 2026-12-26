use super::collision::CollisionCollection;
use crate::{
    map::{
        flip_y_axis, npc::NPC, player::*, GridCords2D, GridCords3D, GridDimensions, PxDimensions,
    },
    narrative::{act_loading::MapCutsceneDirector, acts::Instruction},
    scenes::map_cutscenes::{MapInstruction, MapPath},
};

use bevy::{
    ecs::query::{QueryData, QueryFilter},
    prelude::*,
};
use std::{collections::VecDeque, time::Duration};

#[derive(QueryData)]
#[query_data(mutable)]
pub struct PlayerInformation<'world> {
    entity: Entity,
    size: &'world PxDimensions,
    physical_position: &'world Transform,
    grid_position: &'world GridCords3D,
    facing_direction: &'world mut MovementDirection,
}

#[derive(QueryFilter)]
pub struct IdlePlayerIdentifiers {
    filters: (With<Player>, Without<Target>, Without<ArrivalTimer>),
}

#[derive(QueryData)]
#[query_data(mutable)]
pub struct NPCInformation<'world> {
    entity: Entity,
    npc: &'world NPC,
    physical_position: &'world mut Transform,
    grid_position: &'world mut GridCords3D,
    facing_direction: &'world mut MovementDirection,
    path: Option<&'world mut NPCPath>,
    looping_path: Option<&'world LoopingPath>,
    target: Option<&'world Target>,
}

#[derive(QueryData)]
pub struct WorldCollisionInfo<'world> {
    map_collision_locations: &'world CollisionCollection,
    map_grid_dimensions: &'world GridDimensions,
    map_pixel_dimensions: &'world PxDimensions,
}

#[derive(QueryData)]
#[query_data(mutable)]
pub struct MoveableEntity<'world> {
    entity: Entity,
    physical_position: &'world mut Transform,
    grid_position: &'world mut GridCords3D,
    starting_position: &'world StartingPosition,
    size: &'world PxDimensions,
    target: &'world Target,
    time_to_reach_destination: &'world mut ArrivalTimer,
    movement_direction: &'world MovementDirection,
}

struct MovementPotential<'world> {
    movement_direction: &'world MovementDirection,
    world_collision: &'world CollisionCollection,
}

impl<'world> MovementPotential<'world> {
    pub fn new(
        movement_direction: &'world MovementDirection,
        map_info: &'world WorldCollisionInfoItem,
    ) -> Self {
        let world_collision = map_info.map_collision_locations;

        Self {
            movement_direction,
            world_collision,
        }
    }
}

struct PlayerToMove<'world> {
    pixel_position: &'world Transform,
    grid_coordinates: &'world GridCords3D,
}

impl<'world> PlayerToMove<'world> {
    pub fn new(player: &'world PlayerInformationItem) -> Self {
        let pixel_position = player.physical_position;
        let grid_coordinates = player.grid_position;

        Self {
            pixel_position,
            grid_coordinates,
        }
    }
}

struct WorldSpace<'world> {
    px_dimensions: &'world PxDimensions,
    grid_dimensions: &'world GridDimensions,
}

impl<'world> WorldSpace<'world> {
    pub fn new(world_size: &'world WorldCollisionInfoItem) -> Self {
        let px_dimensions = world_size.map_pixel_dimensions;
        let grid_dimensions = world_size.map_grid_dimensions;
        Self {
            px_dimensions,
            grid_dimensions,
        }
    }
}

struct TileMeasurements {
    tile_width: usize,
    tile_height: usize,
    map_px_height: usize,
}

impl TileMeasurements {
    pub fn new(map_px_size: &PxDimensions, map_grid_size: &GridDimensions) -> Self {
        Self {
            tile_width: map_px_size.get_width() / map_grid_size.get_columns() as usize,
            tile_height: map_px_size.get_height() / map_grid_size.get_rows() as usize,
            map_px_height: map_px_size.get_height(),
        }
    }
}

struct PositionalData<'world> {
    player_to_move: PlayerToMove<'world>,
    world_space: WorldSpace<'world>,
}

impl<'world> PositionalData<'world> {
    pub fn new(
        player: &'world PlayerInformationItem,
        world: &'world WorldCollisionInfoItem,
    ) -> Self {
        let player_to_move = PlayerToMove::new(player);
        let world_space = WorldSpace::new(world);
        Self {
            player_to_move,
            world_space,
        }
    }
}

struct ReferencedEntityToMove<'world> {
    entity: Entity,
    pixel_position: &'world mut Transform,
    grid_coordinates: &'world mut GridCords3D,
    target: &'world Target,
}

impl<'world> ReferencedEntityToMove<'world> {
    pub fn new(
        entity: Entity,
        pixel_position: &'world mut Transform,
        grid_coordinates: &'world mut GridCords3D,
        target: &'world Target,
    ) -> Self {
        Self {
            entity,
            pixel_position,
            grid_coordinates,
            target,
        }
    }
}

struct MovementData<'world> {
    starting_position: &'world StartingPosition,
    entity_size: PxDimensions,
    movement_direction: MovementDirection,
}

impl<'world> MovementData<'world> {
    pub fn new(
        starting_position: &'world StartingPosition,
        entity_size: PxDimensions,
        movement_direction: MovementDirection,
    ) -> Self {
        Self {
            starting_position,
            entity_size,
            movement_direction,
        }
    }
}

struct MoveableEntityInfo<'world> {
    time_to_reach_destination: &'world mut ArrivalTimer,
    referenced_entity_to_move: ReferencedEntityToMove<'world>,
    movement_data: MovementData<'world>,
}

impl<'world> MoveableEntityInfo<'world> {
    pub fn new(
        time_to_reach_destination: &'world mut ArrivalTimer,
        referenced_entity_to_move: ReferencedEntityToMove<'world>,
        movement_data: MovementData<'world>,
    ) -> Self {
        Self {
            time_to_reach_destination,
            referenced_entity_to_move,
            movement_data,
        }
    }
}

struct NPCMovementData<'query, 'world, 'state, 'npc> {
    npcs: &'query mut Query<'world, 'state, NPCInformation<'npc>>,
    tile_measurements: &'query TileMeasurements,
}

impl<'query, 'world, 'state, 'npc> NPCMovementData<'query, 'world, 'state, 'npc> {
    pub fn new(
        npcs: &'query mut Query<'world, 'state, NPCInformation<'npc>>,
        tile_measurements: &'query TileMeasurements,
    ) -> Self {
        Self {
            npcs,
            tile_measurements,
        }
    }
}

#[derive(Message, Copy, Clone, Debug, PartialEq, Component)]
pub enum MovementDirection {
    Left,
    Right,
    Up,
    Down,
}

#[derive(Component)]
pub struct Target {
    pixel_position: Transform,
    grid_coordinate: GridCords3D,
}

impl Target {
    pub fn new(pixel_position: Transform, grid_coordinate: GridCords3D) -> Self {
        Self {
            pixel_position,
            grid_coordinate,
        }
    }

    pub fn get_pixel_position(&self) -> &Transform {
        &self.pixel_position
    }

    pub fn get_grid_coordinate(&self) -> &GridCords3D {
        &self.grid_coordinate
    }
}

#[derive(Component)]
pub struct NPCPath {
    waypoints: VecDeque<GridCords2D>,
}

impl NPCPath {
    pub fn new(waypoints: VecDeque<GridCords2D>) -> Self {
        Self { waypoints }
    }
}

enum PathKind {
    Once,
    Looping,
}

#[derive(Component)]
pub struct LoopingPath;

#[derive(Resource)]
pub struct ArrivalTime {
    time: Duration,
}

impl ArrivalTime {
    pub fn new(time: Duration) -> Self {
        Self { time }
    }

    pub fn get_duration(&self) -> &Duration {
        &self.time
    }
}

#[derive(Component)]
pub struct ArrivalTimer {
    timer: Timer,
}

impl ArrivalTimer {
    pub fn new(timer: Timer) -> Self {
        Self { timer }
    }

    pub fn elapsed(&self) -> Duration {
        self.timer.elapsed()
    }

    pub fn total(&self) -> Duration {
        self.timer.duration()
    }

    pub fn advance(&mut self, time_passed: Duration) {
        self.timer.tick(time_passed);
    }

    pub fn is_finished(&self) -> bool {
        self.timer.is_finished()
    }
}

#[derive(Component)]
pub struct StartingPosition {
    position: Transform,
}

impl StartingPosition {
    pub fn new(px_position: Transform) -> Self {
        Self {
            position: px_position,
        }
    }

    pub fn get_position(&self) -> &Transform {
        &self.position
    }
}

/// Sends a request to move the player the direction corresponding to the key pressed
pub fn move_player_on_key_press(
    input: Res<ButtonInput<KeyCode>>,
    mut move_player_requester: MessageWriter<MovementDirection>,
) {
    if input.pressed(KeyCode::KeyW) {
        move_player_requester.write(MovementDirection::Up);
    } else if input.pressed(KeyCode::KeyS) {
        move_player_requester.write(MovementDirection::Down);
    } else if input.pressed(KeyCode::KeyA) {
        move_player_requester.write(MovementDirection::Left);
    } else if input.pressed(KeyCode::KeyD) {
        move_player_requester.write(MovementDirection::Right);
    }
}

/// Sets the target location of the player on the map.
pub fn set_player_target(
    mut requests_to_move: MessageReader<MovementDirection>,
    mut movement_notifications: MessageWriter<PlayerMovementActions>,
    mut commands: Commands,
    mut player: Single<PlayerInformation, IdlePlayerIdentifiers>,
    world: Single<WorldCollisionInfo>,
    arrival_time: Res<ArrivalTime>,
) {
    if !time_to_move(&requests_to_move) {
        return;
    }

    let movement_direction = requests_to_move.read().next().unwrap();
    *player.facing_direction = *movement_direction;

    let player_information = &player.into_inner();
    let world_collisions_locations = &world.into_inner();
    let movement_potential =
        MovementPotential::new(&movement_direction, world_collisions_locations);
    let positional_data = PositionalData::new(&player_information, &world_collisions_locations);

    let Some(new_position) = able_to_move(movement_potential, positional_data) else {
        movement_notifications.write(PlayerMovementActions::Bumping);
        return;
    };

    movement_notifications.write(PlayerMovementActions::Walking);
    start_the_move(
        player_information.entity,
        *player_information.physical_position,
        new_position,
        &arrival_time,
        &mut commands,
    );
}

/// Moves some entity towards a Target position.
pub fn move_entity_to_target(
    moveable_entities: Query<MoveableEntity>,
    mut commands: Commands,
    time: Res<Time>,
) {
    for mut moveable_entity in moveable_entities {
        let moveable_entity_info = parse_moveable_entity(&mut moveable_entity);

        if are_we_there_yet(&mut *moveable_entity_info.time_to_reach_destination, &time) {
            movement_clean_up(
                moveable_entity_info.referenced_entity_to_move,
                &mut commands,
            );
            continue;
        }

        do_the_move(moveable_entity_info);
    }
}

/// Moves all non-looping NPCs in a batch along their paths to the end,
/// then loads the next batch. A Wait batch is held until its timer expires.
pub fn process_npc_path_actions(
    mut commands: Commands,
    mut director: Single<&mut MapCutsceneDirector>,
    mut npcs: Query<NPCInformation>,
    map: Single<WorldCollisionInfo>,
    time: Res<Time>,
) {
    if npcs.is_empty() {
        return;
    }

    director.tick_wait(time.delta());
    let path_in_progress = is_still_walking(&npcs);

    if path_in_progress || director.is_waiting() {
        return;
    }

    if !director.has_next_batch() {
        return;
    }

    let tile_measurements =
        TileMeasurements::new(map.map_pixel_dimensions, map.map_grid_dimensions);
    let npc_movement_data = NPCMovementData::new(&mut npcs, &tile_measurements);
    apply_instructions(npc_movement_data, &mut commands, &mut director);
}

/// Returns true is there are movements to process
fn time_to_move(requests_to_move: &MessageReader<MovementDirection>) -> bool {
    !requests_to_move.is_empty()
}

/// Returns the grid and pixel position to move to if valid
/// Returns None if the movement would collide with something or go off the map
fn able_to_move(
    movement_potential: MovementPotential,
    positional_data: PositionalData,
) -> Option<Target> {
    let player = positional_data.player_to_move;
    let movement_direction = movement_potential.movement_direction;
    let world_space = positional_data.world_space;

    let found_projected_position = get_projected_position(&player, movement_direction, world_space);

    if let Some(projected_position) = found_projected_position {
        let world_collisions = movement_potential.world_collision;

        if is_going_to_collide(projected_position.get_grid_coordinate(), world_collisions) {
            return None;
        }
        return Some(projected_position);
    }

    None
}

/// Attaches the required components to perform a movement
fn start_the_move(
    entity_to_move: Entity,
    current_pixel_position: Transform,
    target: Target,
    arrival_time: &ArrivalTime,
    commands: &mut Commands,
) {
    let starting_position = StartingPosition::new(current_pixel_position);

    let timer = Timer::new(*arrival_time.get_duration(), TimerMode::Once);
    let arrival_timer = ArrivalTimer::new(timer);

    commands
        .entity(entity_to_move)
        .insert((starting_position, target, arrival_timer));
}

/// Extracts information needed to move the entity
fn parse_moveable_entity<'world>(
    moveable_entity: &'world mut MoveableEntityItem,
) -> MoveableEntityInfo<'world> {
    let referenced_entity_to_move = ReferencedEntityToMove::new(
        moveable_entity.entity,
        &mut moveable_entity.physical_position,
        &mut moveable_entity.grid_position,
        moveable_entity.target,
    );

    let movement_data = MovementData::new(
        moveable_entity.starting_position,
        *moveable_entity.size,
        *moveable_entity.movement_direction,
    );

    MoveableEntityInfo::new(
        &mut moveable_entity.time_to_reach_destination,
        referenced_entity_to_move,
        movement_data,
    )
}

/// Progresses time forward and checks if entity should be at the target by now
fn are_we_there_yet(time_to_reach_destination: &mut ArrivalTimer, time: &Res<Time>) -> bool {
    time_to_reach_destination.advance(time.delta());
    time_to_reach_destination.is_finished()
}

/// Places the entity exactly at the target (to avoid floating point errors)
/// then removes components needed for the movement
fn movement_clean_up(referenced_entity_to_move: ReferencedEntityToMove, commands: &mut Commands) {
    let entity_target = referenced_entity_to_move.target;

    snap_to(
        entity_target,
        referenced_entity_to_move.pixel_position,
        referenced_entity_to_move.grid_coordinates,
    );

    commands
        .entity(referenced_entity_to_move.entity)
        .remove::<Target>()
        .remove::<ArrivalTimer>()
        .remove::<StartingPosition>();
}

/// Moves entity towards target based on how much time has passed
fn do_the_move(moveable_entity_info: MoveableEntityInfo) {
    let time_to_reach_destination = moveable_entity_info.time_to_reach_destination;
    let referenced_entity_to_move = moveable_entity_info.referenced_entity_to_move;
    let movement_data = moveable_entity_info.movement_data;

    *referenced_entity_to_move.pixel_position = move_towards(
        movement_data.starting_position.get_position(),
        &movement_data.entity_size,
        time_to_reach_destination,
        movement_data.movement_direction,
    );
}

/// Returns a new grid and pixel position shifted away from a starting coordinate in a given direction
/// if valid to do so
fn get_projected_position(
    player: &PlayerToMove,
    movement_direction: &MovementDirection,
    world_space: WorldSpace,
) -> Option<Target> {
    let current_grid_coordinate = player.grid_coordinates;
    let mut current_grid_x = current_grid_coordinate.get_x();
    let mut current_grid_y = current_grid_coordinate.get_y();
    let current_grid_z = current_grid_coordinate.get_z();

    let current_px_coordinate = player.pixel_position;
    let mut current_px_x = current_px_coordinate.translation.x;
    let mut current_px_y = current_px_coordinate.translation.y;
    let current_px_z = current_px_coordinate.translation.z;

    let tile_measurements =
        TileMeasurements::new(world_space.px_dimensions, world_space.grid_dimensions);

    if will_be_out_of_map_bounds(current_grid_coordinate, world_space, movement_direction) {
        return None;
    }

    match movement_direction {
        MovementDirection::Left => {
            current_grid_x -= 1;
            current_px_x -= tile_measurements.tile_width as f32;
        }
        MovementDirection::Right => {
            current_grid_x += 1;
            current_px_x += tile_measurements.tile_width as f32
        }
        MovementDirection::Up => {
            current_grid_y -= 1;
            current_px_y += tile_measurements.tile_height as f32
        }
        MovementDirection::Down => {
            current_grid_y += 1;
            current_px_y -= tile_measurements.tile_height as f32
        }
    }

    let new_grid_cords = GridCords3D::new(current_grid_x, current_grid_y, current_grid_z);
    let new_px_position = Transform::from_xyz(current_px_x, current_px_y, current_px_z);

    Some(Target::new(new_px_position, new_grid_cords))
}

/// Checks if a given position, shifted in a given
/// direction, will go out of map boundaries
fn will_be_out_of_map_bounds(
    current_position: &GridCords3D,
    world_space: WorldSpace,
    movement_direction: &MovementDirection,
) -> bool {
    let current_x = current_position.get_x();
    let current_y = current_position.get_y();

    let level_width = world_space.grid_dimensions.get_columns() as usize;
    let level_height = world_space.grid_dimensions.get_rows() as usize;

    return match movement_direction {
        MovementDirection::Left => current_x == 0,
        MovementDirection::Right => current_x == level_width - 1,
        MovementDirection::Up => current_y == 0,
        MovementDirection::Down => current_y == level_height - 1,
    };
}

/// Checks if a given position intersects a tile marked as collision
fn is_going_to_collide(
    projected_position: &GridCords3D,
    world_collisions: &CollisionCollection,
) -> bool {
    world_collisions.has(projected_position)
}

/// Moves some entities's position towards a target in a given amount of time.
fn move_towards(
    starting_position: &Transform,
    distance: &PxDimensions,
    time_to_reach_destination: &ArrivalTimer,
    movement_direction: MovementDirection,
) -> Transform {
    let mut new_position = *starting_position;

    match movement_direction {
        MovementDirection::Left => {
            let new_position_x =
                -calculate_current_distance(distance.get_width(), time_to_reach_destination);
            new_position.translation.x += new_position_x;
        }
        MovementDirection::Right => {
            let new_position_x =
                calculate_current_distance(distance.get_width(), time_to_reach_destination);
            new_position.translation.x += new_position_x;
        }
        MovementDirection::Up => {
            let new_position_y =
                calculate_current_distance(distance.get_height(), time_to_reach_destination);
            new_position.translation.y += new_position_y;
        }
        MovementDirection::Down => {
            let new_position_y =
                -calculate_current_distance(distance.get_height(), time_to_reach_destination);
            new_position.translation.y += new_position_y;
        }
    }

    new_position
}

/// Returns the current distance relative to the current time elapsed.
///
/// This calculates the following ratio:
/// (total_distance * elapsed_time) / total_time = current_distance
fn calculate_current_distance(
    total_distance: usize,
    time_to_reach_destination: &ArrivalTimer,
) -> f32 {
    let elapsed_time = time_to_reach_destination.elapsed();
    let total_time = time_to_reach_destination.total();

    let current_distance = if total_time.is_zero() || time_to_reach_destination.is_finished() {
        total_distance as f32
    } else {
        (total_distance as f32 * elapsed_time.as_secs_f32()) / total_time.as_secs_f32()
    };

    current_distance
}

/// Places the given NPC at a given location
fn place_npc(
    npc_info: &mut NPCInformationItem,
    map_location: &GridCords2D,
    tile_measurements: &TileMeasurements,
) {
    let npc_z = npc_info.physical_position.translation.z as usize;
    let target = grid_to_target(map_location, npc_z, tile_measurements);

    snap_to(
        &target,
        &mut npc_info.physical_position,
        &mut npc_info.grid_position,
    );
}

/// Attaches the path an NPC will walk, starting after its current spot
fn attach_path(entity: Entity, map_path: &MapPath, commands: &mut Commands, path_kind: PathKind) {
    let path_points = map_path.get_path();

    let mut remaining = VecDeque::from(path_points[1..].to_vec());

    match path_kind {
        PathKind::Once => {
            commands.entity(entity).insert(NPCPath::new(remaining));
        }
        PathKind::Looping => {
            remaining.push_back(path_points[0]);
            commands
                .entity(entity)
                .insert((NPCPath::new(remaining), LoopingPath));
        }
    }
}

/// Converts a waypoint into a Target
fn grid_to_target(
    waypoint: &GridCords2D,
    z: usize,
    tile_measurements: &TileMeasurements,
) -> Target {
    let px_x = (waypoint.get_x() * tile_measurements.tile_width) as f32;

    // Since paths come from Tiled which is Y-down; we need to flip them to Y-up for Bevy
    let grid_y = (waypoint.get_y() * tile_measurements.tile_height) as f32;
    let px_y = flip_y_axis(
        tile_measurements.map_px_height,
        grid_y,
        tile_measurements.tile_height,
    );

    Target::new(
        Transform::from_xyz(px_x, px_y, z as f32),
        GridCords3D::new(waypoint.get_x(), waypoint.get_y(), z),
    )
}

/// Places an entity exactly on a tile to avoid floating point error
fn snap_to(target: &Target, transform: &mut Transform, grid_position: &mut GridCords3D) {
    *transform = *target.get_pixel_position();
    *grid_position = *target.get_grid_coordinate();
}

/// Calculates movement direction from one tile to another
fn get_direction(current: &GridCords3D, next: &GridCords2D) -> MovementDirection {
    if next.get_x() > current.get_x() {
        MovementDirection::Right
    } else if next.get_x() < current.get_x() {
        MovementDirection::Left
    } else if next.get_y() > current.get_y() {
        MovementDirection::Down
    } else {
        MovementDirection::Up
    }
}

/// True if any NPC is still moving or has waypoints left to walk
fn is_still_walking(npcs: &Query<NPCInformation>) -> bool {
    for npc_info in npcs.iter() {
        if npc_info.path.is_none() {
            continue;
        }

        if npc_info.looping_path.is_some() {
            continue;
        }

        let path = npc_info.path.unwrap();
        let is_currently_moving = npc_info.target.is_some();
        let has_remaining_waypoints = !path.waypoints.is_empty();

        if is_currently_moving || has_remaining_waypoints {
            return true;
        }
    }

    false
}

/// Starts each idle NPC's next step and drops paths that are finished
pub fn advance_npc_paths(
    mut npcs: Query<NPCInformation>,
    map: Single<WorldCollisionInfo>,
    arrival_time: Res<ArrivalTime>,
    mut commands: Commands,
) {
    let tile_measurements =
        TileMeasurements::new(map.map_pixel_dimensions, map.map_grid_dimensions);

    for mut npc_info in npcs.iter_mut() {
        if npc_info.path.is_none() {
            continue;
        }
        if npc_info.target.is_some() {
            continue;
        }

        let is_looping = npc_info.looping_path.is_some();
        let mut path = npc_info.path.unwrap();
        let next_waypoint = path.waypoints.pop_front();

        if next_waypoint.is_none() {
            commands.entity(npc_info.entity).remove::<NPCPath>();
            continue;
        }

        let waypoint = next_waypoint.unwrap();

        if is_looping {
            path.waypoints.push_back(waypoint);
        }

        let npc_z = npc_info.physical_position.translation.z as usize;
        let target = grid_to_target(&waypoint, npc_z, &tile_measurements);
        *npc_info.facing_direction = get_direction(&*npc_info.grid_position, &waypoint);
        start_the_move(
            npc_info.entity,
            *npc_info.physical_position,
            target,
            &arrival_time,
            &mut commands,
        );
    }
}

/// Runs each instruction in a batch
fn apply_instructions(
    npc_movement_data: NPCMovementData,
    commands: &mut Commands,
    director: &mut MapCutsceneDirector,
) {
    let npcs = npc_movement_data.npcs;
    let tile_measurements = npc_movement_data.tile_measurements;

    let mut action_batch = director.get_next_batch();
    let instructions = action_batch.get_instructions_mut();

    while let Some(instruction) = instructions.pop_front() {
        match instruction {
            Instruction::Map(map_instruction) => match map_instruction {
                MapInstruction::Wait(duration) => {
                    director.start_wait(duration);
                }
                MapInstruction::Place(ref character, ref map_location) => {
                    let found_npc = npcs
                        .iter_mut()
                        .find(|npc| npc.npc.get_name() == character.get_name());

                    if found_npc.is_none() {
                        let retry_instruction = Instruction::new_map_instruction(map_instruction);
                        instructions.push_front(retry_instruction);
                        director.add_batch(action_batch);
                        return;
                    }

                    let mut desired_npc = found_npc.unwrap();
                    place_npc(
                        &mut desired_npc,
                        map_location.get_cords(),
                        tile_measurements,
                    );
                }
                MapInstruction::Move(ref character, ref map_path) => {
                    let found_npc = npcs
                        .iter_mut()
                        .find(|npc| npc.npc.get_name() == character.get_name());

                    if found_npc.is_none() {
                        let retry_instruction = Instruction::new_map_instruction(map_instruction);
                        instructions.push_front(retry_instruction);
                        director.add_batch(action_batch);
                        return;
                    }

                    let mut desired_npc = found_npc.unwrap();
                    let map_location = map_path.get_path()[0];
                    place_npc(&mut desired_npc, &map_location, tile_measurements);

                    attach_path(desired_npc.entity, &map_path, commands, PathKind::Once);
                }
                MapInstruction::Loop(ref character, ref map_path) => {
                    let found_npc = npcs
                        .iter_mut()
                        .find(|npc| npc.npc.get_name() == character.get_name());

                    if found_npc.is_none() {
                        let retry_instruction = Instruction::new_map_instruction(map_instruction);
                        instructions.push_front(retry_instruction);
                        director.add_batch(action_batch);
                        return;
                    }

                    let desired_npc = found_npc.unwrap();
                    attach_path(desired_npc.entity, &map_path, commands, PathKind::Looping);
                }
            },
            Instruction::Dialogue(dialogue_lines) => {
                // Call Dialogue Manager
            }
        }
    }
}
