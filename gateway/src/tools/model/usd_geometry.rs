//! Moving geometry between SOPs and USD, and setting up USD prims from SOPs.
//!
//! Python side: `handlers/tet_topo_usd_w10.py`.

use super::super::schema::Kind::*;
use super::super::schema::{Param, ToolDef};

pub(super) fn tools() -> Vec<ToolDef> {
    vec![
        ToolDef {
            name: "usd_configure_sop",
            category: "Model & geometry",
            description: "Configure how SOP geometry will be authored to USD — set stage-wide import options as USD metadata on the geometry (the SOP-context `usdconfigure`; a pure operator, NO file write). Pairs with usd_export_sop / the USD ROP downstream — it stamps the config, it does not write a file. `input` is input 0 (optional).",
            params: vec![
                Param::opt("input", NodePath, "SOP geometry to stamp with USD config (input 0)."),
                Param::opt("import_group", Str, "Group to restrict scope."),
                Param::opt("group_type", Enum(&["primitive", "point"]), "Import group type."),
                Param::opt("path_prefix", Str, "USD scenegraph path prefix."),
                Param::opt("kind_authoring", Enum(&["none", "component", "nestedgroup", "nestedassembly"]), "Author USD kinds."),
                Param::opt("topology", Enum(&["animated", "static", "none"]), "How mesh topology is time-sampled."),
                Param::opt("set_default_prim", Bool, "Mark a default primitive."),
                Param::opt("sample_frame", Num { min: -1000000.0, max: 1000000.0 }, "Frame to sample."),
                Param::opt("name", Str, "Name for the created node."),
            ],
        },
        ToolDef {
            name: "usd_configure_geometry",
            category: "Model & geometry",
            description: "Author per-primitive USD geometry metadata on SOP geometry (the SOP-context `usdconfiguregeometry`; a pure operator, NO file write). `input` is input 0 (optional). Stamps the USD prim config the export will honour.",
            params: vec![
                Param::opt("input", NodePath, "SOP geometry to configure (input 0)."),
                Param::opt("group", Str, "Group to restrict the prims."),
                Param::opt("prim_name", Str, "USD leaf primitive name."),
                Param::opt("prim_path", Str, "USD scenegraph path."),
                Param::opt("subdivision_scheme", Enum(&["none", "catmullClark", "loop", "bilinear"]), "Tag meshes as subdivision surfaces."),
                Param::opt("visibility", Enum(&["inherit", "invisible"]), "USD visibility."),
                Param::opt("purpose", Str, "USD purpose token."),
                Param::opt("active", Bool, "USD prim active flag."),
                Param::opt("name", Str, "Name for the created node."),
            ],
        },
        ToolDef {
            name: "usd_configure_prims_from_points",
            category: "Model & geometry",
            description: "Author USD prim attributes from POINTS — turn points into configured USD prims (spheres, lights, xforms…) with per-prim metadata (the SOP-context `usdconfigureprimsfrompoints`; a pure operator, NO file write). `input` (points) is input 0 (optional). Great for scattering configured USD prims (e.g. an instancer feed) from a point cloud.",
            params: vec![
                Param::opt("input", NodePath, "SOP points to configure (input 0)."),
                Param::opt("group", Str, "Point group to restrict."),
                Param::opt("prim_type", Str, "USD prim type token (e.g. Sphere, Cube, DistantLight)."),
                Param::opt("prim_path", Str, "USD scenegraph path."),
                Param::opt("prim_name", Str, "USD leaf primitive name."),
                Param::opt("color", NumVec { len: 3 }, "displayColor [r, g, b]."),
                Param::opt("radius", Num { min: 0.0, max: 1000000.0 }, "Prim radius."),
                Param::opt("size", Num { min: 0.0, max: 1000000.0 }, "Prim size."),
                Param::opt("visibility", Enum(&["inherit", "invisible"]), "USD visibility."),
                Param::opt("purpose", Str, "USD purpose token."),
                Param::opt("kind", Str, "USD kind token."),
                Param::opt("name", Str, "Name for the created node."),
            ],
        },
        ToolDef {
            name: "unpack_usd",
            category: "Model & geometry",
            description: "Unpack packed-USD primitives into native Houdini geometry (unpackusd) — turn the lightweight packed prims from usd_import_sop (unpack=false) into editable polygons/points. `input` (packed USD prims) is input 0.",
            params: vec![
                Param::req("input", NodePath, "Packed-USD primitives to unpack (input 0)."),
                Param::opt("group", Str, "Group to restrict which prims to unpack."),
                Param::opt("output", Enum(&["packedprims", "polygons"]), "Result primitive type."),
                Param::opt("traversal", Enum(&["std:components", "std:boundables", "std:groups", "none"]), "How deep to descend."),
                Param::opt("delete_original", Bool, "Drop the source packed prims."),
                Param::opt("limit_iterations", Bool, "Cap recursion depth."),
                Param::opt("iterations", Int { min: 0, max: 100_000 }, "Recursion depth when limited."),
                Param::opt("pivot", Enum(&["origin", "centroid"]), "Pivot location."),
                Param::opt("add_path_attrib", Bool, "Write the source USD path attribute."),
                Param::opt("path_attrib", Str, "Path attribute name."),
                Param::opt("add_name_attrib", Bool, "Write the source USD name attribute."),
                Param::opt("name_attrib", Str, "Name attribute name."),
                Param::opt("transfer_attributes", Str, "USD attributes to carry down onto the geometry."),
                Param::opt("import_primvars", Str, "USD primvars to import."),
                Param::opt("name", Str, "Name for the created node."),
            ],
        },
    ]
}
