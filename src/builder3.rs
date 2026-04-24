use std::fs;
use crate::parser::Platform;
use crate::builder::Game;

pub fn build_rpcs3_catalog(platform: &Platform) -> Vec<Game> {
    let mut catalog = Vec::new();

    if let Ok(entries) = fs::read_dir(&platform.folder) {
        for entry in entries.flatten() {
            let path = entry.path();

            if path.is_dir() {
    let eboot_upper = path.join("PS3_GAME").join("USRDIR").join("EBOOT.BIN");
    let eboot_lower = path.join("PS3_GAME").join("USRDIR").join("eboot.bin");

    if eboot_upper.exists() || eboot_lower.exists() {
        let rom_path = if eboot_upper.exists() { eboot_upper } else { eboot_lower };
        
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
        }
    }

    catalog
}
