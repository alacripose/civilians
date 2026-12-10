//! The material contract.
//!
//! Every `.vmat` under `materials/` is read as text, the way `src/vmat.ts` reads it at run time and
//! the way the family builder reads it (`alacripose-landing/tools/build_npr_materials.py`, its
//! `parse_vmat`). The test fails when:
//!
//!   * a `.vmat` is missing a group the level shades from, or is not `pbr.vfx`;
//!   * a `.vmat` names a texture that is not in the tree;
//!   * a surface is a flat colour: no colour image, no tint mask, no normal, no roughness.
//!
//! It also fails when the renderer goes back to holding a colour or a roughness of its own: the
//! surface's numbers live in the `.vmat`, so `shininess` and `MAT_COLOR` must not appear in the
//! renderer sources.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// The surfaces the contract names (`contracts/civilians_game_contract.md:310-312`) plus the floor
/// the civilian stands on and the entity.
const SURFACES: &[&str] = &[
    "painted-steel",
    "cast-iron",
    "riveted-metal",
    "industrial-concrete",
    "cable-sheathing",
    "pipe",
    "mechanical-assembly",
    "institutional-furnishing",
    "floor",
    "entity",
];

const GROUPS: &[&str] = &[
    "Alt Textures",
    "Color",
    "Detail",
    "Fog",
    "Metalness",
    "Normal and Roughness",
    "NPR",
    "Occlusion",
    "Rendering",
    "Self Illum",
    "Texture Coordinates",
];

const TEXTURES: &[&str] = &[
    "TextureColor1",
    "TextureNormal1",
    "TextureRoughness1",
    "TextureMetalness1",
    "TextureAmbientOcclusion1",
    "TextureTintMask1",
    "TextureNprOutlineMask1",
    "TextureSelfIllumMask1",
];

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("the core sits in the repository")
        .to_path_buf()
}

/// The family parse, and the example's bare-key form. A quoted key puts the value at the third
/// split (`\t"TextureColor1"\t"path"`); a bare key puts it at the second (`\tTextureColor1 "path"`).
fn parse(text: &str) -> BTreeMap<String, String> {
    let mut props = BTreeMap::new();
    for line in text.lines() {
        let parts: Vec<&str> = line.split('"').collect();
        if parts.len() == 1 {
            // `F_USE_NPR_LIGHTING 1`: a flag's value is a bare number.
            let mut words = parts[0].split_whitespace();
            if let (Some(key), Some(value)) = (words.next(), words.next()) {
                props.insert(key.to_string(), value.to_string());
            }
            continue;
        }
        if parts.len() < 3 {
            continue;
        }
        if parts[0].trim().is_empty() {
            if parts.len() >= 4 && !parts[1].is_empty() {
                props.insert(parts[1].to_string(), parts[3].to_string());
            }
        } else if !parts[1].is_empty() && !parts[0].trim().is_empty() {
            props.insert(parts[0].trim().to_string(), parts[1].to_string());
        }
    }
    props
}

fn vmat_files() -> Vec<(String, PathBuf)> {
    let dir = root().join("materials");
    let mut out = Vec::new();
    for entry in std::fs::read_dir(&dir).expect("materials/ exists") {
        let path = entry.expect("a readable entry").path();
        if path.extension().and_then(|e| e.to_str()) != Some("vmat") {
            continue;
        }
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .expect("a named material")
            .to_string();
        out.push((stem, path));
    }
    out.sort();
    out
}

#[test]
fn every_contract_surface_has_a_vmat() {
    let names: Vec<String> = vmat_files().into_iter().map(|(name, _)| name).collect();
    for surface in SURFACES {
        assert!(
            names.iter().any(|n| n == surface),
            "materials/{surface}.vmat is missing; the surfaces are {:?}",
            SURFACES
        );
    }
}

#[test]
fn a_vmat_carries_every_shaded_group_and_its_textures() {
    for (name, path) in vmat_files() {
        let text = std::fs::read_to_string(&path).expect("a readable .vmat");
        let props = parse(&text);

        assert_eq!(
            props.get("shader").map(String::as_str),
            Some("pbr.vfx"),
            "materials/{name}.vmat is not a pbr.vfx material"
        );
        for flag in ["F_USE_NPR_LIGHTING", "F_SOLID_COLOR_OUTLINE", "F_SELF_ILLUM", "F_DETAIL"] {
            assert!(
                props.contains_key(flag),
                "materials/{name}.vmat has no {flag} flag"
            );
        }
        for group in GROUPS {
            assert!(
                text.contains(&format!("\"{group}\"")),
                "materials/{name}.vmat is missing the {group} group"
            );
        }
        for texture in TEXTURES {
            assert!(
                props.contains_key(*texture),
                "materials/{name}.vmat names no {texture}"
            );
        }

        // A texture field is a path unless it is a constant vector. Every surface here must carry
        // real images for the channels the level reads.
        for channel in [
            "TextureColor1",
            "TextureNormal1",
            "TextureRoughness1",
            "TextureTintMask1",
            "TextureAmbientOcclusion1",
            "TextureNprOutlineMask1",
        ] {
            let value = props.get(channel).expect("checked above");
            assert!(
                !value.starts_with('['),
                "materials/{name}.vmat has a constant for {channel}: that is a flat surface"
            );
        }

        for (key, value) in &props {
            if !key.starts_with("Texture") || value.starts_with('[') {
                continue;
            }
            let file = root().join(value);
            assert!(
                file.is_file(),
                "materials/{name}.vmat names {key} = {value}, which is not in the tree"
            );
        }
    }
}

#[test]
fn the_renderer_holds_no_surface_colour_or_roughness() {
    for source in ["src/visual.ts", "src/main.ts", "src/vmat.ts"] {
        let text = std::fs::read_to_string(root().join(source)).expect("a renderer source");
        assert!(
            !text.contains("shininess"),
            "{source} still sets a roughness of its own; it belongs in a .vmat"
        );
        assert!(
            !text.contains("MAT_COLOR"),
            "{source} still holds a surface colour; it belongs in a .vmat"
        );
        assert!(
            !text.contains("MeshPhongMaterial"),
            "{source} still shades with its own material; every surface is a .vmat"
        );
    }
}
