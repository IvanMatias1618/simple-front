use serde::Deserialize;
use std::fs;

#[derive(Deserialize)]
pub struct Config {
    pub platforms: Vec<Platform>,
}

#[derive(Deserialize,Clone)]
pub struct Platform {
    pub name: String,
    pub folder: String,
    pub emulator: String,
    pub extensions: Vec<String>,
    pub params: Vec<String>,
    pub shortcuts: Option<Vec<Shortcut>>,
}

#[derive(Deserialize,Clone)]
pub struct Shortcut {
    pub key: String,
    pub label: String,
}

pub struct Game {
    pub title: String,
    pub platform: String,
    pub rom_path: String,
    pub emulator: String,
    pub params: Vec<String>,
    pub description: String,
}

pub fn load_config(path: &str) -> Config {
    let content = fs::read_to_string(path).expect("No se pudo leer config.toml");
    toml::from_str(&content).expect("Error al parsear config.toml")
}

