use std::path::PathBuf;

use regex::Regex;
use serde_json::Value;

use crate::adapters::arcweave::load_json_file;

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
