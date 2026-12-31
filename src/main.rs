mod fx;
mod game;
mod garage;
mod models;
mod platform;
mod scene;
mod scenery;
mod ui;
use game::Game;
use macroquad::audio::{PlaySoundParams, load_sound_from_bytes, play_sound, set_sound_volume};
use macroquad::prelude::*;
const FRAME_INTERVAL: f64 = 1. / 60.;

fn window() -> Conf {
    Conf {
        window_title: "Sunset Drive".into(),
        window_width: 1100,
        window_height: 700,
        // The web loader caps devicePixelRatio to a mobile-friendly pixel budget.
        high_dpi: cfg!(target_arch = "wasm32"),
        ..Default::default()
    }
}

#[macroquad::main(window)]
async fn main() {
    // Prebuilt meshes such as the player car exceed the default 5k index batch.
    gl_set_drawcall_buffer_capacity(32768, 32768);
    #[cfg(not(target_arch = "wasm32"))]
    let benchmark = std::env::args().any(|arg| arg == "--benchmark");
    #[cfg(target_arch = "wasm32")]
    let benchmark = false;
    rand::srand(if benchmark {
        42
    } else {
        macroquad::miniquad::date::now().to_bits()
    });
    let mut game = Game::new();
    let textures = scenery::Textures::new();
    if benchmark {
        benchmark_scene(&textures).await;
        return;
    }
    let motion = fx::MotionBlur::new();
    let music = load_sound_from_bytes(include_bytes!(concat!(env!("OUT_DIR"), "/drive.wav")))
        .await
        .unwrap();
    play_sound(
        &music,
        PlaySoundParams {
            looped: true,
            volume: 0.35,
        },
    );
    let mut muted = false;
    let landing = load_sound_from_bytes(include_bytes!(concat!(env!("OUT_DIR"), "/landing.wav")))
        .await
        .unwrap();
    let mut bells = Vec::new();
    let complete = load_sound_from_bytes(include_bytes!(concat!(env!("OUT_DIR"), "/complete.wav")))
        .await
        .unwrap();
    for bytes in [
        include_bytes!(concat!(env!("OUT_DIR"), "/coin0.wav")),
        include_bytes!(concat!(env!("OUT_DIR"), "/coin1.wav")),
        include_bytes!(concat!(env!("OUT_DIR"), "/coin2.wav")),
        include_bytes!(concat!(env!("OUT_DIR"), "/coin3.wav")),
        include_bytes!(concat!(env!("OUT_DIR"), "/coin4.wav")),
    ] {
        bells.push(load_sound_from_bytes(bytes).await.unwrap());
    }
    let impact = load_sound_from_bytes(include_bytes!(concat!(env!("OUT_DIR"), "/impact.wav")))
        .await
        .unwrap();
    // Native builds crossfade pre-rendered loops; the browser build loops and
    // pitches a bundled engine recording from game.js instead.
    #[cfg(not(target_arch = "wasm32"))]
    let mut engine = Vec::new();
    #[cfg(not(target_arch = "wasm32"))]
    for bytes in [
        &include_bytes!(concat!(env!("OUT_DIR"), "/engine0.wav"))[..],
        &include_bytes!(concat!(env!("OUT_DIR"), "/engine1.wav"))[..],
        &include_bytes!(concat!(env!("OUT_DIR"), "/engine2.wav"))[..],
        &include_bytes!(concat!(env!("OUT_DIR"), "/engine3.wav"))[..],
        &include_bytes!(concat!(env!("OUT_DIR"), "/engine4.wav"))[..],
        &include_bytes!(concat!(env!("OUT_DIR"), "/engine5.wav"))[..],
        &include_bytes!(concat!(env!("OUT_DIR"), "/engine6.wav"))[..],
        &include_bytes!(concat!(env!("OUT_DIR"), "/engine7.wav"))[..],
        &include_bytes!(concat!(env!("OUT_DIR"), "/engine8.wav"))[..],
        &include_bytes!(concat!(env!("OUT_DIR"), "/engine9.wav"))[..],
    ] {
        engine.push(load_sound_from_bytes(bytes).await.unwrap());
    }
    #[cfg(not(target_arch = "wasm32"))]
    for sound in &engine {
        play_sound(
            sound,
            PlaySoundParams {
                looped: true,
                volume: 0.,
            },
        );
    }
    #[cfg(not(target_arch = "wasm32"))]
    let mut engine_levels = [0_f32; 10];
    let mut volume = 0.35;
    let mut pickup_duck = 0_f32;
    let mut started = false;
    let mut tutorial_seen = platform::tutorial_seen();
    let mut tip_remaining = 0_f32;
    let mut paused = false;
    let mut best = 0;
    let ui = ui::Interface::new();
    let mut garage = garage::Garage::load();
    let mut preview_apex = garage.equipped;
    let showroom = Game::new();
    platform::ready();
    let mut frame_start = get_time();
    let mut dt = FRAME_INTERVAL;
    loop {
        let commands = platform::commands();
        let away = commands & 32 != 0;
        #[cfg(not(target_arch = "wasm32"))]
        if is_key_pressed(KeyCode::Escape) {
            break;
        }
        if started && away {
            paused = true;
        }
        if is_key_pressed(KeyCode::M) || commands & 16 != 0 {
            muted = !muted;
        }
        let start_pressed = is_key_pressed(KeyCode::Space) || commands & 1 != 0;
        if start_pressed && (!started || game.crash.is_some()) {
            if preview_apex && !garage.owned {
                if garage.buy_apex() {
                    garage.save();
                }
            } else {
                if game.crash.is_some() {
                    game = Game::new();
                    macroquad::audio::stop_sound(&impact);
                }
                game.top_speed = game::car_top_speed(garage.equipped);
                started = true;
                paused = false;
                tip_remaining = if tutorial_seen { 0. } else { 5. };
                if !tutorial_seen {
                    tutorial_seen = true;
                    platform::finish_tutorial();
                }
            }
        }
        if started
            && game.crash.is_none()
            && !away
            && (is_key_pressed(KeyCode::P) || commands & 8 != 0)
        {
            paused = !paused;
        }
        let left = is_key_pressed(KeyCode::Left) || is_key_pressed(KeyCode::A) || commands & 2 != 0;
        let right =
            is_key_pressed(KeyCode::Right) || is_key_pressed(KeyCode::D) || commands & 4 != 0;
        if started && !paused {
            tip_remaining = (tip_remaining - dt as f32).max(0.);
            let driving = game.crash.is_none();
            let previous_coins = game.coins;
            game.advance((dt as f32).min(0.1), right as i32 - left as i32);
            if game.coins > previous_coins {
                garage.wallet = garage.wallet.saturating_add(game.coins - previous_coins);
                garage.save();
            }
            if !muted && game.landed {
                play_sound(
                    &landing,
                    PlaySoundParams {
                        looped: false,
                        volume: 0.4 + game.speed() * 0.005,
                    },
                );
            }
            for (picked, bell) in game.pickups.iter().zip(&bells) {
                if *picked && !muted {
                    pickup_duck = 0.25;
                    play_sound(
                        if game.trail_complete { &complete } else { bell },
                        PlaySoundParams {
                            looped: false,
                            volume: 0.09,
                        },
                    );
                }
            }
            if driving
                && !muted
                && let Some(hit) = &game.crash
            {
                play_sound(
                    &impact,
                    PlaySoundParams {
                        looped: false,
                        volume: 0.25 + hit.impact * 0.012,
                    },
                );
            }
            best = best.max(game.score());
        }
        pickup_duck = (pickup_duck - dt as f32).max(0.);
        let target_volume = if muted || away {
            0.
        } else if paused || game.crash.is_some() {
            0.12
        } else {
            0.35 - 0.02 * (pickup_duck / 0.16).min(1.)
        };
        if volume != target_volume {
            volume = target_volume;
            set_sound_volume(&music, volume);
        }
        // Crossfade adjacent engine loops across the speed range while the car
        // is running; fade out for menu, pause, mute, blur and crashes.
        #[cfg(not(target_arch = "wasm32"))]
        {
            let engine_fade = 1. - (-dt as f32 * 9.).exp();
            let engine_boost = if started && !paused && game.crash.is_none() && !muted && !away {
                let speed = ((game.speed() - game::START_SPEED)
                    / (game.top_speed - game::START_SPEED))
                    .clamp(0., 1.);
                Some((0.08 + 0.92 * speed, 0.06 + 0.09 * speed))
            } else {
                None
            };
            for (index, sound) in engine.iter().enumerate() {
                let target = engine_boost.map_or(0., |(rev, gain)| {
                    let position = rev * (engine.len() - 1) as f32;
                    (1. - (position - index as f32).abs()).clamp(0., 1.) * gain
                });
                engine_levels[index] += (target - engine_levels[index]) * engine_fade;
                if target == 0. && engine_levels[index] < 0.001 {
                    engine_levels[index] = 0.;
                }
                set_sound_volume(sound, engine_levels[index]);
            }
        }
        let browsing = !started || game.crash.as_ref().is_some_and(|hit| hit.age >= 0.85);
        if browsing {
            scene::draw(&showroom, &textures, true, preview_apex);
        } else {
            scene::draw(&game, &textures, false, garage.equipped);
        }
        let blur = fx::strength(game.speed());
        if started && !paused && !away && game.crash.is_none() && blur > 0. {
            motion.present(blur);
        }
        ui.draw(
            &game,
            started,
            paused,
            muted,
            best,
            preview_apex && !garage.owned,
        );
        if tip_remaining > 0. && !paused && game.crash.is_none() {
            ui.first_drive_tip(commands & 64 != 0, tip_remaining.min(1.));
        }
        if browsing && ui.browse_garage(garage, preview_apex) {
            preview_apex = !preview_apex;
            if garage.select(preview_apex) {
                garage.save();
            }
        }
        platform::report(
            if !started {
                0
            } else if game.crash.is_some() {
                3
            } else if paused {
                2
            } else {
                1
            },
            &game,
            muted,
            if preview_apex && !garage.owned {
                garage::PRICE
            } else {
                0
            },
            garage.wallet,
        );
        next_frame().await;
        // Include drawing and any VSync wait in the frame budget.
        // The web loader paces requestAnimationFrame; never block a browser thread.
        #[cfg(not(target_arch = "wasm32"))]
        {
            let remaining = FRAME_INTERVAL - (get_time() - frame_start);
            if remaining > 0. {
                std::thread::sleep(std::time::Duration::from_secs_f64(remaining));
            }
        }
        let now = get_time();
        dt = now - frame_start;
        frame_start = now;
    }
}

// Repeat the same drive, excluding startup and the first 30 warmup frames.
async fn benchmark_scene(textures: &scenery::Textures) {
    let mut game = Game::new();
    let mut render = Vec::with_capacity(300);
    let mut elapsed = 0.;
    for frame in 0..330 {
        game.advance(1. / 60., 0);
        if game.crash.is_some() {
            game = Game::new();
        }
        let start = get_time();
        scene::draw(&game, textures, false, false);
        let submitted = get_time();
        next_frame().await;
        if frame >= 30 {
            render.push((submitted - start) * 1000.);
            elapsed += get_time() - start;
        }
    }
    render.sort_unstable_by(f64::total_cmp);
    println!(
        "300 frames: {:.1} FPS, scene submission median {:.3} ms, p95 {:.3} ms",
        300. / elapsed,
        render[150],
        render[284]
    );
}
