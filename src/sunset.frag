#version 100
#ifdef GL_OES_standard_derivatives
#extension GL_OES_standard_derivatives : enable
#endif
precision highp float;
varying highp vec3 world;
varying lowp vec4 color;
varying highp vec2 uv;
uniform sampler2D Texture;
// Streetlight offset, vehicle x, heading and brake intensity.
uniform vec4 Drive;
uniform vec2 TunnelZ;

void main() {
    vec4 albedo = texture2D(Texture, uv) * color;
    float distance = max(0.0, -world.z);
    float edge = abs(world.x);
    vec3 light = vec3(0.76, 0.78, 0.92);
    #ifdef GL_OES_standard_derivatives
    vec3 n = normalize(cross(dFdx(world), dFdy(world)));
    float sun = max(dot(n, normalize(vec3(0.5,0.58,-0.72))), 0.0);
    light += vec3(0.58,0.32,0.13)*sun;
    #endif
    // Pools of warm light follow the moving street lamps.
    float dz = mod(world.z - Drive.x + 9.0, 18.0) - 9.0;
    vec2 lamp = vec2((edge - 4.32)*0.32, dz*0.23);
    float pool = exp(-dot(lamp,lamp));
    light += vec3(0.63,0.44,0.20)*pool;
    vec3 rgb = albedo.rgb * light;
    if (albedo.r > 0.88 && albedo.g > 0.55)
        rgb = max(rgb, albedo.rgb);

    if (edge < 5.5 && world.y < 1.6) {
        float s = sin(Drive.z), c = cos(Drive.z);
        vec2 local = mat2(c,s,-s,c)*vec2(world.x-Drive.y,world.z);
        float d = -local.y - 1.8;
        float beam = (abs(local.x)-0.68)/(0.48+0.135*max(d,0.0));
        float headlights = exp(-beam*beam)*smoothstep(0.0,1.2,d)*(1.0-smoothstep(3.0,16.0,d));
        rgb += vec3(0.32,0.31,0.26)*headlights*(1.0-smoothstep(0.25,1.5,world.y));
        if (world.y < 0.018) {
            // Streaked reflections on the asphalt, with grain from the road texture.
            float gloss = smoothstep(0.16,0.4,albedo.r);
            float streak = (edge-4.32)*2.3;
            rgb += vec3(0.36,0.22,0.09)*pool*gloss*exp(-streak*streak);
            float sunset = (world.x-0.45-0.035*distance)/(0.85+0.035*distance);
            rgb += vec3(0.44,0.21,0.10)*gloss*exp(-sunset*sunset)*smoothstep(1.0,22.0,distance);
            vec2 rear = vec2((abs(local.x)-0.66)*2.5,(local.y-2.2)*0.76);
            rgb += vec3(0.65,0.035,0.01)*Drive.w*exp(-dot(rear,rear));
        }
    }
    float fog = 1.0-exp(-0.00013*distance*distance);
    // Keep the center of the roadway legible through the sunset haze.
    float strength = mix(0.58,1.0,smoothstep(4.8,10.0,edge));
    float tunnel = smoothstep(TunnelZ.x,TunnelZ.x+7.0,world.z)
                 * (1.0-smoothstep(TunnelZ.y-7.0,TunnelZ.y,world.z));
    rgb = mix(rgb,mix(vec3(0.89,0.54,0.46),vec3(0.12,0.10,0.23),tunnel),fog*strength);
    gl_FragColor = vec4(rgb,albedo.a);
}
