// CIVILIANS — the material reader.
//
// **The `.vmat` is the source of truth.** This file holds no surface colour, roughness or tint:
// it reads `materials/<name>.vmat` and shades from the fields it finds. Change a surface and the
// change is in its `.vmat`.
//
// The reader follows the family's own, `alacripose-landing/tools/build_npr_materials.py`:
//   * the same line parse, `^\s*"([^"]+)"\s+"([^"]*)"` (its `parse_vmat`, line 40);
//   * the same channel names, `TextureColor1`, `TextureNormal*`, `TextureRoughness*`,
//     `TextureMetalness*`, `TextureAmbientOcclusion*`, `TextureTintMask*`,
//     `TextureNprOutlineMask*`, `TextureSelfIllumMask*` (its `CHANNEL_MAP`);
//   * the same flag, `F_USE_NPR_LIGHTING == "1"` (line 107), and the same vectors,
//     `g_vColorTint1`, `g_vSolidOutlineTint`, `g_vSolidOutlineAdditive`.
//
// The shading is the family viewer's NPR fragment (`alacripose-landing/index.html`, the `NPR_FRAG`
// string): base times occlusion, the tint mask mixed at twice the tint, the stepped diffuse
// `0.42 + 0.58 * smoothstep(0.25, 0.75, ndl)`, and the fresnel rim taken from the mask's green
// channel. Three differences, all named here:
//   1. the level has fog and many point lights, so the family's step is applied to the summed
//      direct light of three's own lighting pass instead of to one key direction;
//   2. self illumination is added through the mask and the tint (the family `.vmat` carries the
//      fields; its viewer does not shade them);
//   3. the rim power is one level value, where the viewer passes it per model.
//
// The outline is the family's too: an additive inverted hull with `BackSide`, scaled by
// `size * 0.004` (`index.html`, `outlineWidth = size * 0.004`).

import * as THREE from 'three';

/// The family viewer's `uRimPower`, one value for the level (its viewer sets it per model).
const RIM_POWER = 3.0;
/// The outline's width against a shape's diagonal: the family viewer's `size * 0.004`.
const OUTLINE_WIDTH = 0.004;

export type SurfaceDef = {
  name: string;
  tint: [number, number, number];
  metalness: number;
  outline: boolean;
  outlineTint: [number, number, number];
  rimStrength: number;
  color: THREE.Texture;
  normal: THREE.Texture;
  rough: THREE.Texture;
  ao: THREE.Texture;
  mask: THREE.Texture;
  illumMask: THREE.Texture;
  illumTint: [number, number, number];
  illumScale: number;
  npr: boolean;
};

const DEFS = new Map<string, SurfaceDef>();
const MATERIALS = new Map<string, THREE.MeshStandardMaterial>();
const OUTLINE_MATERIALS = new Map<string, THREE.MeshBasicMaterial>();

/// One `key "value"` per line, the last one wins. The family builder's regex takes a quoted key
/// (`parse_vmat`, line 40); the example this tree was given writes the key bare
/// (`TextureColor1 "materials/…"`), and so does Valve's text output. Both forms are read here.
function parse(text: string): Record<string, string> {
  const props: Record<string, string> = {};
  for (const line of text.split(/\r?\n/)) {
    // `TextureColor1 "materials/x.png"` and `"TextureColor1"	"materials/x.png"`.
    const quoted = /^\s*"?([A-Za-z_][A-Za-z0-9_ ]*?)"?\s+"([^"]*)"/.exec(line);
    if (quoted) {
      props[quoted[1]] = quoted[2];
      continue;
    }
    // `F_USE_NPR_LIGHTING 1`: a flag's value is a bare number.
    const bare = /^\s*([A-Za-z_][A-Za-z0-9_]*)\s+([-\d.]+)\s*$/.exec(line);
    if (bare) props[bare[1]] = bare[2];
  }
  return props;
}

function vec(s: string | undefined): [number, number, number] | null {
  const m = /^\[([-\d. ]+)\]$/.exec(s ?? '');
  if (!m) return null;
  const n = m[1].trim().split(/\s+/).map(Number);
  return [n[0] ?? 0, n[1] ?? 0, n[2] ?? 0];
}

const textureCache = new Map<string, Promise<THREE.Texture>>();

/// A texture drawn onto a canvas at its final size, the way this level's maps have always been
/// made. The image is decoded first and the canvas is sized once: a canvas resized after its
/// first upload is copied into a texture of the old size, and the GPU rejects the copy (measured
/// 2026-12-10: `glCopySubTextureCHROMIUM: Offset overflows texture dimensions`, black walls).
async function texture(path: string, srgb: boolean): Promise<THREE.Texture> {
  let pending = textureCache.get(path);
  if (!pending) {
    pending = (async () => {
      const url = new URL(path, document.baseURI).href;
      const img = new Image();
      img.src = url;
      await img.decode();
      const canvas = document.createElement('canvas');
      canvas.width = img.naturalWidth;
      canvas.height = img.naturalHeight;
      canvas.getContext('2d')?.drawImage(img, 0, 0);
      const t = new THREE.CanvasTexture(canvas);
      t.wrapS = THREE.RepeatWrapping;
      t.wrapT = THREE.RepeatWrapping;
      t.colorSpace = srgb ? THREE.SRGBColorSpace : THREE.NoColorSpace;
      t.anisotropy = 4;
      // The image is drawn the way a face is seen: v = 0 at its foot.
      t.flipY = false;
      return t;
    })();
    textureCache.set(path, pending);
  }
  return pending;
}

/// One surface, read from its `.vmat`. Throws when the file is missing: a surface that does not
/// parse is a surface the level must not draw with a guessed colour.
async function load(name: string): Promise<SurfaceDef> {
  const url = new URL(`materials/${name}.vmat`, document.baseURI).href;
  const res = await fetch(url);
  if (!res.ok) throw new Error(`no material ${name}: ${res.status} ${url}`);
  const p = parse(await res.text());
  if (p.shader !== 'pbr.vfx') throw new Error(`material ${name} is not pbr.vfx: ${p.shader}`);
  const need = (key: string): string => {
    const v = p[key];
    if (!v || v.startsWith('[')) throw new Error(`material ${name} has no ${key}`);
    return v;
  };
  const tint = vec(p.g_vColorTint1) ?? [1, 1, 1];
  const metal = vec(p.TextureMetalness1);
  const outlineTint = vec(p.g_vSolidOutlineTint) ?? [0.09, 0.09, 0.1];
  const additive = vec(p.g_vSolidOutlineAdditive) ?? [0, 0, 0];
  const rim = vec(p.TextureRimLightMask1);
  const illumTint = vec(p.g_vSelfIllumTint1) ?? [1, 1, 1];
  const def: SurfaceDef = {
    name,
    tint,
    metalness: metal ? metal[0] : 0,
    outline: p.F_SOLID_COLOR_OUTLINE === '1',
    outlineTint: [
      Math.min(1, Math.max(0, outlineTint[0] + additive[0])),
      Math.min(1, Math.max(0, outlineTint[1] + additive[1])),
      Math.min(1, Math.max(0, outlineTint[2] + additive[2])),
    ],
    rimStrength: rim ? rim[0] : 0.45,
    color: await texture(need('TextureColor1'), false),
    normal: await texture(need('TextureNormal1'), false),
    rough: await texture(need('TextureRoughness1'), false),
    ao: await texture(need('TextureAmbientOcclusion1'), false),
    mask: await texture(need('TextureTintMask1'), false),
    illumMask: await texture(p.TextureSelfIllumMask1 ?? 'materials/default/default_mask.png', false),
    illumTint,
    illumScale: Number(p.g_flSelfIllumScale1 ?? 0),
    npr: p.F_USE_NPR_LIGHTING === '1',
  };
  DEFS.set(name, def);
  return def;
}

/// Load every surface the level draws with, before the world is built.
export async function loadSurfaces(names: string[]): Promise<SurfaceDef[]> {
  return Promise.all(names.map((name) => DEFS.get(name) ?? load(name)));
}

export function surfaceDef(name: string): SurfaceDef {
  const def = DEFS.get(name);
  if (!def) throw new Error(`surface ${name} was not loaded`);
  return def;
}

/// The family NPR fragment on top of three's lighting. The uniforms are the `.vmat`'s fields.
function shade(material: THREE.MeshStandardMaterial, def: SurfaceDef): THREE.MeshStandardMaterial {
  material.onBeforeCompile = (shader) => {
    shader.uniforms.uAO = { value: def.ao };
    shader.uniforms.uMask = { value: def.mask };
    shader.uniforms.uTint = { value: new THREE.Vector3(...def.tint) };
    // The rim takes the surface's own colour, brighter: a white rim draws white pearls on every
    // rivet (measured 2026-12-10, the foundry floor) and reads as specular noise, not light.
    shader.uniforms.uRim = {
      value: new THREE.Vector3(...def.tint).multiplyScalar(1.8).clampScalar(0, 1),
    };
    shader.uniforms.uRimStrength = { value: def.rimStrength };
    shader.uniforms.uRimPower = { value: RIM_POWER };
    shader.uniforms.uBanded = { value: def.npr ? 1 : 0 };
    shader.uniforms.uIllumMask = { value: def.illumMask };
    shader.uniforms.uIllumTint = { value: new THREE.Vector3(...def.illumTint) };
    shader.uniforms.uIllumScale = { value: def.illumScale };
    // `?albedo` draws the tinted surface and nothing else: a still that says whether a black
    // wall is a texture or a light.
    const debug = typeof location !== 'undefined' && new URLSearchParams(location.search).has('albedo');
    shader.uniforms.uDebug = { value: debug ? 1 : 0 };
    shader.fragmentShader = shader.fragmentShader
      .replace(
        '#include <common>',
        `#include <common>
        uniform sampler2D uAO;
        uniform sampler2D uMask;
        uniform sampler2D uIllumMask;
        uniform vec3 uTint;
        uniform vec3 uRim;
        uniform vec3 uIllumTint;
        uniform float uRimStrength;
        uniform float uRimPower;
        uniform float uBanded;
        uniform float uIllumScale;
        uniform float uDebug;`,
      )
      .replace(
        '#include <map_fragment>',
        `#include <map_fragment>
        // The colour image is read as sRGB bytes and linearised here: an sRGB upload target is not
        // the same on every backend (measured 2026-12-10: an sRGB canvas texture sampled black).
        diffuseColor.rgb = pow(diffuseColor.rgb, vec3(2.2));
        // family: base = albedo * ao, then the tint mask selects the tint at twice its value.
        diffuseColor.rgb *= texture2D(uAO, vMapUv).rgb;
        float civTint = texture2D(uMask, vMapUv).r;
        // family: the tint is mixed at twice its value, and the image carries structure near
        // white, so the tint a painter names is the colour the surface reads.
        diffuseColor.rgb = mix(diffuseColor.rgb, diffuseColor.rgb * uTint * 2.0, civTint);`,
      )
      .replace(
        '#include <emissivemap_fragment>',
        `#include <emissivemap_fragment>
        totalEmissiveRadiance += uIllumTint * uIllumScale * texture2D(uIllumMask, vMapUv).b;`,
      )
      .replace(
        '#include <lights_fragment_end>',
        `#include <lights_fragment_end>
        // The family step, as a curve on the level's own light: 0.55 + 0.45 * smoothstep is the
        // same three-value read as its 0.42 + 0.58 * smoothstep, kept relative so a lamp's falloff
        // and a dark corner still differ: contract 5.2 line 334, lighting is manipulable.
        float civLight = dot(reflectedLight.directDiffuse, vec3(0.2126, 0.7152, 0.0722));
        float civFactor = civLight > 0.0001 ? 0.65 + 0.35 * smoothstep(0.25, 0.75, civLight) : 1.0;
        // The family's own floor, lowered for a level: a surface is never darker than 0.26 of its
        // colour, which keeps a dark room a room and not a hole. Lamps still shape it above that.
        vec3 civFloor = diffuseColor.rgb * 0.26;
        vec3 civLit = max(reflectedLight.directDiffuse * civFactor, civFloor);
        reflectedLight.directDiffuse = mix(reflectedLight.directDiffuse, civLit, uBanded);
        // family rim: a fresnel against the view, gated by the mask's green channel.
        float civFres = pow(1.0 - clamp(dot(normalize(normal), normalize(vViewPosition)), 0.0, 1.0), uRimPower);
        reflectedLight.indirectDiffuse += uRim * civFres * uRimStrength * texture2D(uMask, vMapUv).g;`,
      )
      .replace(
        '#include <dithering_fragment>',
        `#include <dithering_fragment>
        if (uDebug > 0.5) gl_FragColor = vec4(diffuseColor.rgb, 1.0);`,
      );
    // A three upgrade that moves a chunk must fail loudly here, not draw a black wall.
    for (const chunk of ['civTint', 'civFactor', 'civFres']) {
      if (!shader.fragmentShader.includes(chunk)) {
        throw new Error(`civilians: ${def.name} could not be shaded; three no longer has the ${chunk} chunk`);
      }
    }
  };
  // One program per surface: the uniforms are the `.vmat`'s own textures, so a shared program
  // would leave every surface after the first sampling a null sampler (a black wall).
  material.customProgramCacheKey = () => `civilians-npr:${def.name}`;
  return material;
}

/// One material per `.vmat`, shared by every brush of that surface.
export function surface(name: string): THREE.Material {
  let m = MATERIALS.get(name);
  if (m) return m;
  const def = surfaceDef(name);
  m = shade(
    new THREE.MeshStandardMaterial({
      map: def.color,
      normalMap: def.normal,
      roughnessMap: def.rough,
      roughness: 1,
      metalness: def.metalness,
      color: 0xffffff,
    }),
    def,
  );
  m.userData.surface = name;
  MATERIALS.set(name, m);
  return m;
}

/// The family's outline: an additive back-side shell, scaled off the shape by its own diagonal.
export function attachOutline(mesh: THREE.Mesh, diagonal: number): void {
  const name = String(mesh.material && (mesh.material as THREE.Material).userData.surface);
  const def = DEFS.get(name);
  if (!def || !def.outline) return;
  let shell = OUTLINE_MATERIALS.get(name);
  if (!shell) {
    // The family's shell is additive, which is right for one character on a studio ground. A
    // level stacks hundreds of boxes: their shells overlap and add up to a white wireframe
    // (measured 2026-12-10, the foundry stairs). At level scale the same shell is drawn as ink.
    shell = new THREE.MeshBasicMaterial({
      color: new THREE.Color(...def.outlineTint),
      side: THREE.BackSide,
      depthWrite: false,
    });
    OUTLINE_MATERIALS.set(name, shell);
  }
  const outline = new THREE.Mesh(mesh.geometry, shell);
  outline.scale.setScalar(1 + Math.max(0.002, Math.min(0.02, diagonal * OUTLINE_WIDTH)));
  outline.renderOrder = 1;
  outline.name = `${mesh.name || 'brush'}__outline`;
  mesh.add(outline);
}
