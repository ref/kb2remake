#version 100
// Draws the whole ground: grass, sand, water, forests and mountains.
// Every value is computed from the map, so there are no repeating tiles.
precision highp float;

varying vec2 screen;
varying vec2 slice;       // y = 0 draws only the trees in front of a ground line,
                         // x is the fraction of a tile that line is moved by
uniform sampler2D Map;   // one texel per map tile: terrain class, object kind
uniform vec2 View;       // map position in the middle of the screen
uniform vec2 Center;     // middle of the screen
uniform vec2 Tile;       // tile size on the screen
uniform vec2 Grid;       // art pixels per tile
uniform float Time;
uniform float Pines;     // share of conifers
uniform float Pictured;  // 1 when mountains come from the picture
uniform float Biome;     // island: meadows, swamp, taiga, highlands, desert
uniform vec3 GrassDark;  // three tones of grass on this island
uniform vec3 GrassMid;
uniform vec3 GrassLight;
uniform vec3 GrassOdd;   // patches of another plant: dry grass, moss, sedge
uniform vec3 Soil;
uniform float Bare;      // where bare soil begins: less means more of it
uniform float Crisp;      // 1 for the grainy look with few tones
uniform sampler2D Rocks; // 4x4 mountain tiles joined into whole shapes

const float SIZE = 66.0;

float hash(vec2 p) {
    vec3 q = fract(vec3(p.xyx) * 0.1031);
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}
float noise(vec2 p) {
    vec2 i = floor(p), f = fract(p);
    f = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash(i), hash(i + vec2(1, 0)), f.x),
               mix(hash(i + vec2(0, 1)), hash(i + vec2(1, 1)), f.x), f.y);
}
float fbm(vec2 p) {
    return noise(p) * 0.55 + noise(p * 2.1 + 7.0) * 0.3 + noise(p * 4.3 + 19.0) * 0.15;
}
vec2 cell(vec2 p) {
    vec2 at = clamp(floor(p + 0.5), 0.0, SIZE - 1.0);
    return floor(texture2D(Map, (at + 0.5) / SIZE).rg * 255.0 / 40.0 + 0.5);
}
float is(float a, float b) { return 1.0 - step(0.5, abs(a - b)); }

// Coverage of sand, water, forest and mountain around a point.
vec4 cover(vec2 p) {
    vec2 i = floor(p), f = smoothstep(0.12, 0.88, fract(p));
    vec4 sum = vec4(0.0);
    for (int y = 0; y < 2; y++)
        for (int x = 0; x < 2; x++) {
            vec2 o = vec2(float(x), float(y));
            float c = cell(i + o).x;
            vec2 w = mix(1.0 - f, f, o);
            sum += vec4(is(c, 1.0), is(c, 2.0), is(c, 3.0), is(c, 4.0)) * w.x * w.y;
        }
    return sum;
}
// Ordered dithering between tones, in the manner of old pixel art.
float bayer(vec2 px) {
    vec2 a = mod(px, 2.0), b = mod(floor(px / 2.0), 2.0);
    float lo = mod(2.0 * a.x + 3.0 * a.y, 4.0), hi = mod(2.0 * b.x + 3.0 * b.y, 4.0);
    return (lo * 4.0 + hi + 0.5) / 16.0;
}

// Flat stone slabs: a random tone and the distance to the slab border.
vec3 slabs(vec2 p) {
    vec2 i = floor(p), f = fract(p);
    float one = 9.0, two = 9.0;
    vec2 pick = i;
    for (int y = -1; y < 2; y++)
        for (int x = -1; x < 2; x++) {
            vec2 o = vec2(float(x), float(y));
            vec2 d = o + vec2(hash(i + o + 3.0), hash(i + o + 71.0)) - f;
            float far = abs(d.x) * 0.8 + abs(d.y);
            if (far < one) { two = one; one = far; pick = i + o; }
            else two = min(two, far);
        }
    return vec3(hash(pick + 13.0), two - one, one);
}

// Fine grain made of small clumps and single pixels, about -0.5 to 0.5.
float grain(vec2 px, vec2 stretch) {
    return noise(px * stretch) * 0.62 + hash(px) * 0.38 - 0.5;
}

vec3 grass(vec2 p, vec2 px, float dither) {
    // Meadows of different tones with crisp, uneven borders.
    float edge = (noise(p * 9.0 + 21.0) - 0.5) * 0.10 + (noise(p * 21.0) - 0.5) * 0.07;
    float v = noise(p * 0.5) * 0.6 + noise(p * 1.5 + 7.0) * 0.4 + edge;
    vec3 c = GrassMid;
    if (v < 0.40) c = mix(GrassMid, GrassDark, 0.5);
    if (v < 0.29) c = GrassDark;
    if (v > 0.60) c = mix(GrassMid, GrassLight, 0.5);
    if (v > 0.71) c = GrassLight;
    if (Crisp > 0.5) {
        // The same meadows out of whole tones: the grain moves each pixel one
        // tone up or down, and the place decides how often.
        float t = 1.95 + (v - 0.5) * 3.2 + grain(px, vec2(0.62, 0.36)) * 2.1;
        c = t < 0.55 ? GrassDark * 0.74 : t < 1.45 ? GrassDark : t < 2.55 ? GrassMid
            : t < 3.35 ? GrassLight : GrassLight * 1.16;
    }
    float odd = noise(p * 0.55 + 90.0) * 0.75 + noise(p * 2.2 + 33.0) * 0.25 - edge;
    if (Crisp > 0.5) {
        // Another plant shows as separate tufts, denser in the middle.
        if (odd + grain(px + 40.0, vec2(0.55, 0.36)) * 0.34 > 0.72)
            c = grain(px, vec2(0.62, 0.36)) < -0.10 ? mix(GrassMid, GrassOdd, 0.5) : GrassOdd;
    } else {
        if (odd > 0.62) c = mix(c, GrassOdd, 0.35);
        if (odd > 0.70) c = mix(c, GrassOdd, 0.45);
    }

    // Bare soil; grass grows over its edge.
    float bare = noise(p * 0.8 + 130.0) * 0.70 + noise(p * 2.4 + 61.0) * 0.30 + edge * 1.1 - Bare;
    if (bare > 0.0) {
        vec3 soil = Soil * 0.87;
        if (bare > 0.045) soil = Soil;
        if (bare < 0.013) soil = mix(Soil, GrassDark, 0.5) * 0.72;
        float h = hash(floor(px / vec2(3.0, 2.0)) + 77.0);
        if (Biome == 1.0 && bare > 0.060) {
            // Murky puddles with a pale rim and slow glints.
            soil = bare < 0.068 ? Soil * 1.35 : vec3(0.165, 0.275, 0.270);
            if (bare > 0.110) soil = vec3(0.130, 0.220, 0.235);
            vec2 q = floor(px / vec2(9.0, 5.0));
            float g = fract(Time * 0.13 + hash(q) * 5.0);
            if (bare > 0.075 && hash(q + 4.0) > 0.70 && g < 0.45 && mod(px.y, 5.0) == 2.0 && mod(px.x, 9.0) < 5.0)
                soil = vec3(0.360, 0.500, 0.450);
        } else if (Biome == 2.0) {
            // Fallen needles.
            float n = hash(floor(px / vec2(4.0, 1.0)) + 31.0);
            if (n > 0.88) soil = vec3(0.560, 0.335, 0.170);
            else if (n < 0.12) soil *= 0.72;
        } else if (Biome == 3.0) {
            // Scree: loose stones, light above and dark in the gaps.
            vec2 q = p * vec2(9.0, 11.0) + (noise(p * 5.0) - 0.5) * 1.5;
            vec3 stone = slabs(q), below = slabs(q + vec2(0.0, 0.20));
            soil *= 0.80 + 0.42 * stone.x;
            if (stone.y < 0.13) soil *= 0.62;
            else if (below.y > stone.y + 0.12) soil *= 1.12;
        } else if (Biome == 4.0) {
            // Sun-dried clay with cracks.
            vec3 plate = slabs(p * 6.0);
            soil *= 0.95 + 0.12 * plate.x;
            if (plate.y < 0.07) soil *= 0.74;
        } else if (h > 0.975) soil = Soil * 1.30;
        else if (h < 0.030) soil = Soil * 0.70;
        c = soil;
        if (bare > 0.045) return c;
    }
    // Meadows in bloom: a carpet of tiny flowers.
    if (Biome == 0.0) {
        vec2 q = floor(px / vec2(5.0, 4.0));
        vec2 at = mod(px, vec2(5.0, 4.0)) - floor(vec2(1.0 + 3.0 * hash(q + 2.0), 1.0 + 2.0 * hash(q + 6.0)));
        float field = noise(p * 0.7 + 200.0) * 0.8 + noise(p * 3.0 + 55.0) * 0.2;
        if (at == vec2(0.0) && hash(q + 91.0) < (field - 0.56) * 1.6) {
            float kind = noise(p * 0.35 + 300.0);
            return kind < 0.42 ? vec3(0.700, 0.640, 0.960) : kind < 0.58 ? vec3(0.980, 0.960, 0.880) : vec3(0.990, 0.850, 0.320);
        }
    }

    // Blades of grass: short strokes, thicker in some places than in others.
    vec2 box = vec2(6.0, 7.0);
    vec2 id = floor(px / box);
    float shift = floor(hash(vec2(id.x, 5.0)) * 7.0);
    id.y = floor((px.y + shift) / box.y);
    vec2 d = vec2(mod(px.x, box.x), mod(px.y + shift, box.y));
    d -= floor(vec2(1.0 + 4.0 * hash(id), 3.0 + 3.0 * hash(id + 17.0)));
    float h = hash(id + 3.0), thick = noise(p * 1.4 + 40.0);
    vec3 dark = c * vec3(0.76, 0.80, 0.84), light = c * vec3(1.24, 1.16, 1.10);
    if (h < thick * 0.75) {
        if (d.x == 0.0 && d.y <= 0.0 && d.y > -3.0) c = d.y == -2.0 ? light : dark;
        if (d.x == 1.0 && d.y <= -1.0 && d.y > -3.0 && hash(id + 8.0) > 0.4) c = dark;
        if (d.x == -1.0 && d.y == -1.0) c = light;
    } else if (h > 0.985 && d == vec2(0.0)) c = vec3(0.96, 0.92, 0.72);
    return c;
}

// The picture of a mountain tile: `place` is its column and row there.
vec4 rockAt(vec2 local, vec2 place) {
    return texture2D(Rocks, (place * Grid + local + 0.5) / (Grid * 4.0));
}
vec2 placeOf(vec2 id) {
    float n = floor(texture2D(Map, (clamp(id, 0.0, SIZE - 1.0) + 0.5) / SIZE).b * 255.0 / 16.0 + 0.5);
    return vec2(mod(n, 4.0), floor(n / 4.0));
}
bool rocky(vec2 id) { return cell(id).x == 4.0; }
// A jagged line across the border between two tiles, in art pixels.
float ragged(float along, float seed) {
    return Grid.y * (0.04 + 0.13 * noise(vec2(along * 0.11, seed)) + 0.07 * noise(vec2(along * 0.4, seed + 9.0)));
}
// The mountain picture at a pixel of the map; transparent outside mountains.
vec4 massif(vec2 px, float dither) {
    vec2 id = floor(px / Grid), local = px - id * Grid;
    vec4 c = vec4(0.0);
    if (rocky(id)) {
        vec2 place = placeOf(id), like = place;
        // The picture of a neighbour goes on over the border a little, so
        // unlike tiles do not meet in a straight line.
        bool above = rocky(id - vec2(0, 1)), left = rocky(id - vec2(1, 0));
        if (above && local.y < ragged(px.x, id.y)) like.x = placeOf(id - vec2(0, 1)).x;
        else if (left && local.x < ragged(px.y, id.x + 40.0)) like.y = placeOf(id - vec2(1, 0)).y;
        c = rockAt(local, place);
        vec4 other = rockAt(local, like);
        if (c.a > 0.5 && other.a > 0.5) c = other;
        // Broad light and dark areas, so equal tiles look different.
        vec2 p = px / Grid;
        float v = noise(p * 1.3 + 15.0) * 0.6 + noise(p * 3.7 + 70.0) * 0.4 + (dither - 0.5) * 0.06;
        c.rgb *= v < 0.38 ? 0.80 : v < 0.48 ? 0.90 : v > 0.64 ? 1.12 : 1.0;
    }
    return c;
}
// Summits stand on the tiles inside a massif, two on each. They are the lone
// mountain of the picture, sunk into the rock to different depths.
vec4 summits(vec2 px, vec4 c) {
    vec2 id = floor(px / Grid);
    for (int y = -1; y < 2; y++)
        for (int x = -1; x < 2; x++) {
            vec2 at = id + vec2(float(x), float(y));
            if (!rocky(at) || !rocky(at - vec2(1, 0)) || !rocky(at + vec2(1, 0))
                || !rocky(at - vec2(0, 1)) || !rocky(at + vec2(0, 1))) continue;
            for (int n = 0; n < 2; n++) {
                float s = float(n);
                vec2 move = floor(vec2((s - 0.5) * 0.52 * (hash(at + 9.0) > 0.5 ? 1.0 : -1.0)
                                           + (hash(at + 5.0 + s) - 0.5) * 0.20,
                                       (s - 0.7) * 0.34 + (hash(at + 6.0 + s) - 0.5) * 0.14) * Grid);
                float sunk = floor((0.10 + hash(at + 27.0 + s) * 0.34) * Grid.y);
                vec2 q = px - at * Grid - move;
                float foot = Grid.y * 0.86 + (noise(vec2(px.x * 0.25, at.y + s)) - 0.5) * Grid.y * 0.14;
                if (q.x < 0.0 || q.x >= Grid.x || q.y > foot || q.y < sunk) continue;
                vec4 top = rockAt(vec2(q.x, q.y - sunk), vec2(0.0));
                vec2 back = q - vec2(5.0, sunk + 1.0);
                if (top.a > 0.5) c = vec4(top.rgb * (q.y > foot - 2.0 ? 0.62 : 0.94), 1.0);
                else if (c.a > 0.5 && back.x >= 0.0 && back.y >= 0.0 && rockAt(back, vec2(0.0)).a > 0.5)
                    c.rgb *= 0.66;
            }
        }
    return c;
}

vec3 sand(vec2 p, float dither) {
    float v = fbm(p * 1.7 + 11.0) + (dither - 0.5) * 0.08;
    if (Crisp > 0.5) v += grain(floor((p + 0.5) * Grid), vec2(0.45, 0.80)) * 0.52;
    vec3 c = vec3(0.835, 0.675, 0.350);
    if (v > 0.42) c = vec3(0.900, 0.755, 0.430);
    if (v > 0.62) c = vec3(0.950, 0.830, 0.525);
    float wave = sin((p.y * 7.0 + noise(p * 2.3) * 5.0 + p.x * 1.2) * 3.0);
    if (wave > 0.93 && noise(p * 3.0 + 5.0) > 0.45) c *= 0.90;
    return c;
}

vec3 water(vec2 p, float depth, float dither) {
    float swell = noise(p * 1.6 + vec2(Time * 0.10, Time * 0.06));
    float v = depth + (swell - 0.5) * 0.30 + (dither - 0.5) * 0.08;
    vec3 c = vec3(0.420, 0.660, 0.925);
    if (v > 0.66) c = vec3(0.305, 0.505, 0.890);
    if (v > 0.84) c = vec3(0.250, 0.405, 0.815);
    if (v > 1.02) c = vec3(0.215, 0.345, 0.740);
    // Short glints that appear and fade.
    vec2 q = p * vec2(3.7, 6.0);
    q.x += hash(vec2(floor(q.y), 3.0)) * 9.0;
    vec2 id = floor(q), f = fract(q);
    float phase = fract(Time * 0.22 + hash(id) * 7.0);
    float len = (0.10 + 0.22 * hash(id + 4.0)) * sin(phase * 3.1416);
    if (hash(id + 21.0) > 0.70 && abs(f.x - 0.5) < len && abs(f.y - 0.2 - 0.6 * hash(id + 6.0)) < 0.045)
        c = mix(c, vec3(0.80, 0.93, 1.0), 0.55);
    // Foam rolls towards the shore.
    float edge = depth + (noise(p * 7.0 + Time * 0.35) - 0.5) * 0.03;
    float roll = 0.555 + 0.025 * sin(Time * 1.1 + noise(p * 1.5) * 9.0);
    if (edge < 0.525 || abs(edge - roll) < 0.010) c = vec3(0.88, 0.96, 1.0);
    return c;
}

vec3 rock(float tone) {
    vec3 c = vec3(0.185, 0.105, 0.085);
    if (tone > 0.16) c = vec3(0.300, 0.170, 0.110);
    if (tone > 0.32) c = vec3(0.430, 0.250, 0.140);
    if (tone > 0.48) c = vec3(0.565, 0.340, 0.180);
    if (tone > 0.64) c = vec3(0.700, 0.460, 0.260);
    if (tone > 0.80) c = vec3(0.835, 0.620, 0.400);
    return c;
}
// A lone mountain is a two-sided pyramid. Returns its tone, or -1 outside.
float pyramid(vec2 d, vec2 seed, float dither) {
    float up = (0.34 - d.y) / 0.80;
    if (up > 1.0) return -1.0;
    float rough = (noise(d * 13.0 + seed) - 0.5) * 0.05;
    float down = 1.0 - up;
    float edge = 0.02 + rough * 2.0 * down + 0.05 * sin(down * 7.0) * down;
    float left = -0.42 * down + rough, right = 0.42 * down + rough;
    if (d.x < left || d.x > right) return -1.0;
    bool lit = d.x < edge;
    // The base bends down towards the front edge.
    float ray = lit ? (d.x - left) / max(edge - left, 0.001) : (right - d.x) / max(right - edge, 0.001);
    if (up < 0.10 * (1.0 - ray) - 0.06 + rough) return -1.0;
    float tone = lit ? 0.70 : 0.30;
    float vein = noise(vec2(ray * 5.0, down * 7.0 - ray * 3.0) + seed);
    tone += (floor(vein * 4.0) / 3.0 - 0.5) * 0.28;
    if (abs(vein - 0.5) < 0.025) tone -= 0.25;
    if (abs(d.x - edge) < 0.010) tone = lit ? 0.95 : 0.05;
    if (min(d.x - left, right - d.x) < 0.014) tone = 0.0;
    return max(tone + (dither - 0.5) * 0.10, 0.0);
}

// Everything but the forest.
void ground(vec2 p, vec2 px, float dither, inout vec3 c, inout float shade) {
    vec2 warp = vec2(fbm(p * 2.6), fbm(p * 2.6 + 50.0)) - 0.5;
    vec4 k = cover(p + warp * 0.42);

    c = grass(p, px, dither);
    if (k.x > 0.5) c = sand(p, dither);
    else if (k.x > 0.465) c = vec3(0.60, 0.62, 0.28);
    if (k.y > 0.5) c = water(p, k.y, dither);
    else if (k.y > 0.435) c = k.y > 0.475 ? vec3(0.66, 0.55, 0.33) : vec3(0.86, 0.76, 0.48);
    if (k.z > 0.42 && k.y < 0.5) c = mix(c, GrassDark * 0.68, 0.65);

    // Object shadows.
    vec2 near = floor(p + 0.5), d = p - near;
    float kind = cell(p).y;
    if (kind == 1.0 && length((d - vec2(0.05, 0.40)) / vec2(0.44, 0.09)) < 1.0) shade = 0.66;

    // Mountains, as in the original: a jagged brown massif. Every tile is a
    // peak with ridges running out like the points of a star, and dark cracks
    // between them. Neighbouring peaks grow into each other.
    vec2 home = floor(p + 0.5);
    if (Pictured > 0.5) {
        vec4 stone = summits(px, massif(px, dither));
        if (stone.a > 0.5) { c = stone.rgb; shade = 1.0; }
        else {
            // The shadow at the foot; it is short towards the lower right.
            vec2 cast1 = floor(Grid * vec2(0.055, 0.060)), cast2 = floor(Grid * vec2(0.028, 0.030));
            if (massif(px - cast1, dither).a > 0.5 || massif(px - cast2, dither).a > 0.5) shade = 0.60;
        }
    }
    float high = -9.0, tone = 0.0, gloom = -9.0;
    for (int y = -1; y < 2; y++)
        for (int x = -1; x < 2; x++) {
            vec2 id = home + vec2(float(x), float(y));
            if (Pictured > 0.5 || cell(id).x != 4.0) continue;
            bool west = cell(id - vec2(1, 0)).x == 4.0, east = cell(id + vec2(1, 0)).x == 4.0;
            bool north = cell(id - vec2(0, 1)).x == 4.0, south = cell(id + vec2(0, 1)).x == 4.0;
            vec2 d = p - id;
            if (!(west || east || north || south)) {
                float t = pyramid(d, id * 3.7, dither);
                if (t >= 0.0) { high = 9.0; tone = t; }
                if (pyramid(d + vec2(0.07, -0.05), id * 3.7, 0.5) >= 0.0) gloom = 1.0;
                continue;
            }
            vec2 peak = vec2(hash(id + 31.0) - 0.5, hash(id + 37.0) - 0.5) * 0.26 - vec2(0.0, 0.20);
            vec2 q = d - peak;
            float count = 10.0 + floor(hash(id + 41.0) * 4.0);
            float bend = (noise(p * 5.0 + 60.0) - 0.5) * 1.7 + (noise(p * 14.0) - 0.5) * 0.35;
            float turn = atan(q.y, q.x) / 6.2832 * count + hash(id + 43.0);
            float arm = mod(floor(turn + bend * 0.5 + 0.5), count);
            float s = fract(turn + bend * 0.5 + 0.5) - 0.5;
            // The outline: close to the tile border, open towards neighbours.
            vec2 w = q / max(length(q), 0.001);
            w = sign(w) * pow(abs(w), vec2(1.5));
            vec2 room = vec2(w.x < 0.0 ? (west ? 1.05 : 0.47) + peak.x : (east ? 1.05 : 0.47) - peak.x,
                             w.y < 0.0 ? (north ? 1.05 : 0.50) + peak.y : (south ? 1.05 : 0.47) - peak.y);
            float reach = 1.0 / max(length(w / room), 0.001);
            float tip = 0.84 + 0.22 * hash(vec2(arm, 3.0) + id);
            float size = reach * (tip + 0.10 - 0.52 * abs(s));
            float h = 1.0 - length(q) / size;
            gloom = max(gloom, 1.0 - length(q + vec2(0.07, -0.05)) / size);
            if (h < high) continue;
            float close = h - high;
            high = h;
            // Each ridge has a lit and a dark side; the light comes from the
            // upper left.
            float mid = (arm - hash(id + 43.0)) / count * 6.2832;
            float face = mid + (s < 0.0 ? -1.15 : 1.15);
            tone = 0.46 + (0.20 - 0.16 * h) * dot(vec2(cos(face), sin(face)), vec2(-0.64, -0.77));
            tone -= 0.27 * dot(w, vec2(0.64, 0.50));
            // Slopes are broken into flat slabs of stone.
            vec2 slab = p * vec2(7.0, 6.0) + vec2(q.y, -q.x) * 3.0;
            vec3 chip = slabs(slab);
            tone += (chip.x - 0.5) * 0.34;
            if (chip.y < 0.07) tone -= 0.16;
            tone += 0.16 * h;
            // Only some of the valleys are deep cracks, and they fade out
            // before they meet at the top.
            float crack = abs(abs(s) - 0.5) * length(q);
            float deep = hash(vec2(floor(turn + bend * 0.5), 5.0) + id);
            if (deep > 0.62 && h < 0.72 && crack < 0.016) tone = 0.02;
            else if (crack < 0.035 && h < 0.60) tone -= 0.08;
            if (close < 0.05) tone -= 0.22;
        }
    if (high > 0.0) {
        if (high < 9.0) {
            tone += (noise(p * 30.0) - 0.5) * 0.16 + (dither - 0.5) * 0.10;
            if (high < 0.035) tone = 0.0;
        }
        c = rock(tone);
        // Grey stone shows through here and there, as in the old picture.
        if (noise(p * 9.0 + 80.0) > 0.70 && tone > 0.2) c = mix(c, vec3(dot(c, vec3(0.4, 0.4, 0.3))), 0.65);
        shade = 1.0;
    } else if (gloom > 0.0) shade = 0.60;
}

void main() {
    vec2 raw = View + (screen - Center) / Tile;
    vec2 px = floor((raw + 0.5) * Grid);
    vec2 p = (px + 0.5) / Grid - 0.5;
    float dither = bayer(px);

    // Trees nearer to the viewer are drawn once more over objects and the hero.
    bool ahead = slice.y < 0.5;
    float line = floor(p.y + 0.5 - slice.x) + 0.5 + slice.x;
    vec3 c = vec3(0.0);
    float shade = 1.0;
    if (!ahead) ground(p, px, dither, c, shade);

    // Forest, as in the original: one thick canopy with a row of trunks along
    // its lower edge. The tree standing lowest hides the others.
    float front = -1.0;
    const vec2 TREES = vec2(4.0, 5.0);
    vec2 base = floor(p * TREES);
    for (int y = -1; y < 4; y++)
        for (int x = -1; x < 2; x++) {
            vec2 id = base + vec2(float(x), float(y));
            vec2 foot = (id + 0.5 + (vec2(hash(id), hash(id + 5.0)) - 0.5) * vec2(0.45, 0.35)) / TREES;
            // No trees right at the upper border: crowns rise above their feet
            // and would cover too much of the tile behind.
            if (cell(foot).x != 3.0 || cell(foot - vec2(0.0, 0.2)).x != 3.0) continue;
            float size = 0.92 + 0.25 * hash(id + 8.0);
            vec2 e = (p - foot) / size;
            if (front < 0.0 && length((e - vec2(0.05, 0.0)) / vec2(0.21, 0.075)) < 1.0) shade = 0.60;
            if (foot.y < front) continue;
            float lit = -1.0;
            float leaf = noise(p * 0.405 * Grid.x) - 0.5;
            if (hash(id + 2.0) < Pines) {
                float t = (e.y + 0.52) / 0.46;
                float tier = 0.55 + 0.45 * fract(t * 3.0);
                if (t > 0.0 && t < 1.0 && abs(e.x) < 0.18 * t * tier + 0.012)
                    lit = 0.42 - e.x * 2.6 - 0.25 * (1.0 - fract(t * 3.0)) + leaf * 0.5;
            } else {
                // A crown of leaf clumps, each with its own light side.
                vec2 b = (e - vec2(0.0, -0.27)) / vec2(0.185, 0.165);
                float r = length(b) + leaf * 0.20 + (noise(p * 13.0) - 0.5) * 0.25;
                vec2 clump = fract(p * 11.0 + hash(id) * 3.0) - 0.5;
                if (r < 1.0) lit = 0.44 - dot(b, vec2(0.24, 0.36)) - dot(clump, vec2(0.18, 0.30)) + leaf * 0.65;
                if (r >= 0.91 && r < 1.0) lit = min(lit, 0.12);
            }
            if (lit > -1.0) {
                lit += (dither - 0.5) * 0.10;
                c = vec3(0.060, 0.195, 0.120);
                if (lit > 0.15) c = vec3(0.095, 0.315, 0.150);
                if (lit > 0.38) c = vec3(0.150, 0.430, 0.175);
                if (lit > 0.62) c = vec3(0.250, 0.550, 0.210);
                if (lit > 0.84) c = vec3(0.420, 0.680, 0.280);
                // A few autumn leaves.
                if (hash(id + 12.0) > 0.86 && leaf > 0.33) c = vec3(0.72, 0.40, 0.16);
                shade = 1.0;
                front = foot.y;
            } else if (abs(e.x) < 0.050 && e.y > -0.18 && e.y < 0.012 - abs(e.x) * 0.3) {
                float bark = e.x + (noise(p * vec2(40.0, 9.0)) - 0.5) * 0.03;
                c = bark < -0.012 ? vec3(0.640, 0.400, 0.210) : bark < 0.018 ? vec3(0.450, 0.265, 0.140)
                                                              : vec3(0.290, 0.165, 0.105);
                if (abs(e.x) > 0.038) c = vec3(0.130, 0.080, 0.070);
                if (e.y < -0.10) c *= 0.62;
                shade = 1.0;
                front = foot.y;
            }
        }

    if (ahead && front < line) discard;

    // Cloud shadows drift over everything.
    float cloud = fbm(p * 0.20 + vec2(Time * 0.022, Time * 0.010));
    cloud += (dither - 0.5) * 0.02;
    if (cloud > 0.57) shade *= 0.90;
    if (cloud > 0.60) shade *= 0.90;
    c = mix(c * vec3(0.55, 0.62, 0.85), c, clamp((shade - 0.4) / 0.6, 0.0, 1.0));
    gl_FragColor = vec4(c, 1.0);
}
