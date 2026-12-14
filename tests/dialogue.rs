use cucumber::{given, then, when, World};
use helping_hand::narrative::dialogue::{parse_dialogue, Dialogue};

use std::path::PathBuf;

#[derive(Debug, World)]
#[world(init = Self::new)]
struct GameWorld {
    pub arcweave_file: PathBuf,
    pub loaded_dialogue: Option<Dialogue>,
}

impl GameWorld {
    pub fn new() -> Self {
        let arcweave_file = PathBuf::new();
        let loaded_dialogue = None;

        Self {
            arcweave_file,
            loaded_dialogue,
        }
    }
}

// Returns a Path to the specified Arcweave File
// for a testing environment.
fn get_arcweave_file_location(arcweave_file_name: String) -> PathBuf {
    let mut arcweave_file_path = PathBuf::new();

    // Appends the Manifest Directory which represents the root of the whole project.
    // We need this since we cannot use relative paths for testing purposes.
    if let Ok(project_root) = std::env::var("CARGO_MANIFEST_DIR") {
        arcweave_file_path.push(project_root);
    }

    arcweave_file_path.push("tests/test_assets/acts");
    arcweave_file_path.push(arcweave_file_name);

    arcweave_file_path
}

#[given(regex = r"an arcweave file called (.+\.json),")]
fn given_some_arcweave_file_name(game: &mut GameWorld, file_name: String) {
    let arcweave_file_path = get_arcweave_file_location(file_name);

    assert!(
        arcweave_file_path.exists(),
        "File does not exist at location {:?}",
        arcweave_file_path.canonicalize().unwrap()
    );

    game.arcweave_file = arcweave_file_path;
}

#[when(regex = r"we extract the dialogue called '(.+)',")]
fn extract_dialogue_by_name(game: &mut GameWorld, dialogue_name: String) {
    game.loaded_dialogue = Some(parse_dialogue(game.arcweave_file.clone(), dialogue_name).unwrap());
}

#[then(regex = r"the dialogue has ([0-9]+) lines of text.")]
fn verify_dialogue_line_num(game: &mut GameWorld, expected_line_num: usize) {
    let loaded_dialogue = game.loaded_dialogue.clone().unwrap();
    let actual_line_num = loaded_dialogue.lines.len();
    assert_eq!(expected_line_num, actual_line_num);
}

#[then(regex = r"the speaker of line ([0-9]+) is '(.+)' with text '(.+)'.")]
fn verify_dialogue_line_contents(
    game: &mut GameWorld,
    line_num: usize,
    expected_speaker_name: String,
    expected_text: String,
) {
    let loaded_dialogue = game.loaded_dialogue.clone().unwrap();
    let line = loaded_dialogue.lines[line_num - 1].clone();
    let actual_speaker_name = line.get_speaker_name();
    let actual_text = line.get_text();

    assert_eq!(expected_speaker_name, *actual_speaker_name);
    assert_eq!(expected_text, *actual_text);
}

#[then(regex = r"line ([0-9]+) has character image '(.+)'")]
fn verify_character_image(game: &mut GameWorld, line_num: usize, expected_image_file_name: String) {
    let loaded_dialogue = game.loaded_dialogue.clone().unwrap();
    let line = loaded_dialogue.lines[line_num - 1].clone();
    let actual_image_file_name = line.get_character_image();

    assert_eq!(expected_image_file_name, *actual_image_file_name);
}

fn main() {
    futures::executor::block_on(GameWorld::run(
        "tests/feature_files/in-theory/dialogue.feature",
    ));
}
