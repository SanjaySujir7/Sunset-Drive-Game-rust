use crate::game::Game;
use macroquad::prelude::*;

pub struct Interface {
    display: Font,
    label: Font,
    shade: Texture2D,
}

// Slanted edges echo the car's racing stripes.
fn stripe(x: f32, y: f32, w: f32, h: f32, color: Color) {
    let a = vec2(x + h * 0.24, y);
    let b = a + Vec2::X * w;
    let c = vec2(x, y + h);
    let d = c + Vec2::X * w;
    draw_triangle(a, b, c, color);
    draw_triangle(c, b, d, color);
}

impl Interface {
    pub fn new() -> Self {
        let display =
            load_ttf_font_from_bytes(include_bytes!("BarlowCondensed-ExtraBoldItalic.ttf"))
                .unwrap();
        let label =
            load_ttf_font_from_bytes(include_bytes!("BarlowCondensed-SemiBold.ttf")).unwrap();
        for (font, size) in [(&display, 96), (&label, 36)] {
            measure_text(
                "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789   ./+-",
                Some(font),
                size,
                1.,
            );
        }
        let mut fade = Image::gen_image_color(1, 128, WHITE);
        for i in 0..128 {
            fade.set_pixel(
                0,
                i,
                Color::new(0.03, 0.025, 0.11, (1. - i as f32 / 127.).powi(2)),
            );
        }
        Self {
            display,
            label,
            shade: Texture2D::from_image(&fade),
        }
    }

    pub fn draw(&self, game: &Game, started: bool, paused: bool, muted: bool, best: u32) {
        let (w, h) = (screen_width(), screen_height());
        let s = (w / 980.).min(h / 640.);
        let center = w * 0.5;
        let orange = Color::from_hex(0xff7139);
        let gold = Color::from_hex(0xffcb60);
        let cream = Color::from_hex(0xfff5df);
        let ink = Color::from_hex(0x181326);
        let label =
            |text: &str, x: f32, y: f32, size: f32, color: Color, bold: bool, align: f32| {
                let (font, base) = if bold {
                    (&self.display, 96)
                } else {
                    (&self.label, 36)
                };
                let scale = size * s / base as f32;
                let width = measure_text(text, Some(font), base, scale).width;
                draw_text_ex(
                    text,
                    x - align * width,
                    y,
                    TextParams {
                        font: Some(font),
                        font_size: base,
                        font_scale: scale,
                        color,
                        ..Default::default()
                    },
                );
                width
            };
        let menu = !started || paused || game.crash.as_ref().is_some_and(|c| c.age >= 0.85);
        for bottom in [false, true] {
            let depth = if menu { h * 0.46 } else { 190. * s };
            draw_texture_ex(
                &self.shade,
                0.,
                if bottom { h - depth } else { 0. },
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(w, depth)),
                    flip_y: bottom,
                    ..Default::default()
                },
            );
        }
        if menu {
            let (first, second, action) = if paused {
                ("DRIVE", "PAUSED", "P    /    RESUME")
            } else if game.crash.is_some() {
                ("RUN", "OVER", "SPACE    /    RETRY")
            } else {
                ("SUNSET", "DRIVE", "SPACE    /    START")
            };
            let size = 110.;
            let width = |t: &str| measure_text(t, Some(&self.display), 96, size * s / 96.).width;
            let x = center - (width(first) + width(second) + 16. * s) / 2.;
            let y = h * 0.215;
            let right = x + width(first) + 16. * s;
            for (offset, color) in [(7., ink), (3., Color::from_hex(0x972f33)), (0., cream)] {
                label(
                    first,
                    x - offset * s * 0.3,
                    y + offset * s,
                    size,
                    color,
                    true,
                    0.,
                );
                label(
                    second,
                    right - offset * s * 0.3,
                    y + offset * s,
                    size,
                    if offset == 0. { gold } else { color },
                    true,
                    0.,
                );
            }
            let line = if let Some(hit) = &game.crash {
                format!(
                    "SCORE  {}      /      BEST  {}      /      IMPACT  {:.0} KM/H      /      CLOSE PASSES  {}",
                    game.score(),
                    best,
                    hit.impact * 3.6,
                    game.near_misses
                )
            } else if paused {
                format!(
                    "SCORE  {}      /      COINS  {}      /      STREAK  {}",
                    game.score(),
                    game.coins,
                    game.streak
                )
            } else {
                String::new()
            };
            if !line.is_empty() {
                stripe(center - 250. * s, y + 14. * s, 490. * s, 36. * s, ink);
                label(&line, center, y + 39. * s, 21., cream, false, 0.5);
            }
            let top = h - 105. * s;
            stripe(center - 119. * s, top, 226. * s, 50. * s, orange);
            for i in 0..3 {
                stripe(
                    center - (132. + 11. * i as f32) * s,
                    top,
                    6. * s,
                    50. * s,
                    gold,
                );
                stripe(
                    center + (114. + 11. * i as f32) * s,
                    top,
                    6. * s,
                    50. * s,
                    gold,
                );
            }
            label(action, center, top + 35. * s, 31., ink, true, 0.5);
            label(
                if muted {
                    "A D  /  ARROWS     STEER          P     PAUSE          M     SOUND OFF"
                } else {
                    "A D  /  ARROWS     STEER          P     PAUSE          M     SOUND ON"
                },
                center,
                h - 21. * s,
                21.,
                cream,
                false,
                0.5,
            );
            return;
        }

        let margin = 28. * s;
        label("SCORE", margin, 31. * s, 20., gold, false, 0.);
        label(
            &format!("{:06}", game.score()),
            margin,
            72. * s,
            54.,
            cream,
            true,
            0.,
        );
        label(
            &format!("BEST   {best:06}"),
            margin,
            98. * s,
            21.,
            cream,
            false,
            0.,
        );
        label("COINS", w - margin, 31. * s, 20., gold, false, 1.);
        label(
            &format!("{:03}", game.coins),
            w - margin,
            72. * s,
            54.,
            gold,
            true,
            1.,
        );
        label(
            &format!("STREAK   {}", game.streak),
            w - margin,
            98. * s,
            21.,
            cream,
            false,
            1.,
        );
        let speed = game.speed() * 3.6;
        label(
            &format!("{speed:.0}"),
            w - 85. * s,
            h - 40. * s,
            62.,
            cream,
            true,
            1.,
        );
        label("KM/H", w - margin, h - 42. * s, 24., gold, false, 1.);
        for i in 0..18 {
            let color = if i as f32 * 8. >= speed {
                Color::new(1., 1., 1., 0.23)
            } else if i < 12 {
                gold
            } else {
                orange
            };
            stripe(
                w - (209. - 10. * i as f32) * s,
                h - 30. * s,
                7. * s,
                10. * s,
                color,
            );
        }
        if muted {
            label("SOUND OFF", margin, h - 24. * s, 20., cream, false, 0.);
        }
        if game.crash.is_none() && (game.perfect_timer > 0. || game.bonus_timer > 0.) {
            let msg = if game.perfect_timer > 0. {
                format!("PERFECT TRAIL   +{}", 100 * game.streak.min(5))
            } else {
                "CLOSE PASS   +150".to_string()
            };
            label(&msg, center, 62. * s, 32., gold, true, 0.5);
        }
    }
}
