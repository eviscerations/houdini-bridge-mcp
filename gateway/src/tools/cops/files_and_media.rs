//! Nodes that read files, media, cameras or models. Every path is confined.
//!
//! Python side: `handlers/cops.py`.

use super::super::schema::Kind::*;
use super::super::schema::{Param, ToolDef};

pub(super) fn tools() -> Vec<ToolDef> {
    vec![
        // ── COP SECURITY-GATED cluster (11) — the Copernicus nodes that touch the FILESYSTEM or a
        //    model file. Every filesystem-path param is FsPath (realpath-confined to the working dir
        //    by the executor's confined_path; a path outside it RAISES). RCE surfaces are ABSENT by
        //    design: no `opencl` (GPU-kernel source), no `pythonsnippet` (Python), no `wrangle` (raw
        //    COP VEX — deferred to a validated profile). rop_image's pre/post render SCRIPT-callback
        //    fields are intentionally not exposed. Data-only members (slapcompimport/cache/fetch/
        //    cameraimport/ociotransform/livevideo/denoiseai) carry NO fs path at all. ──
        ToolDef {
            name: "cop_file",
            category: "Copernicus / COP",
            description: "COP generator: read an image from disk (File). `filename` is confined to the working directory (a path outside it is rejected). Created in the shared /obj/cops copnet.",
            params: vec![
                Param::req("filename", FsPath { write: false }, "Input image file, confined to the working directory."),
                Param::opt("name", Str, "Node name."),
            ],
        },
        ToolDef {
            name: "cop_rop_image",
            category: "Copernicus / COP",
            description: "COP output driver: write the incoming COP stream to an image on disk (ROP Image Output). `input` = the COP layer to render (input 0). `output` is confined to the working directory (outside is rejected). `mkpath` creates missing output dirs. Pre/post render script-callback fields are not exposed.",
            params: vec![
                Param::req("input", NodePath, "COP layer to render (input 0)."),
                Param::req("output", FsPath { write: true }, "Output image path, confined to the working directory."),
                Param::opt("coppath", NodePath, "COP node path to render instead of the wired input."),
                Param::opt("mkpath", Bool, "Create missing output directories."),
                Param::opt("name", Str, "Node name."),
            ],
        },
        ToolDef {
            name: "cop_font",
            category: "Copernicus / COP",
            description: "COP: render text as an image (Font). `file` = the font-file path (*.ttf/*.otf/...), confined to the working directory (outside is rejected). `text` = the string to render. Optional `input` wires a background layer to input 0.",
            params: vec![
                Param::opt("file", FsPath { write: false }, "Font file (*.ttf/*.otf/*.ttc/...), confined to the working directory."),
                Param::opt("text", Str, "Text string to render."),
                Param::opt("input", NodePath, "Optional background layer (input 0)."),
                Param::opt("name", Str, "Node name."),
            ],
        },
        ToolDef {
            name: "cop_onnx",
            category: "Copernicus / COP",
            description: "COP: run ONNX model inference over an image (ONNX Inference). `input` = the source layer (input 0). `model_file` = the .onnx model/weights path, confined to the working directory (outside is rejected).",
            params: vec![
                Param::req("input", NodePath, "Source layer (input 0)."),
                Param::opt("model_file", FsPath { write: false }, "ONNX model/weights file (*.onnx), confined to the working directory."),
                Param::opt("name", Str, "Node name."),
            ],
        },
        ToolDef {
            name: "cop_slapcomp_import",
            category: "Copernicus / COP",
            description: "COP: pull the in-memory slap-comp render buffer (Slap Comp Import). Data-only, no disk path (the slap comp is an in-memory render/MPlay buffer). `live` re-imports on cook; `camera_space` toggles slap-comp camera space. Optional `input` wires to input 0.",
            params: vec![
                Param::opt("input", NodePath, "Optional layer (input 0)."),
                Param::opt("live", Bool, "Re-import the slap-comp buffer on cook."),
                Param::opt("camera_space", Bool, "Use slap-comp camera space."),
                Param::opt("name", Str, "Node name."),
            ],
        },
        ToolDef {
            name: "cop_cache",
            category: "Copernicus / COP",
            description: "COP: an in-memory per-frame cache of the incoming layer (Cache). Data-only, no disk path (RAM cache only). `input` = the layer to cache (input 0). `max_frames` caps cached frames; `clear_on_change` flushes when upstream changes.",
            params: vec![
                Param::req("input", NodePath, "Layer to cache (input 0)."),
                Param::opt("max_frames", Int { min: 1, max: 1000000 }, "Maximum cached frames."),
                Param::opt("clear_on_change", Bool, "Flush the cache when upstream changes."),
                Param::opt("name", Str, "Node name."),
            ],
        },
        ToolDef {
            name: "cop_fetch",
            category: "Copernicus / COP",
            description: "COP generator: fetch another COP node's output by path (Fetch). Data-only -- `coppath` is a COP node path inside Houdini, not a filesystem path.",
            params: vec![
                Param::opt("coppath", NodePath, "COP node path to fetch."),
                Param::opt("name", Str, "Node name."),
            ],
        },
        ToolDef {
            name: "cop_camera_import",
            category: "Copernicus / COP",
            description: "COP generator: import a scene camera's parameters (Camera Import). Data-only -- `camera` is an OBJ camera path inside Houdini, not a filesystem path.",
            params: vec![
                Param::opt("camera", NodePath, "Scene camera (OBJ) node path."),
                Param::opt("name", Str, "Node name."),
            ],
        },
        ToolDef {
            name: "cop_ocio_transform",
            category: "Copernicus / COP",
            description: "COP: apply an OpenColorIO color-space transform (OCIO Transform). Data-only -- source/to space are OCIO color-space NAME strings (resolved against the active OCIO config), not filesystem paths. `input` = the source layer (input 0).",
            params: vec![
                Param::req("input", NodePath, "Source layer (input 0)."),
                Param::opt("source_space", Str, "Source OCIO color-space name."),
                Param::opt("to_space", Str, "Destination OCIO color-space name."),
                Param::opt("to_display", Str, "OCIO display name."),
                Param::opt("to_view", Str, "OCIO view name."),
                Param::opt("name", Str, "Node name."),
            ],
        },
        ToolDef {
            name: "cop_live_video",
            category: "Copernicus / COP",
            description: "COP generator: capture frames from a live video/webcam device (Live Video). Data-only -- `source`/`config` are capture-device id/config strings (device selection), not filesystem paths.",
            params: vec![
                Param::opt("source", Str, "Capture-device id/name."),
                Param::opt("config", Str, "Capture-device config string."),
                Param::opt("name", Str, "Node name."),
            ],
        },
        ToolDef {
            name: "cop_denoise_ai",
            category: "Copernicus / COP",
            description: "COP: AI-denoise the incoming layer (Denoise AI). Data-only -- `denoiser` is a built-in denoiser menu token (weights ship inside the denoiser library); the node exposes no model-file param. `input` = the noisy layer (input 0).",
            params: vec![
                Param::req("input", NodePath, "Noisy layer (input 0)."),
                Param::opt("denoiser", Str, "Built-in denoiser menu token."),
                Param::opt("name", Str, "Node name."),
            ],
        },
    ]
}
