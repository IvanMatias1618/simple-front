use std::fs;
use std::path::Path;
use crate::builder::Game;

pub fn run_rice(catalog: &[Game]) {
    let info_dir = Path::new("info");
    
    // 1. Crear carpeta info si no existe
    if !info_dir.exists() {
        fs::create_dir_all(info_dir).expect("No se pudo crear la carpeta info");
    }

    for game in catalog {
        let game_folder = info_dir.join(&game.title);
        
        // 2. Si no existe la carpeta del juego, procedemos
        if !game_folder.exists() {
            println!("Rice: Procesando nuevo juego -> {}", game.title);
            fs::create_dir_all(&game_folder).expect("Error al crear carpeta de juego");
            
            // Aquí iría la llamada a la API
            // fetch_metadata_from_gamesdb(&game.title, &game_folder);
            
            // De momento creamos archivos vacíos o con placeholders
            fs::write(game_folder.join("description.txt"), &game.description).ok();
            fs::write(game_folder.join("cover.jpg"), "").ok();
            fs::write(game_folder.join("poster.jpg"), "").ok();
        }
    }
}

// Ejemplo de lo que haría la función de API (necesita API_KEY)
/*
fn fetch_metadata_from_gamesdb(title: &str, folder: &Path) {
    let api_key = "TU_API_KEY";
    let url = format!("https://api.thegamesdb.net/v1/Games/ByGameName?apikey={}&name={}", api_key, title);
    // ... lógica de descarga con reqwest ...
}
*/
