use std::fs;
use std::path::{Path, PathBuf};
use crate::builder::Game;
use serde::Deserialize;
use std::env;
use reqwest::blocking::Client;

#[derive(Deserialize, Debug)]
struct GamesResponse {
    data: GamesData,
}

#[derive(Deserialize, Debug)]
struct GamesData {
    games: Vec<GameMetadata>,
}

#[derive(Deserialize, Debug)]
struct GameMetadata {
    id: u32,
    game_title: String,
    description: Option<String>,
}

#[derive(Deserialize, Debug)]
struct ImagesResponse {
    data: ImagesData,
}

#[derive(Deserialize, Debug)]
struct ImagesData {
    base_url: BaseUrl,
    images: std::collections::HashMap<String, Vec<ImageDetail>>,
}

#[derive(Deserialize, Debug)]
struct BaseUrl {
    original: String,
}

#[derive(Deserialize, Debug)]
struct ImageDetail {
    #[serde(rename = "type")]
    img_type: String,
    filename: String,
}

pub fn run_rice(catalog: &[Game]) {
    dotenvy::dotenv().ok();
    let api_key = env::var("GAMESDB_API_KEY").expect("GAMESDB_API_KEY no encontrada en .env");
    let client = Client::new();
    let info_dir = Path::new("info");
    
    if !info_dir.exists() {
        fs::create_dir_all(info_dir).ok();
    }

    for game in catalog {
        let game_folder = info_dir.join(&game.title);
        if !game_folder.exists() {
            println!("Rice: Buscando metadatos para -> {}", game.title);
            fs::create_dir_all(&game_folder).ok();

            if let Some(metadata) = fetch_game_info(&client, &api_key, &game.title) {
                // Guardar descripción
                let desc = metadata.description.unwrap_or_else(|| "Sin descripción".to_string());
                fs::write(game_folder.join("description.txt"), desc).ok();

                // Buscar imágenes
                fetch_and_save_images(&client, &api_key, metadata.id, &game_folder);
            } else {
                // Fallback si no encuentra nada
                fs::write(game_folder.join("description.txt"), &game.description).ok();
                println!("      No se encontró información para {}", game.title);
            }
        }
    }
}

fn fetch_game_info(client: &Client, api_key: &str, title: &str) -> Option<GameMetadata> {
    let url = format!("https://api.thegamesdb.net/v1/Games/ByGameName?apikey={}&name={}", api_key, title);
    let res = client.get(url).send().ok()?.json::<GamesResponse>().ok()?;
    res.data.games.into_iter().next()
}

fn fetch_and_save_images(client: &Client, api_key: &str, game_id: u32, folder: &Path) {
    let url = format!("https://api.thegamesdb.net/v1/Games/Images?apikey={}&games_id={}", api_key, game_id);
    if let Ok(res) = client.get(url).send().and_then(|r| r.json::<ImagesResponse>()) {
        let base_url = res.data.base_url.original;
        
        if let Some(images) = res.data.images.get(&game_id.to_string()) {
            // Intentar bajar el cover (boxart)
            if let Some(img) = images.iter().find(|i| i.img_type == "boxart" || i.img_type == "front") {
                download_file(client, &format!("{}{}", base_url, img.filename), &folder.join("cover.jpg"));
            }

            // Intentar bajar el poster (fanart o similar)
            if let Some(img) = images.iter().find(|i| i.img_type == "fanart" || i.img_type == "poster") {
                download_file(client, &format!("{}{}", base_url, img.filename), &folder.join("poster.jpg"));
            }
        }
    }
}

fn download_file(client: &Client, url: &str, path: &PathBuf) {
    if let Ok(mut res) = client.get(url).send() {
        if let Ok(mut file) = fs::File::create(path) {
            std::io::copy(&mut res, &mut file).ok();
            println!("      Descargado: {:?}", path.file_name().unwrap());
        }
    }
}
