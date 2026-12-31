//! Render an original 16-bar synth loop once at build time.
use std::f32::consts::TAU;

const RATE: usize = 44100;
const BEAT: usize = RATE / 2;
const BAR: usize = BEAT * 4;

fn frequency(note: i32) -> f32 {
    440. * 2f32.powf((note - 69) as f32 / 12.)
}

pub fn render() {
    let chords = [
        [33, 57, 60, 64, 71],
        [29, 57, 60, 65, 69],
        [36, 55, 60, 64, 67],
        [31, 55, 59, 62, 69],
        [33, 57, 60, 64, 67],
        [29, 53, 57, 60, 64],
        [38, 53, 57, 62, 65],
        [31, 55, 59, 62, 67],
    ];
    let mut mix = vec![0f32; BAR * 16];
    let mut noise = 17u32;
    let mut last = 0.;
    for (i, sample) in mix.iter_mut().enumerate() {
        let bar = i / BAR;
        let chord = chords[bar % 8];
        let t = (i % BAR) as f32 / RATE as f32;
        let beat = t % 0.5;
        let eighth = beat % 0.25;
        let step = (i % BAR) / (BEAT / 2);
        let fade = (t * 8.).min(1.) * ((2. - t) * 6.).min(1.);
        let pad: f32 = chord[1..]
            .iter()
            .map(|&note| {
                let p = TAU * frequency(note) * t;
                p.sin() + (p * 1.003).sin()
            })
            .sum();
        *sample += pad * 0.033 * fade * (1. - 0.65 * (-beat * 9.).exp());
        let bass = TAU * frequency(chord[0] + if step == 5 { 12 } else { 0 }) * eighth;
        let gate = (eighth * 150.).min(1.) * ((0.25 - eighth) * 30.).min(1.);
        *sample += (bass.sin() + 0.25 * (2. * bass).sin()) * 0.19 * gate * (-eighth * 4.).exp();

        // Pitch-swept kick, filtered noise hats and a snare on beats two and four.
        noise = noise.wrapping_mul(1664525).wrapping_add(1013904223);
        let white = noise as f32 / u32::MAX as f32 * 2. - 1.;
        let high = white - last;
        last = white;
        *sample += 0.38
            * (TAU * (49. * beat + 2.1 * (1. - (-beat * 42.).exp()))).sin()
            * (-beat * 14.).exp();
        *sample += high * if step % 2 == 1 { 0.075 } else { 0.035 } * (-eighth * 55.).exp();
        if step == 2 || step == 6 {
            *sample += (white * 0.17 + 0.09 * (TAU * 185. * beat).sin()) * (-beat * 19.).exp();
        }
    }
    // A syncopated lead with echoes that wrap into the next pass.
    for bar in 0..16 {
        let chord = chords[bar % 8];
        for (step, voice) in [(0, 2), (3, 3), (6, 4), (10, 3), (12, 1), (15, 2)] {
            if bar < 4 && step > 6 {
                continue;
            }
            let note = chord[voice] + if bar >= 8 && step < 7 { 12 } else { 0 };
            for j in 0..BEAT {
                let t = j as f32 / RATE as f32;
                let p = TAU * frequency(note) * t;
                let pluck = (p.sin() + 0.32 * (2. * p).sin())
                    * 0.12
                    * (t * 140.).min(1.)
                    * (-10. * t).exp();
                for (echo, gain) in [1., 0.33, 0.13].into_iter().enumerate() {
                    let index = (bar * BAR + step * BEAT / 4 + j + echo * 3 * BEAT / 4) % mix.len();
                    mix[index] += pluck * gain;
                }
            }
        }
    }
    write("drive.wav", mix);
    let mut low = 0.;
    let impact = (0..RATE).map(|i| {
        let t = i as f32 / RATE as f32;
        noise = noise.wrapping_mul(1664525).wrapping_add(1013904223);
        let white = noise as f32 / u32::MAX as f32 * 2. - 1.;
        low += 0.085 * (white - low);
        let thump = (TAU * (44. * t + 2. * (1. - (-30. * t).exp()))).sin();
        (thump + white) * (-17. * t).exp()
            + low * 2.3 * (-5. * t).exp()
            + white * 0.23 * (t * 130.).sin().abs() * (-4. * t).exp()
    });
    write("impact.wav", impact);
    // A bright metallic attack over a short rising two-note chime.
    let chime = |note, t: f32| {
        if !(0.0..0.18).contains(&t) {
            return 0.;
        }
        let phase = TAU * frequency(note) * t;
        let attack = (1. - (-850. * t).exp()) * (-35. * t).exp();
        let ping = 0.74 * phase.sin() + 0.25 * (phase * 2.04).sin() + 0.12 * (phase * 3.17).sin();
        let u = (t - 0.027).max(0.);
        let ring =
            (TAU * frequency(note + 7) * u).sin() * (1. - (-550. * u).exp()) * (-25. * u).exp();
        (attack * ping + 0.63 * ring) * ((0.18 - t) * 80.).min(1.)
    };
    for (i, note) in [69, 71, 72, 76, 74].into_iter().enumerate() {
        write(
            &format!("coin{i}.wav"),
            (0..RATE / 5).map(|n| chime(note, n as f32 / RATE as f32)),
        );
    }
    write(
        "complete.wav",
        (0..RATE / 3).map(|n| {
            let t = n as f32 / RATE as f32;
            chime(76, t) + 0.72 * chime(79, t - 0.064) + 0.5 * chime(81, t - 0.128)
        }),
    );
    // Two tire contacts followed by a short low-frequency suspension thud.
    low = 0.;
    let landing = (0..RATE / 2).map(|i| {
        noise = noise.wrapping_mul(1664525).wrapping_add(1013904223);
        low += 0.055 * (noise as f32 / u32::MAX as f32 * 2. - 1. - low);
        let contact = |t: f32| {
            if t < 0. {
                return 0.;
            }
            let body = (TAU * (57. * t + 0.85 * (1. - (-48. * t).exp()))).sin();
            (body * 0.85 + 0.3 * (TAU * 131. * t).sin() + low * 1.25)
                * (1. - (-550. * t).exp())
                * (-16. * t).exp()
        };
        let t = i as f32 / RATE as f32;
        contact(t) + 0.55 * contact(t - 0.068)
    });
    write("landing.wav", landing);

    // Ten seamless one-second engine loops, each an integer number of firing
    // pulses per loop so pitch and harmonics line up across the loop point.
    // They are played together and crossfaded by the game as the car speeds up.
    let frames = RATE;
    let layers = [48usize, 60, 68, 80, 92, 108, 128, 148, 172, 200];
    for (layer, &cycles) in layers.iter().enumerate() {
        let position = layer as f32 / (layers.len() - 1) as f32;
        let fundamental = cycles as f32;
        // Exhaust brightness opens up as engine speed rises.
        let cutoff = 420. + 1150. * position;
        let mut harmonics = Vec::new();
        for h in 1..=16usize {
            let frequency = fundamental * h as f32;
            let rolloff = (-frequency / cutoff).exp();
            let exhaust = 1. + 0.75 * (-((frequency - 170.) / 100.).powi(2)).exp();
            let gain = rolloff / (h as f32).powf(0.78) * exhaust;
            if gain > 0.0008 {
                harmonics.push((h as f32, gain));
            }
        }
        // Airflow texture built from partials on the loop's 1 Hz grid, so it
        // wraps cleanly with a pink-ish slope and a mid-band presence lift.
        let mut state = 0x9e37_79b9u32 ^ (layer as u32 + 1).wrapping_mul(0x85eb_ca6b);
        let mut random = || {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            state as f32 / u32::MAX as f32
        };
        let mut air = Vec::new();
        for _ in 0..36 {
            let frequency = 90. + random() * 2300.;
            let k = frequency.round().max(1.) as usize;
            let phase = random() * TAU;
            let presence = 0.45 + 0.55 * (-((frequency - 520.) / 520.).powi(2)).exp();
            let gain = 0.055 * presence / (frequency / 200.).sqrt();
            air.push((k as f32, phase, gain));
        }
        let half = cycles / 2;
        let mut engine = Vec::with_capacity(frames);
        for i in 0..frames {
            let u = i as f32 / frames as f32;
            let phase = TAU * cycles as f32 * u;
            let cycle = (cycles as f32 * u).fract();
            // Soft firing pulse: quick pressure rise then an exhaust decay.
            let pulse = (1. - (-cycle * 55.).exp()) * (-cycle * 4.2).exp();
            let tone: f32 = harmonics
                .iter()
                .map(|&(h, gain)| gain * (phase * h).sin())
                .sum();
            let texture: f32 = air
                .iter()
                .map(|&(k, offset, gain)| gain * (TAU * k * u + offset).sin())
                .sum();
            // Alternating bank lope gives a V-engine burble at half firing rate.
            let lope = 0.82 + 0.18 * (TAU * half as f32 * u + 0.4).sin();
            engine
                .push((tone * (0.72 + 0.28 * pulse) * lope + texture * (0.6 + 0.4 * pulse)) * 0.9);
        }
        // Match RMS so layers crossfade at a similar perceived level.
        let rms = (engine.iter().map(|s| s * s).sum::<f32>() / frames as f32).sqrt();
        let peak = engine.iter().fold(0f32, |max, s| max.max(s.abs()));
        let scale = (0.22 / rms.max(0.001)).min(0.95 / peak.max(0.001));
        for sample in &mut engine {
            *sample *= scale;
        }
        write(&format!("engine{layer}.wav"), engine);
    }
}

fn write(name: &str, mix: impl IntoIterator<Item = f32>) {
    let path = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap()).join(name);
    let mut writer = hound::WavWriter::create(
        path,
        hound::WavSpec {
            channels: 1,
            sample_rate: RATE as u32,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        },
    )
    .unwrap();
    for sample in mix {
        writer
            .write_sample((sample.tanh() * 32000.) as i16)
            .unwrap();
    }
    writer.finalize().unwrap();
}
