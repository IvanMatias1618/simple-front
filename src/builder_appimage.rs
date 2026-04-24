use crate::parser::Platform;
use crate::builder::Game;

pub fn build_appimage_catalog(platform: &Platform) -> Vec<Game> {
    let mut catalog = Vec::new();

    // Aquí no escaneamos nada, solo usamos el ejecutable definido en config.toml

    catalog.push(Game {
        title: platform.folder.clone(),
        platform: platform.name.clone(),
        rom_path: platform.emulator.clone(), // el ejecutable AppImage
        emulator: platform.emulator.clone(),
        params: platform.params.clone(),
        description: format!("Descripción de {}", platform.folder),
    });

    catalog
}
