#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
uniform mat4 Model;
uniform mat4 Projection;
varying highp vec3 world;
varying lowp vec4 color;
varying highp vec2 uv;
void main() {
    vec4 p = Model * vec4(position, 1.0);
    world = p.xyz;
    color = color0 / 255.0;
    uv = texcoord;
    gl_Position = Projection * p;
}
