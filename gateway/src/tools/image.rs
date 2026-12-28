//! Images and textures (SideFX Labs).
//!
//! Python side: `handlers/labs_image.py`.

use super::schema::Kind::*;
use super::schema::{Param, ToolDef};

pub(super) fn tools() -> Vec<ToolDef> {
    vec![
        // ---- SideFX Labs: Cop2 Image + Rop exporters ----
        // ---- SideFX Labs — legacy Cop2 (2D image/texture) nodes ----
        ToolDef {
            name: "sbs_archive",
            category: "Image / texture",
            description: "SideFX Labs SBS Archive — a Cop2 GENERATOR that reads a Substance `.sbsar` archive and outputs its rendered texture into the shared /obj/cops2 cop2net. Data-only / SECURITY: the `.sbsar` file path is realpath-confined to the working directory (a file READ); the Reload button and per-frame scope params are not exposed.",
            params: vec![
                Param::opt("name", Str, "Name for the new Cop2 node."),
                Param::opt("file", FsPath { write: false }, "Substance .sbsar archive to read (confined to the working directory)."),
                Param::opt("resolution", Int { min: 16, max: 8192 }, "Output resolution (sets both size components, square)."),
            ],
        },
        ToolDef {
            name: "blackbody_texture",
            category: "Image / texture",
            description: "SideFX Labs Blackbody (labs::blackbody_cop) — a Cop2 generator mapping temperature (Kelvin) to emitted blackbody color across the image, from temperature_low to temperature_high, with tonemap / gamma / adaptation / burn controls. Optional `input` (a Cop2 node path) drives it from an input temperature image (chained); otherwise created bare in /obj/cops2. Data-only.",
            params: vec![
                Param::opt("name", Str, "Name for the new Cop2 node."),
                Param::opt("input", NodePath, "Optional upstream Cop2 temperature image (input 0)."),
                Param::opt("resolution", Int { min: 16, max: 8192 }, "Output resolution (square)."),
                Param::opt("temperature_low", Num { min: 0.0, max: 40000.0 }, "Low temperature (Kelvin)."),
                Param::opt("temperature_high", Num { min: 0.0, max: 40000.0 }, "High temperature (Kelvin)."),
                Param::opt("gamma", Num { min: 1e-3, max: 10.0 }, "Output gamma."),
                Param::opt("adaptation", Num { min: 0.0, max: 10.0 }, "Tonemap adaptation."),
                Param::opt("burn", Num { min: 0.0, max: 10.0 }, "Tonemap burn."),
                Param::opt("ramp_intensity", Num { min: 0.0, max: 100.0 }, "Ramp intensity."),
                Param::opt("clip_value", Num { min: 0.0, max: 1e6 }, "Clip value."),
                Param::opt("pyro_shader", Bool, "Use the pyro-shader blackbody method."),
                Param::opt("tonemap", Bool, "Apply tonemapping."),
            ],
        },
        ToolDef {
            name: "attribute_to_texture",
            category: "Image / texture",
            description: "SideFX Labs Attribute Import (labs::attribute_import) — a Cop2 generator that rasterizes a geometry point/vertex ATTRIBUTE into a texture over the geometry's UV layout. `geometry` is a read-only scene op-path reference to a SOP (e.g. /obj/geo1/OUT), NOT a filesystem path; `uv_attr` selects the UV attribute; `attr_rgb` / `attr_alpha` name the attributes written to RGB / alpha. Data-only (no file surface, no code parm).",
            params: vec![
                Param::opt("name", Str, "Name for the new Cop2 node."),
                Param::opt("resolution", Int { min: 16, max: 8192 }, "Output resolution (square)."),
                Param::opt("geometry", NodePath, "SOP op-path whose attributes are rasterized (scene reference)."),
                Param::opt("uv_attr", Str, "UV attribute name (default uv)."),
                Param::opt("attr_rgb", Str, "Attribute name written to RGB."),
                Param::opt("attr_alpha", Str, "Attribute name written to alpha."),
            ],
        },
        ToolDef {
            name: "grid_texture",
            category: "Image / texture",
            description: "SideFX Labs Grid Texture (labs::grid_texture) — a Cop2 generator producing a UV checker/grid reference texture with optional per-tile text, borders and colors. `tiling` multiplies the grid density; colors take an [r,g,b] list (JSON). Data-only; the `font` file parm is left at its default (not exposed).",
            params: vec![
                Param::opt("name", Str, "Name for the new Cop2 node."),
                Param::opt("resolution", Int { min: 16, max: 8192 }, "Output resolution (square)."),
                Param::opt("tiling", Int { min: 1, max: 256 }, "Grid tiling multiplier."),
                Param::opt("border", Bool, "Draw tile borders."),
                Param::opt("border_thickness", Num { min: 0.0, max: 1.0 }, "Border thickness."),
                Param::opt("text", Bool, "Draw per-tile text labels."),
                Param::opt("text_outline", Bool, "Outline the text."),
                Param::opt("foreground_color", Str, "Foreground color as JSON [r,g,b], e.g. \"[0.8,0.8,0.8]\"."),
                Param::opt("bg_color", Str, "Background color as JSON [r,g,b]."),
                Param::opt("text_color", Str, "Text color as JSON [r,g,b]."),
                Param::opt("outline_color", Str, "Text-outline color as JSON [r,g,b]."),
                Param::opt("border_color", Str, "Border color as JSON [r,g,b]."),
            ],
        },
        ToolDef {
            name: "normal_color",
            category: "Image / texture",
            description: "SideFX Labs Normal Color (labs::normal_color) — a Cop2 generator emitting a flat tangent-space normal-map color field (the default 'up' normal, RGB 0.5/0.5/1) at the chosen resolution; the base layer you composite detail normals onto. Data-only (no file surface).",
            params: vec![
                Param::opt("name", Str, "Name for the new Cop2 node."),
                Param::opt("resolution", Int { min: 16, max: 8192 }, "Output resolution (square)."),
            ],
        },
        ToolDef {
            name: "normal_map",
            category: "Image / texture",
            description: "SideFX Labs Normal Map (labs::normal_map) — a Cop2 FILTER converting an input height/grayscale image (input 0) into a tangent-space normal map. `strength` scales the bump; `blur_strength` pre-blurs the height; `flip_x`/`flip_y` flip the derivative axes (green-channel convention). Data-only; the deprecated old strength parm is not exposed.",
            params: vec![
                Param::req("input", NodePath, "Upstream Cop2 height/grayscale image (input 0)."),
                Param::opt("name", Str, "Name for the new Cop2 node."),
                Param::opt("strength", Num { min: 0.0, max: 100.0 }, "Bump strength multiplier."),
                Param::opt("blur_strength", Num { min: 0.0, max: 100.0 }, "Pre-blur applied to the height."),
                Param::opt("flip_x", Bool, "Flip the X derivative."),
                Param::opt("flip_y", Bool, "Flip the Y derivative (DirectX<->OpenGL green channel)."),
            ],
        },
        ToolDef {
            name: "normal_combine",
            category: "Image / texture",
            description: "SideFX Labs Normal Combine (labs::normal_combine) — a Cop2 FILTER that layers a detail normal map (input 1) over a base normal map (input 0) with correct reoriented normal blending. Both inputs required. Data-only (no params).",
            params: vec![
                Param::req("input", NodePath, "Base normal map Cop2 (input 0)."),
                Param::req("input2", NodePath, "Detail normal map Cop2 (input 1)."),
                Param::opt("name", Str, "Name for the new Cop2 node."),
            ],
        },
        ToolDef {
            name: "normal_invert",
            category: "Image / texture",
            description: "SideFX Labs Normal Invert (labs::normal_invert) — a Cop2 FILTER that inverts selected axes of a tangent-space normal map (input 0). `invert_y` is the usual DirectX<->OpenGL green-channel flip; `invert_x`/`invert_z` are also exposed. Data-only.",
            params: vec![
                Param::req("input", NodePath, "Upstream normal-map Cop2 (input 0)."),
                Param::opt("name", Str, "Name for the new Cop2 node."),
                Param::opt("invert_x", Bool, "Invert the X (red) axis."),
                Param::opt("invert_y", Bool, "Invert the Y (green) axis."),
                Param::opt("invert_z", Bool, "Invert the Z (blue) axis."),
            ],
        },
        ToolDef {
            name: "normal_levels",
            category: "Image / texture",
            description: "SideFX Labs Normal Levels (labs::normal_levels) — a Cop2 FILTER applying a levels/gamma remap to a normal map (input 0). `input_levels` [low,high] and `output_levels` [low,high] are 2-value JSON lists; `gamma` is scalar. Data-only.",
            params: vec![
                Param::req("input", NodePath, "Upstream normal-map Cop2 (input 0)."),
                Param::opt("name", Str, "Name for the new Cop2 node."),
                Param::opt("input_levels", Str, "Input levels as JSON [low,high], e.g. \"[0.0,1.0]\"."),
                Param::opt("output_levels", Str, "Output levels as JSON [low,high]."),
                Param::opt("gamma", Num { min: 1e-3, max: 10.0 }, "Gamma."),
            ],
        },
        ToolDef {
            name: "normal_rotate",
            category: "Image / texture",
            description: "SideFX Labs Normal Rotate (labs::normal_rotate) — a Cop2 FILTER that rotates the tangent-space normal vectors of an input normal map (input 0) by `angle` degrees about the surface normal (keeps the map consistent when the texture is rotated on the UVs). Data-only.",
            params: vec![
                Param::req("input", NodePath, "Upstream normal-map Cop2 (input 0)."),
                Param::opt("name", Str, "Name for the new Cop2 node."),
                Param::opt("angle", Num { min: -360.0, max: 360.0 }, "Rotation angle (degrees)."),
            ],
        },
        ToolDef {
            name: "normal_normalize",
            category: "Image / texture",
            description: "SideFX Labs Normal Normalize (labs::normal_normalize) — a Cop2 FILTER that re-normalizes every pixel of an input normal map (input 0) back to unit length (fixes non-unit normals after blending or filtering). Data-only (no params).",
            params: vec![
                Param::req("input", NodePath, "Upstream normal-map Cop2 (input 0)."),
                Param::opt("name", Str, "Name for the new Cop2 node."),
            ],
        },
        ToolDef {
            name: "vector_normalize",
            category: "Image / texture",
            description: "SideFX Labs Vector Normalize (labs::vector_normalize) — a Cop2 FILTER that rescales an input vector image (input 0) into a normalized range: `enable` turns it on; `min`/`max` set the target range the vector magnitudes are fit into. Data-only.",
            params: vec![
                Param::req("input", NodePath, "Upstream vector-image Cop2 (input 0)."),
                Param::opt("name", Str, "Name for the new Cop2 node."),
                Param::opt("enable", Bool, "Enable the normalization."),
                Param::opt("min", Num { min: -1e6, max: 1e6 }, "Target range minimum."),
                Param::opt("max", Num { min: -1e6, max: 1e6 }, "Target range maximum."),
            ],
        },
        ToolDef {
            name: "demosaic",
            category: "Image / texture",
            description: "SideFX Labs Demosaic (labs::demosaic) — a Cop2 FILTER that unpacks a rows x columns sprite atlas / flipbook sheet (input 0) into an individual frame: `frame` selects the tile, `start_frame` offsets the numbering. Data-only.",
            params: vec![
                Param::req("input", NodePath, "Upstream sprite-sheet Cop2 (input 0)."),
                Param::opt("name", Str, "Name for the new Cop2 node."),
                Param::opt("rows", Int { min: 1, max: 256 }, "Atlas rows."),
                Param::opt("columns", Int { min: 1, max: 256 }, "Atlas columns."),
                Param::opt("frame", Int { min: 0, max: 65536 }, "Tile/frame index to extract."),
                Param::opt("start_frame", Int { min: 0, max: 65536 }, "Frame-numbering offset."),
            ],
        },
    ]
}
