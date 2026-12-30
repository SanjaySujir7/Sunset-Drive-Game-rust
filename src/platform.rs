//! Minimal browser bridge. Native builds do not need JavaScript.
#[cfg(target_arch = "wasm32")]
unsafe extern "C" {
    fn drive_commands() -> u32;
    fn drive_ready();
    fn drive_report(phase: u32, score: u32, coins: u32, speed: f32);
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

pub fn report(phase: u32, score: u32, coins: u32, speed: f32) {
    #[cfg(target_arch = "wasm32")]
    unsafe {
        drive_report(phase, score, coins, speed);
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = (phase, score, coins, speed);
}
