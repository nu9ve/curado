#include <metal_stdlib>
using namespace metal;
struct U { float time; float energy; float aspect; float peak; float4 accent; float4 settings; float4 camera; float4 bands; };
struct V { float4 position [[position]]; float3 color; };
struct Screen { float4 position [[position]]; float2 uv; };
// camera.z carries the skin, camera.w the onset envelope. The secondary
// color is derived from the user's accent before the selected palette shift.
float3 pigment(constant U& u, float phase) {
    float3 c = u.accent.rgb;
    float3 other = c.gbr * .72 + float3(.09, .08, .23);
    float blend = .5 + .5*sin(phase + u.settings.w);
    int style = int(u.camera.z);
    if (style == 1) blend = floor(blend*4.)/4.;
    if (style == 2) other = float3(.43,.18,.6) + c*.15;
    if (style == 3) other = float3(.22,.9,1.);
    if (style == 4) other = c*.54 + .23;
    return mix(c,other,blend);
}

float2 spin(float2 p, float a) {
    return float2(p.x*cos(a)-p.y*sin(a),p.x*sin(a)+p.y*cos(a));
}

float3 spine(float a, float t) {
    float k = .4+.14*sin(t*.6);
    return float3((1.+k*cos(a*3.))*cos(a*2.),(1.+k*cos(a*3.))*sin(a*2.),k*sin(a*3.));
}

struct Surface { float4 position [[position]]; float3 world; float2 uv; float bin; };
vertex Surface organism(uint id [[vertex_id]], constant U& u [[buffer(0)]], constant float* spectrum [[buffer(2)]]) {
    uint cell = id/6;
    const uint2 offsets[6] = { {0,0},{1,0},{0,1},{1,0},{1,1},{0,1} };
    float2 uv = float2(uint2(cell%144,cell/144)+offsets[id%6])/float2(144.,56.);
    float a = uv.x*6.2831853, b = uv.y*6.2831853, t = u.time;
    float f = (1.-cos(a))*11.5;
    uint i = min(uint(f),22u);
    float bin = mix(spectrum[i],spectrum[i+1],fract(f))*u.settings.z;
    float3 p;
    if (u.settings.x == 7.) {
        // The equator blossoms in lobes, the poles stay watertight.
        float lat = b*.5, s = sin(lat);
        float petals = cos(7.*a + 2.*sin(lat*3.+t));
        float ripples = sin(13.*lat - 2.*t + petals*1.4);
        float radius = 1.03 + .09*u.bands.x + .12*u.camera.w
            + s*s*(petals*(.14+.12*u.bands.y) + ripples*.055 + bin*.23);
        p = radius*float3(cos(a)*s,cos(lat),sin(a)*s);
    } else {
        // A closed trefoil with a continuous moving cross section.
        float3 axis = normalize(spine(a+.002,t)-spine(a-.002,t));
        float3 side = normalize(cross(axis,float3(0.,0.,1.)));
        float twist = b + a*4. + t*.45;
        float radius = .136 + .043*u.camera.w + .09*bin + .022*cos(5.*twist);
        p = spine(a,t) + radius*(side*cos(b)+cross(axis,side)*sin(b));
    }
    p.xz = spin(p.xz,t*.23 + u.camera.x*1.6);
    p.yz = spin(p.yz,sin(t*.38)*.48 + .25 + u.camera.y*1.4);
    float z = 4.7-p.z;
    Surface o;
    o.position = float4(p.xy*2.42*min(1.,u.aspect)/float2(u.aspect,1.),z-.4,z);
    o.world = p; o.uv = uv; o.bin = bin;
    return o;
}

fragment float4 nacre(Surface v [[stage_in]], constant U& u [[buffer(0)]]) {
    float3 eye = normalize(float3(0.,0.,4.7)-v.world);
    float3 n = normalize(cross(dfdx(v.world),dfdy(v.world)));
    if (dot(n,eye)<0.) n = -n;
    float rim = pow(1.-saturate(dot(eye,n)),2.4);
    float3 light = normalize(float3(.6,.7,.5));
    float spec = pow(saturate(dot(reflect(-light,n),eye)),24.);
    float veins = sin(v.uv.y*125.6637 + sin(v.uv.x*37.699+u.time)*3. - u.time*2.);
    float3 film = pigment(u, n.y*3. + n.x + rim*4. + v.bin*2. + u.time*.4);
    float3 c = film*(.19 + .44*saturate(dot(n,light))+.17*v.bin);
    c += u.settings.y*(film*(rim*1.3+.31*pow(abs(veins),12.)*(.35+u.bands.z)) + spec*.8 + rim*.18);
    if (u.camera.z == 1.) c = floor(c*9.)/9.;
    return float4(c,1.);
}

vertex V landscape(uint id [[vertex_id]], constant U& u [[buffer(0)]], constant float* wave [[buffer(1)]]) {
    const uint n = 96;
    uint cell = id / 6; uint corner = id % 6;
    uint2 offsets[6] = { uint2(0,0), uint2(1,0), uint2(0,1), uint2(1,0), uint2(1,1), uint2(0,1) };
    uint2 grid = uint2(cell % n, cell / n) + offsets[corner];
    float x = (float(grid.x) / n - 0.5) * 16.;
    float z = float(grid.y) / n * 25.;
    float a = sin(x * 0.7 + z * 0.48 + u.time * 0.6);
    float b = cos(z * 0.8 - u.time * 0.4 + x * 0.31);
    float h = (a * b) * (0.4 + u.bands.x * 3.) + abs(wave[grid.x % 64]) * 3. * u.settings.z;
    float depth = 3. + z;
    V o; o.position = float4((x + u.camera.x * z * 0.18) / (depth * 0.55 * u.aspect), (h - 1.7) / (depth * 0.5) + 0.3 + u.camera.y * 0.08, z / 30., 1.);
    float edge = (grid.x % 4 == 0 || grid.y % 4 == 0) ? 1.0 : 0.22;
    float3 tint = pigment(u, z*.2+u.time*.18);
    o.color = mix(tint * 0.23, tint, clamp((h+1.)*0.4,0.,1.)) * edge * (1. - z/35.) * (.55+.45*u.settings.y+.18*u.camera.w);
    return o;
}
fragment float4 shade(V v [[stage_in]]) { return float4(v.color, 1.); }
vertex V city(uint id [[vertex_id]], constant U& u [[buffer(0)]], constant float* spectrum [[buffer(2)]]) {
    // 12 x 12 low-poly towers; each column follows a logarithmic frequency bin.
    uint cube = id / 36, vertexIndex = id % 36;
    const uint indices[36] = {0,2,1, 1,2,3, 4,5,6, 5,7,6, 0,1,4, 1,5,4, 2,6,3, 3,6,7, 0,4,2, 2,4,6, 1,3,5, 3,7,5};
    uint corner = indices[vertexIndex];
    uint x = cube % 12, z = cube / 12;
    uint bin = min(x * 2 + (z % 2), 23u);
    float level = clamp(spectrum[bin] * u.settings.z, 0., 2.);
    float h = 0.12 + level * 3.5;
    float3 pos = float3((float(x)-5.5)*1.1 + ((corner & 1u) != 0 ? 0.42 : -0.42),
                        -2.0 + ((corner & 2u) != 0 ? h : 0.),
                        (float(z)-5.5)*1.1 + ((corner & 4u) != 0 ? 0.42 : -0.42));
    float yaw = u.time * 0.12 + u.camera.x;
    float cs = cos(yaw), sn = sin(yaw);
    float2 rotated = float2(pos.x*cs - pos.z*sn, pos.x*sn + pos.z*cs);
    float depth = rotated.y + 17.;
    float y = pos.y + u.camera.y * rotated.y * 0.45;
    V o; o.position = float4(rotated.x*1.8 / u.aspect, (y+1.3-rotated.y*.38)*1.8, depth * 0.99 - 0.2, depth);
    float face = vertexIndex / 6 == 1 ? 1.0 : (vertexIndex / 6 == 0 ? 0.32 : 0.58);
    float phase = float(bin) / 24. * 5. + u.settings.w;
    o.color = pigment(u,phase) * (0.18 + level * 0.65) * face * (.55+.45*u.settings.y+.18*u.camera.w);
    return o;
}
vertex Screen screen(uint id [[vertex_id]]) {
    float2 points[3] = { float2(-1., -1.), float2(3., -1.), float2(-1., 3.) };
    Screen o; o.position = float4(points[id], .9999, 1.); o.uv = points[id]; return o;
}
float lineGlow(float distance, float width, float glow) {
    return (1. - smoothstep(width, width * 2., distance)) + glow * 0.12 * exp(-distance * 18.);
}


fragment float4 scenes(Screen in [[stage_in]], constant U& u [[buffer(0)]], constant float* wave [[buffer(1)]], constant float* spectrum [[buffer(2)]]) {
    float2 p = in.uv * float2(u.aspect, 1.);
    p += u.camera.xy * 0.12;
    if (u.camera.z == 1.) p = floor(p*100.)*.01;
    float r = length(p);
    float angle = atan2(p.y, p.x + 0.000001);
    float energy = clamp(u.energy * u.settings.z, 0., 1.);
    float bass = u.bands.x, mid = u.bands.y, treble = u.bands.z;
    float glow = u.settings.y;
    float3 color = float3(0.012, 0.014, 0.035) + u.accent.rgb * 0.025 * (1. - min(r, 1.));
    int mode = int(u.settings.x);
    if (mode == 7 || mode == 8) {
        float halo = exp(-3.*r*r);
        color += pigment(u,angle*2.+u.time*.28)*halo*(.41+u.camera.w*.27);
        for (int i=0; i<3; i++) {
            float2 q = spin(p,.045*u.time+float(i))*(16.+8.*float(i));
            q.y += u.time*(.19+.09*float(i));
            float k = fract(sin(dot(floor(q),float2(18.37,271.1)))*4185.);
            float star = smoothstep(.968,1.,k)*exp(-length(fract(q)-.5)*17.);
            color += star*(.4+treble)*(.35+u.accent.rgb);
        }
    } else if (mode == 9) {
        // Layered curtains of light. Warp the coordinate field between layers.
        float2 q = p;
        for (int i=0;i<6;i++) {
            float f = float(i);
            q += .115*sin(q.yx*2.5 + float2(.35,-.6)*u.time + f*.8);
            float y = .42*sin(q.x*2. + u.time*.37+f*.53) + .22*cos(q.x*3.4-u.time*.51);
            float d = abs(q.y-y + .2-u.camera.w*.14);
            float filament = .68 + .32*cos(q.x*45. + sin(12.*q.y + u.time + f)*2.);
            float plume = exp(-d*(5.+3.*mid))*filament;
            color += pigment(u,f*.75 + q.x + u.time*.32)*plume*(.13+.2*glow+.28*bass+.16*treble);
        }
    } else if (mode == 1) {
        // A shaded sphere with rotating latitude/longitude lines and audio-driven orbit rings.
        float radius = 0.39 + bass * 0.16;
        float d = r / radius;
        if (d < 1.) {
            float z = sqrt(max(0., 1. - d*d));
            float longitude = atan2(p.x / radius, z) + u.time * 0.32;
            float latitude = asin(clamp(p.y / radius, -1., 1.));
            float grid = max(pow(abs(sin(longitude * 8.)), 32.), pow(abs(sin(latitude * 10.)), 32.));
            color += pigment(u, u.settings.w + latitude * 4. + u.time * 0.3) * (0.12 + 0.35*z + grid * 0.75);
        }
        color += pigment(u, u.settings.w + angle + u.time * 0.3) * glow * 0.28 * exp(-abs(r-radius)*12.);
        for (int i = 0; i < 3; i++) {
            float2 q = float2(p.x, p.y * (1.8 + float(i)*0.45) + sin(p.x*3. + u.time + float(i))*0.06);
            float orbit = abs(length(q) - radius*(1.28 + float(i)*0.22));
            color += pigment(u, u.settings.w + float(i)*2. + u.time*0.4) * lineGlow(orbit, 0.0025, glow) * 0.5;
        }
    } else if (mode == 2) {
        // Polar tunnel: depth and color cycle independently of the audio clock.
        float depth = 1. / max(r, 0.08);
        float rings = abs(sin(depth * (2.3 + bass * 0.5) - u.time * 1.1 + energy*.6 + u.camera.w*.45));
        float spokes = abs(sin(angle * (8.) + depth * 0.65 + treble*.45 + u.time * 0.2));
        float grid = pow(rings, 32.) * 0.65 + pow(spokes, 32.) * 0.45;
        float fade = smoothstep(0.06, 0.24, r) * (1. - smoothstep(1.0, 1.8, r));
        color += pigment(u, u.settings.w + depth * 0.7 - u.time * 0.4) * (grid + glow * 0.14 * (rings + spokes)) * fade * (0.6 + energy);
    } else if (mode == 3) {
        // Wave samples bend multiple luminous ribbons; these are not frequency bands.
        float x = clamp((in.uv.x + 1.) * 0.5, 0., 0.999);
        uint index = min(uint(x * 64.), 63u);
        float sample = clamp(wave[index], -1., 1.) * u.settings.z;
        for (int i = 0; i < 7; i++) {
            float fi = float(i);
            float y = sin(p.x * (2.2 + fi * 0.25) + u.time * (0.55 + fi * 0.08) + fi) * (0.10 + energy * 0.25);
            y += sample * (0.18 + fi * 0.035) + (fi - 3.) * 0.11;
            float distance = abs(p.y - y);
            color += pigment(u, u.settings.w + fi * 0.9 + p.x * 1.5 + u.time * 0.25) * lineGlow(distance, 0.003, glow) * 0.42;
        }
    } else if (mode == 4) {
        // Faceted, recursive gateway with depth layers and drifting points.
        float a = angle + u.time * 0.18 + u.camera.x;
        for (int i = 0; i < 8; i++) {
            float layer = fract(float(i)/8. + u.time*0.08);
            float radius = 0.08 + layer*1.35;
            float facets = cos(floor((a + 3.14159) / 0.7854) * 0.7854 - a) * r;
            float d = abs(facets - radius * (1. + bass*0.12));
            float fade = (1. - layer) * smoothstep(0., 0.15, layer);
            color += pigment(u, u.settings.w + float(i)*0.8 + u.settings.w) * lineGlow(d, 0.003 + layer*0.003, glow) * fade * (0.4 + mid);
        }
        float2 cells = floor((p + u.time*float2(0.04, -0.025))*30.);
        float star = fract(sin(dot(cells, float2(127.1,311.7)))*43758.5453);
        float2 point = fract((p + u.time*float2(0.04, -0.025))*30.) - 0.5;
        color += pigment(u, u.settings.w + star*6. + u.settings.w) * (star > 0.97 ? 1. : 0.) * exp(-length(point)*18.) * (0.3 + treble*1.8);
    } else {
        // Circular oscilloscope and 24 spectral bars: independent FFT bins rise only when active.
        float polar = fract((angle + 3.14159) / 6.28318);
        uint wi = min(uint(polar*64.), 63u);
        uint bi = min(uint(polar*24.), 23u);
        float waveRadius = 0.36 + clamp(wave[wi], -1., 1.) * 0.22 * u.settings.z;
        color += pigment(u, u.settings.w + angle + u.settings.w) * lineGlow(abs(r-waveRadius), 0.004, glow);
        float bin = clamp(spectrum[bi] * u.settings.z, 0., 1.);
        float bar = smoothstep(0.14, 0.85, abs(sin(polar*24.*3.14159)));
        float lengthMask = smoothstep(0.31, 0.33, r) * (1. - smoothstep(0.34 + bin*0.55, 0.35 + bin*0.55, r));
        color += pigment(u, u.settings.w + float(bi)*0.25 + u.settings.w) * bar * lengthMask * (0.25 + bin);
    }
    return float4(min(color, float3(1.)), 1.);
}
