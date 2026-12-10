# The family's pbr.vfx material code: what exists, quoted

Searched 2026-12-10 for code that reads `.vmat` data, reads `pbr.vfx` settings, or shades a surface
from material data.

## What exists

### 1. `F:/Documents/alacripose-landing/tools/build_npr_materials.py` — the family material reader

Lines 1-13, the docstring, which is the channel map:

```
Reads decompiled .vmat files under assets/previews/<mod>/ (VRF text output) and the
extracted texture PNGs, mapping Valve texture slots to viewer channels:
  TextureColor                -> albedo
  TextureNormalRoughness      -> normalRoughness
  TextureAmbientOcclusion     -> ambientOcclusion
  TextureTintMaskRimLightMask -> tintMaskRimLightMask (r=tint, g/b=rim)
  TextureTintMask             -> tintMask
  TextureNprOutlineMask       -> nprOutlineMask
  TextureNprTransmissiveColor -> nprTransmissiveColor
Also captures g_vColorTint / outline tint vectors and F_USE_NPR_LIGHTING.
```

Lines 40-47, the parse. It is a line scan, not a VKV parser:

```python
def parse_vmat(path):
    props = {}
    with open(path, encoding="utf-8", errors="replace") as f:
        for line in f:
            m = re.match(r'\s*"([^"]+)"\s+"([^"]*)"', line)
            if m:
                props[m.group(1)] = m.group(2)
    return props
```

Lines 50-52, the vector form:

```python
def vec4(s):
    m = VEC_RE.match(s or "")
    return [round(float(x), 4) for x in m.group(1).split()] if m else None
```

Lines 105-118, the flags and the parameters it copies into the manifest:

```python
        entry = {
            "name": os.path.basename(vmat_path).replace(".vmat", ""),
            "shader": props.get("shader", ""),
            "nprLighting": props.get("F_USE_NPR_LIGHTING") == "1",
            "channels": {},
            "params": {},
        }
        for slot, channel in CHANNEL_MAP.items():
            tex = props.get(slot, "")
            if tex and not tex.startswith("["):
                url = png_url(tex)
                if url:
                    entry["channels"][channel] = url
        for key in ("g_vColorTint1", "g_vHighlightTint1", "g_vSolidOutlineTint",
                    "g_vSolidOutlineAdditive", "g_flHighlightCoverage1",
                    "g_flHighlightHardness1", "g_flHighlightTintBrightness1"):
            if key in props:
                v = vec4(props[key])
                entry["params"][key] = v if v is not None else props[key]
```

**What it reads, and what it ignores.** It reads the shader name, `F_USE_NPR_LIGHTING`, eight texture
slots, `g_vColorTint1`, `g_vHighlightTint1`, `g_vSolidOutlineTint`, `g_vSolidOutlineAdditive`, and
three `g_flHighlight*` values. It does **not** read `TextureMetalness`, `TextureRoughness` or any
`g_flSelfIllum*` value into the viewer: they are mapped in `CHANNEL_MAP` but no shader uses them.
It does not read `F_SOLID_COLOR_OUTLINE`, `F_SELF_ILLUM` or `F_DETAIL`. A missing texture is dropped
silently (`if url:`) — our test is stricter on purpose.

### 2. `F:/Documents/alacripose-landing/index.html` — the family renderer

Lines 1000-1005, what it claims to do:

```
/* ── NPR Source 2 viewer ─────────────────────────────────────────
   Loads the GLB converted from the mod's VPK and rebuilds Deadlock's
   pbr.vfx NPR channels on top of it: per-pixel tint masks, rim light,
   inverted-hull solid outline, and AO. Channel URLs + tint vectors come
   from tools/model_preview_manifest.json (nprMaterials). */
```

Lines 1046-1064, `NPR_FRAG`, the shading itself:

```glsl
    vec4 albedo = texture2D(uAlbedo, vNprUv);
    vec3 ao = uHasAO > 0.5 ? texture2D(uAO, vNprUv).rgb : vec3(1.0);
    vec3 base = albedo.rgb * ao;

    // Deadlock tint mask: per-pixel tint select. r channel picks tint vs albedo.
    if (uHasTint > 0.5) {
      vec4 tm = texture2D(uTintMaskRimLightMask, vNprUv);
      base = mix(base, base * uTintColor * 2.0, tm.r);
    }

    // wrapped diffuse from the normal(-roughness) map, s2-style
    vec3 nrm = texture2D(uNormalRoughness, vNprUv).rgb;
    vec3 n = normalize(nrm * 2.0 - 1.0 + vec3(0.0, 0.0, 1.0));
    float ndl = dot(normalize(vNprNormal), normalize(uLightDir)) * 0.5 + 0.5;
    vec3 lit = base * (0.42 + 0.58 * smoothstep(0.25, 0.75, ndl));

    // rim light from the tint/rim mask g channel
    float fresnel = pow(1.0 - max(dot(normalize(vNprNormal), normalize(vNprViewDir)), 0.0), uRimPower);
    float rimMask = uHasTint > 0.5 ? texture2D(uTintMaskRimLightMask, vNprUv).g : 1.0;
    lit += uRimColor * fresnel * uRimStrength * rimMask;
```

Lines 1277-1302, the outline (an additive back-side shell scaled by the model's size):

```js
    // Source 2 outlines are additive shells, not opaque duplicate meshes. A
    // declared but zero-valued mask means outline disabled for that slot.
    const enabledMask = value => typeof value === "string"
      || (value && Array.isArray(value.const) && value.const.slice(0, 3).some(channel => Number(channel) > 0));
    const outlineEntry = materials.find(entry => enabledMask(entry.def?.channels?.nprOutlineMask));
    if (outlineEntry) {
      const params = outlineEntry.def?.params || {};
      const tint = params.g_vSolidOutlineTint || [0.1, 0.1, 0.1];
      const additive = params.g_vSolidOutlineAdditive || [0, 0, 0];
      const outlineColor = new THREE.Color(...);
      const outlineMaterial = new THREE.MeshBasicMaterial({
        color: outlineColor,
        side: THREE.BackSide,
        transparent: true,
        blending: THREE.AdditiveBlending,
        depthTest: true,
        depthWrite: false,
      });
```

Line 1092-1098, the one place a channel may be a constant instead of a file:

```js
  // A channel is normally a URL. When the .vmat declared a constant vector
  // (TextureNormal1, TextureAmbientOcclusion1, ...), VRF emits a 1x1 PNG and
  // the manifest inlines that value as {const:[r,g,b,a]} instead. Build the
  // 1x1 texture at runtime so the exact constant is used and no stub files ship.
```

### 3. `F:/Documents/lovander_haze_old/haze/materials/haze_body.vmat` — a family material in the wild

The quoted-key form of the same fields, the family's default textures, and the family's texture
suffixes (`_color.png`, `_ao.png`, `_metal.png`, `_rough.png`, `_mask.png`):

```
	TextureAmbientOcclusion1	"models/heroes_staging/haze/materials/haze_body_ao.png"
	TextureColor1	"models/heroes_staging/haze/materials/haze_body_color.png"
	TextureMetalness1	"models/heroes_staging/haze/materials/haze_body_f1e83e36_metal.png"
	TextureNormal1	"models/heroes_staging/haze/materials/haze_body_rough.png"
	TextureRoughness1	"models/heroes_staging/haze/materials/haze_body_rough_228adafc_rough.png"
	TextureSelfIllumMask1	"materials/default/default_mask.tga"
	TextureTintMask1	"materials/default/default_mask.tga"
```

### 4. `F:/Documents/materials/default/` — the family defaults, on this machine

`default_22e6f7_metal.png`, `default_7be61377_rough.png`, `default_mask_8d0774e6_mask.png`. Civilians
holds its own `materials/default/default_mask.png`, `default_ao.png`, `default_rough.png` in the same
role.

## What does not exist

No other family folder reads or shades this pipeline. The searches, and their results:

| Search | Command | Result |
|---|---|---|
| `.vmat` anywhere in the family tree | `find F:/Documents -maxdepth 4 -iname "*.vmat"` | only mod material dumps (`lovander_haze_old/haze/materials/*`, `drifter_lower_body.vmat`) and the CSDK tree — no Civilians-usable renderer |
| `.vmat` in `deadlock-classic` | glob `**/*.vmat` | 0 files |
| `vmat`, `TextureColor1`, `pbr.vfx` in `deadlock-classic` | code search over `classic/`, `tools/`, `native/` | 1 file, `tools/secrets_gate.py` (a scan pattern), 0 parsers, 0 shaders |
| `vmat`, `pbr.vfx` in `AWA3D` | code search over `client/src` | 0 |
| `vmat`, `pbr.vfx` in `ala-system` | code search | 0 |
| `vmat`, `pbr.vfx` in `orchestration-devkit/src` | code search | 0 |
| `vmat`, `pbr.vfx` in `portal-shell`, `popit-shell`, `popit-blender` | code search, each | 0 |

**Conclusion.** The family's pbr.vfx material handling is `alacripose-landing`: a Python reader that
turns `.vmat` text into channel URLs and tint vectors, and a three.js NPR viewer that shades from
those. Civilians follows that reader's field names and parse, and that viewer's tint mask, occlusion,
stepped diffuse, fresnel rim and additive inverted-hull outline (`src/vmat.ts`).

Three differences, all deliberate and named in `src/vmat.ts`:

1. the family's step is applied to the summed direct light of this level's own lighting pass, not to
   one key direction, because a level has many lamps and fog and its lighting is manipulable
   (contract 5.2, line 334);
2. self illumination is added through the mask and tint — the fields exist in the family `.vmat`, the
   viewer does not shade them, and no Civilians surface emits, so the scale is 0 everywhere;
3. the rim power is one level value where the viewer passes it per model.

`TextureMetalness1` and `TextureRoughness1` are read and carried by the `.vmat` and the table, but the
family shader uses only the normal map and no metalness: Civilians' shading likewise does not consume
them. That is the family's behaviour, not an omission of ours.
