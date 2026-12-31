#[cfg(target_arch = "wasm32")]
use macroquad::miniquad::{BlendFactor, BlendState, BlendValue, Equation};
use macroquad::prelude::*;

pub fn strength(speed: f32) -> f32 {
    const ONSET_KMH: f32 = 120.;
    let t = ((speed * 3.6 - ONSET_KMH) / (crate::game::TOP_SPEED * 3.6 - ONSET_KMH)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

pub struct MotionBlur {
    material: Material,
}

impl MotionBlur {
    pub fn new() -> Self {
        // The browser build draws lightweight radial speed streaks instead of
        // copying the entire framebuffer into a screen texture every frame.
        #[cfg(target_arch = "wasm32")]
        let fragment = STREAK_FRAGMENT;
        #[cfg(not(target_arch = "wasm32"))]
        let fragment = FRAGMENT;
        #[cfg(target_arch = "wasm32")]
        let pipeline_params = PipelineParams {
            color_blend: Some(BlendState::new(
                Equation::Add,
                BlendFactor::Value(BlendValue::SourceAlpha),
                BlendFactor::OneMinusValue(BlendValue::SourceAlpha),
            )),
            ..Default::default()
        };
        #[cfg(not(target_arch = "wasm32"))]
        let pipeline_params = PipelineParams::default();
        let material = load_material(
            ShaderSource::Glsl {
                vertex: VERTEX,
                fragment,
            },
            MaterialParams {
                pipeline_params,
                uniforms: vec![UniformDesc::new("Reach", UniformType::Float2)],
                ..Default::default()
            },
        )
        .expect("motion blur shader");
        Self { material }
    }

    pub fn present(&self, strength: f32) {
        let (w, h) = (screen_width(), screen_height());
        if w < 1. || h < 1. {
            return;
        }
        #[cfg(target_arch = "wasm32")]
        self.material.set_uniform("Reach", vec2(strength, 0.));
        #[cfg(not(target_arch = "wasm32"))]
        self.material.set_uniform(
            "Reach",
            vec2(3. / w, 3. / h) * strength / screen_dpi_scale(),
        );
        gl_use_material(&self.material);
        // Only these strips can write pixels. The central 72% stays on the
        // original framebuffer, even when the display's pixel density changes.
        let strip = w * 0.14;
        draw_rectangle(0., 0., strip, h, WHITE);
        draw_rectangle(w - strip, 0., strip, h, WHITE);
        gl_use_default_material();
    }
}

const VERTEX: &str = "#version 100
attribute vec3 position;
varying highp vec2 uv;
uniform mat4 Model;
uniform mat4 Projection;
void main() {
    gl_Position = Projection * Model * vec4(position, 1.0);
    uv = gl_Position.xy * 0.5 + 0.5;
}
";

#[cfg(not(target_arch = "wasm32"))]
const FRAGMENT: &str = "#version 100
precision highp float;
varying highp vec2 uv;
uniform sampler2D _ScreenTexture;
uniform vec2 Reach;
void main() {
    vec2 ray = uv - vec2(0.5, 0.74);
    float edge = smoothstep(0.40, 0.50, abs(ray.x));
    float nearField = 1.0 - smoothstep(0.45, 0.85, uv.y);
    vec2 trail = normalize(ray) * Reach * edge * nearField;
    vec3 rgb = texture2D(_ScreenTexture, uv).rgb * 0.75;
    rgb += texture2D(_ScreenTexture, uv - trail * 0.5).rgb * 0.18;
    rgb += texture2D(_ScreenTexture, uv - trail).rgb * 0.07;
    gl_FragColor = vec4(rgb, 1.0);
}
";

#[cfg(target_arch = "wasm32")]
const STREAK_FRAGMENT: &str = "#version 100
precision highp float;
varying highp vec2 uv;
uniform vec2 Reach;
void main() {
    vec2 ray = uv - vec2(0.5, 0.74);
    float radius = length(ray);
    float angle = atan(ray.y, ray.x);
    float edge = smoothstep(0.34, 0.48, abs(ray.x));
    float nearField = 1.0 - smoothstep(0.36, 0.92, uv.y);
    float lines = sin(angle * 64.0) * sin(angle * 27.0 + 1.7);
    float streaks = smoothstep(0.5, 0.95, lines * 0.5 + 0.5);
    float travel = smoothstep(0.03, 0.4, radius);
    float alpha = streaks * edge * nearField * travel * clamp(Reach.x, 0.0, 1.0) * 0.42;
    gl_FragColor = vec4(1.0, 0.86, 0.68, alpha);
}
";
