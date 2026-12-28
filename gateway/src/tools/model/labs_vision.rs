//! SideFX Labs computer-vision data, plus UV checks and test geometry.
//!
//! Python side: `handlers/labs_cv_geo.py`.

use super::super::schema::Kind::*;
use super::super::schema::{Param, ToolDef};

pub(super) fn tools() -> Vec<ToolDef> {
    vec![
        // ---- SideFX Labs: SOP remainder (CV/Integration/Biome/Pipeline-io) ----
        // ---- SideFX Labs — CV synthetic-data + UV/Mesh/Time geometry utils ----
        ToolDef {
            name: "ml_cv_directory_import",
            category: "Model & geometry",
            description: "SideFX Labs ML CV Directory Import — a SOURCE node (0 inputs) that imports asset geometry from a directory matching a filename pattern; the entry point for computer-vision synthetic-data staging. Builds a fresh /obj geo (fails on name collision). Data-only: `dir` is a directory READ confined to the working directory ONLY when supplied; otherwise the bundled SideFX sample-asset default is used.",
            params: vec![
                Param::req("name", Str, "Name for the new /obj geometry (must not exist)."),
                Param::opt("dir", FsPath { write: false }, "Directory to import from (confined to the working directory; omit to use the bundled sample assets)."),
                Param::opt("filepattern", Str, "Filename glob pattern (default *crag.usd)."),
                Param::opt("importnum", Int { min: 0, max: 1_000_000 }, "Index of the matching file to import (default 0)."),
                Param::opt("importall", Bool, "Import all matching files instead of a single index."),
            ],
        },
        ToolDef {
            name: "ml_cv_keypoint_metadata",
            category: "Model & geometry",
            description: "SideFX Labs ML CV Keypoint Metadata — assigns keypoint ground-truth metadata (keypoint radius, 3D positions, skeleton connectivity) to the input geo for pose-estimation training data. `input` (input 0) MUST already carry a `kp_name` point attribute naming each keypoint. The per-keypoint / per-connection multiparm lists stay at HDA defaults; the dome-camera LOP/prim path refs are left unset. Data-only (no file surface).",
            params: vec![
                Param::req("input", NodePath, "Keypoint-tagged mesh SOP (input 0); needs a `kp_name` point attribute."),
                Param::opt("name", Str, "Name for the node."),
                Param::opt("radx", Num { min: 1e-4, max: 10.0 }, "Keypoint radius (default 0.01)."),
                Param::opt("compgt", Bool, "Compute ground truth (default on)."),
                Param::opt("kp3d", Bool, "Include keypoint 3D metadata."),
                Param::opt("hasSkel", Bool, "Include skeleton connectivity (default on)."),
                Param::opt("assignkp", Bool, "Assign keypoint metadata (default on)."),
                Param::opt("viscolor", Bool, "Assign point colors (default on)."),
            ],
        },
        ToolDef {
            name: "ml_cv_label_metadata",
            category: "Model & geometry",
            description: "SideFX Labs ML CV Label Metadata — tags geometry (or a group) with a category ID/name plus an optional instance ID for segmentation/detection training. `input` (input 0) = the mesh; optional `defs` (input 1) supplies label definitions. `idtype` picks the instance ID from a running index or from a named attribute. Data-only.",
            params: vec![
                Param::req("input", NodePath, "Mesh SOP (input 0)."),
                Param::opt("defs", NodePath, "Optional label-definitions SOP wired to input 1."),
                Param::opt("name", Str, "Name for the node."),
                Param::opt("group", Str, "Group to label (empty = all)."),
                Param::opt("grouptype", Enum(&["guess", "vertices", "edges", "points", "prims"]), "Group element type (default guess)."),
                Param::opt("categoryid", Int { min: -1_000_000, max: 1_000_000 }, "Category ID (default 0)."),
                Param::opt("categoryname", Str, "Category name."),
                Param::opt("enableinstid", Bool, "Enable instance ID (default on)."),
                Param::opt("idtype", Enum(&["index", "attribute"]), "Instance ID source: running index or a named attribute."),
                Param::opt("attribute", Str, "Attribute name to read the instance ID from (idtype=attribute)."),
                Param::opt("instid", Int { min: -1_000_000, max: 1_000_000 }, "Instance ID (index mode, default 0)."),
            ],
        },
        ToolDef {
            name: "ml_cv_promote_synth_attribute",
            category: "Model & geometry",
            description: "SideFX Labs ML CV Promote Synth Attribute — promotes a synthetic-data attribute from one geometry class to another (e.g. primitive -> point) with a chosen aggregation method, so labels land on the right elements. `input` (input 0) = the mesh. Data-only.",
            params: vec![
                Param::req("input", NodePath, "Mesh SOP (input 0)."),
                Param::opt("name", Str, "Name for the node."),
                Param::opt("attrname", Str, "Attribute to promote."),
                Param::opt("attrpromote", Bool, "Promote to a point attribute."),
                Param::opt("inclass", Enum(&["detail", "primitive", "point", "vertex"]), "Original attribute class (default point)."),
                Param::opt("method", Enum(&["max", "min", "mean", "mode", "median", "sum", "sumsquare", "rms", "first", "last", "array"]), "Aggregation method (default mean)."),
                Param::opt("delorig", Bool, "Delete the original attribute after promotion."),
            ],
        },
        ToolDef {
            name: "ml_cv_rop_annotation_output",
            category: "Model & geometry",
            description: "SideFX Labs ML CV Annotation Output — WIRE-ONLY writer that exports COCO-style JSON annotations (category/instance IDs, bounding data) for the input synthetic frame. `input` (input 0) = the labelled mesh; optional `cam` (input 1) = the camera. Mirrors maps_baker: the graph is BUILT and configured but the Export/Aggregate JSON Buttons are NEVER pressed (the human fires the export). Returns rendered=false. SECURITY: `outputpath` is realpath-confined to the working directory; `filename` is a sanitized bare leaf (no path separators); no code/callback parm is set.",
            params: vec![
                Param::req("input", NodePath, "Labelled mesh SOP (input 0)."),
                Param::opt("cam", NodePath, "Optional camera wired to input 1."),
                Param::opt("name", Str, "Name for the node."),
                Param::opt("partitionby", Enum(&["piece", "connectivity"]), "Partition annotations by piece attribute or 3D connectivity (default piece)."),
                Param::opt("piece_class", Enum(&["primitive", "point"]), "Piece element class (default primitive)."),
                Param::opt("pieceattr", Str, "Piece attribute (default instance_id)."),
                Param::opt("group", Str, "Group to annotate (empty = all)."),
                Param::opt("grouptype", Enum(&["guess", "breakpoints", "edges", "points", "prims"]), "Group element type (default guess)."),
                Param::opt("removegrp", Bool, "Delete unused groups."),
                Param::opt("outputpath", FsPath { write: true }, "Output directory for the JSON (confined to the working directory)."),
                Param::opt("filename", Str, "Output filename leaf (no path separators)."),
            ],
        },
        ToolDef {
            name: "ml_cv_texture_mask",
            category: "Model & geometry",
            description: "SideFX Labs ML CV Texture Mask — assigns a texture instance ID and a category ID/name to the input geometry so a rendered texture region becomes a labelled mask in the synthetic dataset. `input` (input 0) = the mesh. Data-only.",
            params: vec![
                Param::req("input", NodePath, "Mesh SOP (input 0)."),
                Param::opt("name", Str, "Name for the node."),
                Param::opt("texinstid", Int { min: -1_000_000, max: 1_000_000 }, "Texture instance ID (default 0)."),
                Param::opt("categoryid", Int { min: -1_000_000, max: 1_000_000 }, "Category ID (default 0)."),
                Param::opt("categoryname", Str, "Category name."),
            ],
        },
        ToolDef {
            name: "ml_cv_vector_data",
            category: "Model & geometry",
            description: "SideFX Labs ML CV Vector Data — computes per-point vector data (e.g. a screen-space motion/direction vector from a source point) for the synthetic frame. `input` (input 0) = the mesh; requires EITHER a `srcept` source-point number OR a `prev` second input (input 1). The dome-camera LOP/prim path refs are left unset. Data-only.",
            params: vec![
                Param::req("input", NodePath, "Mesh SOP (input 0)."),
                Param::opt("prev", NodePath, "Optional second frame/geo SOP wired to input 1."),
                Param::opt("name", Str, "Name for the node."),
                Param::opt("srcept", Str, "Source point number/group the vector points from."),
                Param::opt("visvector", Bool, "Visualize the vector (default on)."),
                Param::opt("vectorattrprefix", Str, "Prefix for the written vector attribute."),
            ],
        },
        ToolDef {
            name: "ml_cv_visualize_keypoints",
            category: "Model & geometry",
            description: "SideFX Labs ML CV Visualize Keypoints — builds keypoint / skeleton-connectivity guide geometry from keypoint-metadata geo for inspecting synthetic-data labels. `input` (input 0) = geo carrying keypoint metadata (a terminal display node). Data-only.",
            params: vec![
                Param::req("input", NodePath, "Keypoint-metadata geo SOP (input 0)."),
                Param::opt("name", Str, "Name for the node."),
                Param::opt("viskp", Bool, "View keypoints (default on)."),
                Param::opt("visskel", Bool, "View skeleton connectivity (default on)."),
                Param::opt("jointscale", Num { min: 1e-3, max: 100.0 }, "Keypoint marker scale (default 0.3)."),
                Param::opt("wirewidth", Num { min: 1e-4, max: 100.0 }, "Skeleton wire width (default 0.05)."),
                Param::opt("radius", Num { min: 1e-4, max: 100.0 }, "Keypoint wire radius (default 0.15)."),
            ],
        },
        ToolDef {
            name: "export_uv_wireframe",
            category: "Model & geometry",
            description: "SideFX Labs Export UV Wireframe — WIRE-ONLY: renders the input mesh's UV layout (wireframe + island fill) to an image file. `input` (input 0) = a UV'd mesh. Mirrors maps_baker: the graph is BUILT + configured but the Render Button is NEVER pressed (the human fires it). Returns rendered=false. SECURITY: `outputfile` is realpath-confined to the working directory; no code/callback parm is set.",
            params: vec![
                Param::req("input", NodePath, "UV'd mesh SOP (input 0)."),
                Param::opt("name", Str, "Name for the node."),
                Param::opt("uvattrib", Str, "UV attribute to render (default uv)."),
                Param::opt("wirewidth", Num { min: 0.0, max: 1000.0 }, "Wireframe thickness (default 1)."),
                Param::opt("units", Enum(&["image", "pixels"]), "Thickness units (default pixels)."),
                Param::opt("wireopacity", Num { min: 0.0, max: 1.0 }, "Wireframe opacity (default 1)."),
                Param::opt("islandsopacity", Num { min: 0.0, max: 1.0 }, "UV-island fill opacity (default 1)."),
                Param::opt("usecd", Bool, "Color islands from the Cd attribute."),
                Param::opt("transparentbg", Bool, "Use a transparent background."),
                Param::opt("resolution", Int { min: 16, max: 8192 }, "Square output resolution (applied to width and height; default 1024)."),
                Param::opt("outputfile", FsPath { write: true }, "Output image path (confined to the working directory)."),
            ],
        },
        ToolDef {
            name: "udim_tile_number",
            category: "Model & geometry",
            description: "SideFX Labs UDIM Tile Number — computes the UDIM tile number for each element from its UVs and writes it to an attribute (default `udim_tile`). `input` (input 0) = a UV'd mesh. Data-only.",
            params: vec![
                Param::req("input", NodePath, "UV'd mesh SOP (input 0)."),
                Param::opt("name", Str, "Name for the node."),
                Param::opt("uvattrib", Str, "UV attribute to read (default uv)."),
                Param::opt("udimattrib", Str, "Output attribute name (default udim_tile)."),
                Param::opt("udimattribclass", Enum(&["primitive", "point", "vertex"]), "Class of the output attribute (default primitive)."),
                Param::opt("visualize", Bool, "Visualize the UDIM tile numbers."),
            ],
        },
        ToolDef {
            name: "visualize_uvs",
            category: "Model & geometry",
            description: "SideFX Labs Visualize UVs — builds inspection geometry for a mesh's UVs: applies a checker texture-map preview and can draw the UV islands + seams. `input` (input 0) = a UV'd mesh. SECURITY: `texturemap` is an image READ confined to the working directory ONLY when supplied; otherwise the bundled uvgrid preview is used.",
            params: vec![
                Param::req("input", NodePath, "UV'd mesh SOP (input 0)."),
                Param::opt("name", Str, "Name for the node."),
                Param::opt("group", Str, "Group to visualize (empty = all)."),
                Param::opt("uvattribute", Str, "UV attribute to visualize (default uv)."),
                Param::opt("texturemap", FsPath { write: false }, "Preview texture image (confined to the working directory; omit to use the bundled uvgrid)."),
                Param::opt("visualizeislands", Bool, "Draw UV islands."),
                Param::opt("visualizeseams", Bool, "Draw UV seams."),
                Param::opt("thickness", Num { min: 1e-4, max: 10.0 }, "Seam/island line thickness (default 0.01)."),
                Param::opt("worldspace", Bool, "View in world space instead of UV space."),
                Param::opt("blend", Num { min: 0.0, max: 1.0 }, "Preview blend (default 1)."),
            ],
        },
        ToolDef {
            name: "testgeometry_luiz",
            category: "Model & geometry",
            description: "SideFX Labs Test Geometry (Luiz) — a SOURCE node (0 inputs) that builds a ready-made test/showcase mesh (the 'Luiz' asset) for prototyping. Builds a fresh /obj geo (fails on name collision). Data-only (no file surface).",
            params: vec![
                Param::req("name", Str, "Name for the new /obj geometry (must not exist)."),
                Param::opt("scale", Num { min: 1e-3, max: 1000.0 }, "Uniform scale (default 1)."),
            ],
        },
        ToolDef {
            name: "testgeometry_paul",
            category: "Model & geometry",
            description: "SideFX Labs Test Geometry (Paul) — a SOURCE node (0 inputs) that builds a ready-made test/showcase mesh (the 'Paul' asset) for prototyping. Builds a fresh /obj geo (fails on name collision). Data-only (no file surface).",
            params: vec![
                Param::req("name", Str, "Name for the new /obj geometry (must not exist)."),
                Param::opt("scale", Num { min: 1e-3, max: 1000.0 }, "Uniform scale (default 1)."),
            ],
        },
        ToolDef {
            name: "houdini_icon",
            category: "Model & geometry",
            description: "SideFX Labs Houdini Icon — a SOURCE node (0 inputs) that builds the Houdini logo as mesh geometry, optionally extruded. Builds a fresh /obj geo (fails on name collision). Data-only (no file surface).",
            params: vec![
                Param::req("name", Str, "Name for the new /obj geometry (must not exist)."),
                Param::opt("extrude", Bool, "Extrude the logo into a solid (default on)."),
                Param::opt("extrudedist", Num { min: 0.0, max: 100.0 }, "Extrusion distance (default 0.2)."),
            ],
        },
        ToolDef {
            name: "simple_retime",
            category: "Model & geometry",
            description: "SideFX Labs Simple Retime — retimes an animated input by a global speed multiplier (the per-frame retime Ramp stays at its HDA default). `input` (input 0) = the animated geometry. Data-only (no file surface).",
            params: vec![
                Param::req("input", NodePath, "Animated geometry SOP (input 0)."),
                Param::opt("name", Str, "Name for the node."),
                Param::opt("speedmultiplier", Num { min: 0.0, max: 1000.0 }, "Playback speed multiplier (default 1)."),
            ],
        },
    ]
}
