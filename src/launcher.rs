use std::process::Command;

pub fn launch_game(emulator: &str, params: &[&str], rom: &str) {
    let mut args = params.to_vec();
    args.push(rom);
    Command::new(emulator)
        .args(&args)
        .spawn()
        .expect("Error al lanzar emulador");
}

