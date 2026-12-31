use crate::game::Game;
use macroquad::prelude::*;

pub struct Interface {
    display: Font,
    label: Font,
    shade: Texture2D,
}

// Small 2D coin matching the star face of the gold pickups in the scene.
fn coin_icon(cx: f32, cy: f32, r: f32) {
    draw_circle(
        cx + r * 0.10,
        cy + r * 0.14,
        r,
        Color::new(0.02, 0.015, 0.05, 0.45),
    );
    draw_circle(cx, cy, r, Color::from_hex(0x9c5109));
    draw_circle(cx, cy - r * 0.05, r * 0.88, Color::from_hex(0xffb92f));
    draw_circle(cx, cy, r * 0.70, Color::from_hex(0xffe06b));
    let center = vec2(cx, cy);
    for i in 0..10 {
        let a = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.;
        let next = a + std::f32::consts::PI / 5.;
        let radius = if i % 2 == 0 { r * 0.52 } else { r * 0.23 };
        let next_radius = if (i + 1) % 2 == 0 { r * 0.52 } else { r * 0.23 };
        let p = center + vec2(a.cos(), a.sin()) * radius;
        let q = center + vec2(next.cos(), next.sin()) * next_radius;
        draw_triangle(center, p, q, Color::from_hex(0xfff8b5));
    }
    draw_circle(
        cx - r * 0.42,
        cy - r * 0.46,
        r * 0.12,
        Color::new(1., 1., 1., 0.6),
    );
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
    pub fn first_drive_tip(&self, touch: bool, opacity: f32) {
        let w = screen_width();
        let h = screen_height();
        let width = (w - 24.).min(400.);
        let top = if w < h {
            74. + 96. * (w / 570.).min(h / 640.)
        } else {
            64.
        };
        draw_rectangle(
            (w - width) * 0.5,
            top,
            width,
            58.,
            Color::new(0.09, 0.07, 0.14, 0.93 * opacity),
        );
        let controls = if touch {
            "Swipe sideways to steer."
        } else {
            "Steer with A/D or the arrow keys."
        };
        for (text, size, baseline, mut color) in [
            (
                "Dodge traffic and collect coins.",
                24,
                25.,
                Color::from_hex(0xffcb60),
            ),
            (controls, 19, 48., WHITE),
        ] {
            color.a = opacity;
            let measured = measure_text(text, Some(&self.label), size, 1.).width;
            let scale = ((width - 18.) / measured).min(1.);
            draw_text_ex(
                text,
                (w - measured * scale) * 0.5,
                top + baseline,
                TextParams {
                    font: Some(&self.label),
                    font_size: size,
                    font_scale: scale,
                    color,
                    ..Default::default()
                },
            );
        }
    }
    // Both arrows wrap to the other car in the two-car lineup.
    pub fn browse_garage(&self, garage: crate::garage::Garage, apex: bool) -> bool {
        let (w, h) = (screen_width(), screen_height());
        let width = (w - 16.).min(410.);
        let rect = Rect::new(
            (w - width) * 0.5,
            h - (h * 0.34).clamp(140., 204.),
            width,
            50.,
        );
        draw_rectangle(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            Color::new(0.07, 0.06, 0.11, 0.94),
        );
        let gold = Color::from_hex(0xffcb60);
        // Keep the wallet outside the carousel and clear of the web controls.
        let wallet = garage.wallet.to_string();
        let label_size = if w < 600. { 24 } else { 30 };
        let amount_size = label_size + 12;
        let label_width = measure_text("YOUR COINS", Some(&self.label), label_size, 1.).width;
        let amount_width = measure_text(&wallet, Some(&self.display), amount_size, 1.).width;
        let badge_width = (label_width + 24.).max(amount_width + 48.);
        let amount_y = 12. + label_size as f32 + amount_size as f32;
        draw_rectangle(8., 8., badge_width, amount_y, Color::from_hex(0x191425));
        draw_rectangle(8., 8., badge_width, 3., gold);
        draw_text_ex(
            "YOUR COINS",
            20.,
            12. + label_size as f32,
            TextParams {
                font: Some(&self.label),
                font_size: label_size,
                color: gold,
                ..Default::default()
            },
        );
        coin_icon(30., amount_y - amount_size as f32 * 0.31, 11.);
        draw_text_ex(
            &wallet,
            48.,
            amount_y,
            TextParams {
                font: Some(&self.display),
                font_size: amount_size,
                color: WHITE,
                ..Default::default()
            },
        );
        let mut browse = is_key_pressed(KeyCode::Left) || is_key_pressed(KeyCode::Right);
        for dir in [-1., 1.] {
            let x = w * 0.5 + dir * (width * 0.5 - 24.);
            let y = rect.y + 25.;
            draw_rectangle(x - 22., y - 22., 44., 44., Color::from_hex(0x352e3b));
            draw_line(x - dir * 4., y - 8., x + dir * 4., y, 3., gold);
            draw_line(x + dir * 4., y, x - dir * 4., y + 8., 3., gold);
            browse |= is_mouse_button_pressed(MouseButton::Left)
                && Rect::new(x - 24., rect.y, 48., rect.h).contains(mouse_position().into());
        }
        let name = if apex { "APEX RS" } else { "SUNSET GT" };
        let status = if apex && !garage.owned {
            "LOCKED"
        } else {
            "SELECTED"
        };
        let title = format!("{name}  /  {status}");
        let spec = format!(
            "TOP SPEED  {:.0} KM/H",
            crate::game::car_top_speed(apex) * 3.6
        );
        for (text, size, baseline, color) in [(&title, 22, 23., WHITE), (&spec, 16, 43., gold)] {
            let metrics = measure_text(text, Some(&self.label), size, 1.);
            draw_text_ex(
                text,
                (w - metrics.width) * 0.5,
                rect.y + baseline,
                TextParams {
                    font: Some(&self.label),
                    font_size: size,
                    color,
                    ..Default::default()
                },
            );
        }
        browse
    }

    pub fn new() -> Self {
        let display =
            load_ttf_font_from_bytes(include_bytes!("BarlowCondensed-ExtraBoldItalic.ttf"))
                .unwrap();
        let label =
            load_ttf_font_from_bytes(include_bytes!("BarlowCondensed-SemiBold.ttf")).unwrap();
        for (font, size) in [(&display, 96), (&label, 36)] {
            measure_text(
                "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789   ./+-·",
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

    pub fn draw(
        &self,
        game: &Game,
        started: bool,
        paused: bool,
        muted: bool,
        best: u32,
        locked: bool,
    ) {
        let (w, h) = (screen_width(), screen_height());
        let portrait = h > w;
        let s = (w / if portrait { 570. } else { 980. }).min(h / 640.);
        let center = w * 0.5;
        let web = cfg!(target_arch = "wasm32");
        let orange = Color::from_hex(0xff7139);
        let gold = Color::from_hex(0xffcb60);
        let cream = Color::from_hex(0xfff5df);
        let ink = Color::from_hex(0x181326);
        let soft = Color::new(1., 0.94, 0.83, 0.68);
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
            let size = if portrait { 74. } else { 104. };
            let width = |t: &str| measure_text(t, Some(&self.display), 96, size * s / 96.).width;
            let x = center - (width(first) + width(second) + 14. * s) / 2.;
            let y = if portrait { h * 0.21 } else { 68. + 104. * s };
            let right = x + width(first) + 14. * s;
            for (offset, color) in [
                (8., Color::new(0.03, 0.025, 0.09, 0.8)),
                (4., Color::from_hex(0x972f33)),
                (0., cream),
            ] {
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
            let tagline = "DODGE TRAFFIC  ·  CHAIN COINS  ·  CHASE THE SUNSET";
            let (line, stats) = if portrait && game.crash.is_some() {
                (
                    format!(
                        "SCORE  {}   ·   BEST  {}   ·   CLOSE PASSES  {}",
                        game.score(),
                        best,
                        game.near_misses
                    ),
                    true,
                )
            } else if let Some(hit) = &game.crash {
                (
                    format!(
                        "SCORE  {}   ·   BEST  {}   ·   IMPACT  {:.0} KM/H   ·   CLOSE PASSES  {}",
                        game.score(),
                        best,
                        hit.impact * 3.6,
                        game.near_misses
                    ),
                    true,
                )
            } else if paused {
                (
                    format!(
                        "SCORE  {}   ·   COINS  {}   ·   STREAK  {}",
                        game.score(),
                        game.coins,
                        game.streak
                    ),
                    true,
                )
            } else {
                (tagline.to_string(), false)
            };
            let line_y = y + 34. * s;
            if stats {
                let line_w = measure_text(&line, Some(&self.label), 36, 20. * s / 36.).width;
                let pill = line_w + 46. * s;
                stripe(
                    center - pill * 0.5,
                    line_y - 25. * s,
                    pill,
                    42. * s,
                    Color::new(0.04, 0.03, 0.085, 0.82),
                );
                draw_rectangle(center - pill * 0.5, line_y - 25. * s, 4. * s, 42. * s, gold);
                label(&line, center, line_y + 2. * s, 20., cream, false, 0.5);
            } else {
                label(&line, center, line_y + 4. * s, 20., soft, false, 0.5);
            }
            // On the web, the surrounding HTML controls supply the primary
            // action and keyboard hints so the two interfaces never overlap.
            if !web {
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
                let purchase = format!("SPACE / BUY · {} COINS", crate::garage::PRICE);
                if locked {
                    label(
                        &format!("TOP SPEED  {:.0} KM/H", crate::game::APEX_TOP_SPEED * 3.6),
                        center,
                        top - 5. * s,
                        20.,
                        gold,
                        false,
                        0.5,
                    );
                }
                label(
                    if locked { &purchase } else { action },
                    center,
                    top + 35. * s,
                    31.,
                    ink,
                    true,
                    0.5,
                );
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
            }
            return;
        }

        let panel = |x: f32, y: f32, pw: f32, ph: f32, accent: Color| {
            draw_rectangle(x, y, pw, ph, Color::new(0.045, 0.035, 0.085, 0.64));
            draw_rectangle(x, y, pw, 3. * s, accent);
            draw_rectangle_lines(x, y, pw, ph, 1.2 * s, Color::new(1., 0.85, 0.65, 0.16));
        };
        let top = if portrait && web { 70. } else { 18. * s };
        let margin = 28. * s;
        let card_w = 204. * s;
        let card_h = 92. * s;
        let left_x = margin - 14. * s;
        panel(left_x, top, card_w, card_h, orange);
        label("SCORE", margin, top + 22. * s, 17., gold, false, 0.);
        label(
            &format!("{:06}", game.score()),
            margin,
            top + 61. * s,
            46.,
            cream,
            true,
            0.,
        );
        label(
            &format!("BEST  {best:06}"),
            margin,
            top + 81. * s,
            17.,
            soft,
            false,
            0.,
        );

        let right_x = w - margin - card_w + 14. * s;
        panel(right_x, top, card_w, card_h, gold);
        label("COINS", w - margin, top + 22. * s, 17., gold, false, 1.);
        coin_icon(right_x + 32. * s, top + 44. * s, 18. * s);
        label(
            &format!("{:03}", game.coins),
            w - margin,
            top + 61. * s,
            46.,
            gold,
            true,
            1.,
        );
        label(
            &format!("STREAK  {}", game.streak),
            w - margin,
            top + 81. * s,
            17.,
            soft,
            false,
            1.,
        );

        let speed = game.speed() * 3.6;
        let speed_w = 194. * s;
        let speed_h = 72. * s;
        let speed_x = center - speed_w * 0.5;
        let speed_y = h - speed_h - 30. * s;
        draw_rectangle(
            speed_x,
            speed_y,
            speed_w,
            speed_h,
            Color::new(0.045, 0.035, 0.085, 0.7),
        );
        draw_rectangle(speed_x, speed_y, speed_w * 0.56, 3. * s, orange);
        draw_rectangle(
            speed_x + speed_w * 0.56,
            speed_y,
            speed_w * 0.44,
            3. * s,
            gold,
        );
        draw_rectangle_lines(
            speed_x,
            speed_y,
            speed_w,
            speed_h,
            1.2 * s,
            Color::new(1., 0.85, 0.65, 0.16),
        );
        let bars = 18;
        let pad = 12. * s;
        let gap = 3. * s;
        let bar_w = (speed_w - 2. * pad - gap * (bars as f32 - 1.)) / bars as f32;
        for i in 0..bars {
            let lit = (i as f32 + 0.5) / bars as f32 <= game.speed() / game.top_speed;
            let color = if !lit {
                Color::new(1., 1., 1., 0.16)
            } else if i < 12 {
                gold
            } else {
                orange
            };
            draw_rectangle(
                speed_x + pad + i as f32 * (bar_w + gap),
                speed_y + 10. * s,
                bar_w,
                4. * s,
                color,
            );
        }
        label(
            &format!("{speed:.0}"),
            center + 10. * s,
            speed_y + 58. * s,
            40.,
            cream,
            true,
            1.,
        );
        label(
            "KM/H",
            center + 18. * s,
            speed_y + 56. * s,
            18.,
            gold,
            false,
            0.,
        );
        if muted && !web {
            label("SOUND OFF", margin, h - 26. * s, 18., soft, false, 0.);
        }
        if game.crash.is_none() && (game.perfect_timer > 0. || game.bonus_timer > 0.) {
            let pass_progress = game.near_misses % crate::game::CLOSE_PASS_GOAL;
            let msg = if game.bonus_timer > 0. && pass_progress == 0 {
                format!(
                    "TRIPLE CLOSE PASS   +{}",
                    150 + crate::game::CLOSE_PASS_BONUS
                )
            } else if game.perfect_timer > 0. {
                format!("PERFECT TRAIL   +{}", 100 * game.streak.min(5))
            } else {
                format!(
                    "CLOSE PASS  {pass_progress}/{}   +150",
                    crate::game::CLOSE_PASS_GOAL
                )
            };
            let ty = (top + 112. * s).max(88.);
            let tw = measure_text(&msg, Some(&self.label), 36, 28. * s / 36.).width;
            let pw = tw + 46. * s;
            let py = ty - 30. * s;
            stripe(
                center - pw * 0.5,
                py,
                pw,
                42. * s,
                Color::new(0.045, 0.035, 0.085, 0.88),
            );
            draw_rectangle(center - pw * 0.5, py, 4. * s, 42. * s, gold);
            label(&msg, center, ty, 28., gold, true, 0.5);
        }
    }
}
