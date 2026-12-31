//! Minimal browser bridge. Native builds do not need JavaScript.
#[cfg(target_arch = "wasm32")]
unsafe extern "C" {
    fn drive_commands() -> u32;
    fn drive_ready();
    fn drive_tutorial_seen() -> u32;
    fn drive_finish_tutorial();
    fn drive_load_garage() -> u32;
    fn drive_save_garage(value: u32);
    fn drive_report(
        phase: u32,
        score: u32,
        coins: u32,
        speed: f32,
        muted: u32,
        price: u32,
        wallet: u32,
        top_speed: f32,
    );
}

#[cfg(not(target_arch = "wasm32"))]
fn garage_path() -> std::path::PathBuf {
    use std::{env, path::PathBuf};
    env::var_os("XDG_DATA_HOME")
        .or_else(|| env::var_os("APPDATA"))
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|p| PathBuf::from(p).join(".local/share")))
        .unwrap_or_else(|| PathBuf::from("."))
        .join("sunset-drive/garage-v1")
}

pub fn load_garage() -> u32 {
    #[cfg(target_arch = "wasm32")]
    unsafe {
        drive_load_garage()
    }
    #[cfg(not(target_arch = "wasm32"))]
    std::fs::read_to_string(garage_path())
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or_default()
}

pub fn save_garage(value: u32) {
    #[cfg(target_arch = "wasm32")]
    unsafe {
        drive_save_garage(value);
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let path = garage_path();
        let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
        if let Err(error) = std::fs::create_dir_all(path.parent().unwrap())
            .and_then(|_| std::fs::write(&tmp, value.to_string()))
            .and_then(|_| std::fs::rename(tmp, path))
        {
            eprintln!("Could not save garage: {error}");
        }
    }
}

pub fn commands() -> u32 {
    #[cfg(target_arch = "wasm32")]
    // SAFETY: The bundled browser plugin supplies this synchronous import.
    unsafe {
        drive_commands()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        0
    }
}

pub fn ready() {
    #[cfg(target_arch = "wasm32")]
    unsafe {
        drive_ready();
    }
}

pub fn tutorial_seen() -> bool {
    #[cfg(target_arch = "wasm32")]
    unsafe {
        drive_tutorial_seen() != 0
    }
    #[cfg(not(target_arch = "wasm32"))]
    garage_path().with_file_name("tutorial-v1").is_file()
}

pub fn finish_tutorial() {
    #[cfg(target_arch = "wasm32")]
    unsafe {
        drive_finish_tutorial();
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let path = garage_path().with_file_name("tutorial-v1");
        if let Err(err) =
            std::fs::create_dir_all(path.parent().unwrap()).and_then(|_| std::fs::write(path, b"1"))
        {
            eprintln!("Could not save tutorial completion: {err}");
        }
    }
}

pub fn report(phase: u32, game: &crate::game::Game, muted: bool, price: u32, wallet: u32) {
    #[cfg(target_arch = "wasm32")]
    unsafe {
        drive_report(
            phase,
            game.score(),
            game.coins,
            game.speed(),
            muted as u32,
            price,
            wallet,
            if price != 0 {
                crate::game::APEX_TOP_SPEED
            } else {
                game.top_speed
            },
        );
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = (phase, game, muted, price, wallet);
}
