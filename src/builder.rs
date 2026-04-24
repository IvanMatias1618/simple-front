use std::fs;
use crate::parser::Config;

pub struct Game {
    pub title: String,
    pub platform: String,
    pub rom_path: String,
    pub emulator: String,
    pub params: Vec<String>,
    pub description: String,
}

pub fn build_catalog(config: &Config) -> Vec<Game> {
    let mut catalog = Vec::new();

    for platform in &config.platforms {
        // Escanear carpeta de la plataforma
        if let Ok(entries) = fs::read_dir(&platform.folder) {
            for entry in entries.flatten() {
                let path = entry.path();

                // Caso 1: directorio
                if path.is_dir() && platform.extensions.contains(&"<dir>".to_string()) {
                    // Determinar archivo clave según plataforma
                    let rom_path = match platform.name.to_lowercase().as_str() {
                        "ps2" | "ps2-folder" => path.join("SYSTEM.CNF"),
                        "ps3" | "rpcs3" => {
                            let eboot_upper = path.join("PS3_GAME").join("USRDIR").join("EBOOT.BIN");
                            let eboot_lower = path.join("PS3_GAME").join("USRDIR").join("eboot.bin");
                            if eboot_upper.exists() { eboot_upper } else { eboot_lower }
                        }
                        _ => path.clone(),
                    };

                    if rom_path.exists() {
                        let title = path.file_name()
                            .unwrap_or_default()
                            .to_string_lossy()
                            .to_string();

                        catalog.push(Game {
                            title: title.clone(),
                            platform: platform.name.clone(),
                            rom_path: rom_path.to_string_lossy().to_string(),
                            emulator: platform.emulator.clone(),
                            params: platform.params.clone(),
                            description: format!("Descripción de {}", title),
                        });
                    }
                }
                // Caso 2: archivo con extensión válida
                else if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
                    if platform.extensions.iter().any(|valid| valid.trim_start_matches('.') == ext) {
                        let title = path.file_stem()
                            .unwrap_or_default()
                            .to_string_lossy()
                            .to_string();

                        catalog.push(Game {
                            title: title.clone(),
                            platform: platform.name.clone(),
                            rom_path: path.to_string_lossy().to_string(),
                            emulator: platform.emulator.clone(),
                            params: platform.params.clone(),
                            description: format!("Descripción de {}", title),
                        });
                    }
                }
            }
        }
    }

    catalog
}
