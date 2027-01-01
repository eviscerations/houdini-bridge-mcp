//! Editing and varying materials, and the light tools.
//!
//! Python side: `handlers/usd_author2.py`.

use super::super::schema::Kind::*;
use super::super::schema::{Param, ToolDef};

pub(super) fn tools() -> Vec<ToolDef> {
    vec![
        // ==================================================================================================
        // Solaris / LOP / USD authoring lane (materials, lights, variants/props/
        // layer editing, shot/editorial). 27 endpoints. Category MUST match the existing usd_* lane:
        // "Solaris / LOP / USD". Each param set matches houdini_executor/handlers/usd_author2.py EXACTLY
        // (mcp keys, kinds, ranges, enum tokens).
        // Range policy: probe slider-ranges widened to practical bounds for positional/size/scale/intensity;
        // every enum token set + default preserved. Index-menus with numeric tokens
        // ("0"/"1"/..) are exposed as Int (they store an index); real-token menus (m/ms) -> Enum.
        // Vector kinds: fv -> NumVec{len:3}. NO file/texture/HDRI/IES/card-texture/save/layer-file/image/
        // icon/resolver/script/callback/snippet params anywhere.
        // ==================================================================================================

        // ── MATERIALS ──────────────────────────────────────────────────────────────────────────────────────
        ToolDef {
            name: "usd_edit_material",
            category: "Solaris / LOP / USD",
            description: "Open a USD material for editing / basing a new material on it (editmaterial LOP).",
            params: vec![
                Param::opt("matpath", Str, "Material prim to edit."),
                Param::opt("basematpath", Str, "Base material prim to reference."),
                Param::opt("usebasemat", Bool, "Base the edit on basematpath."),
                Param::opt("referencerendervars", Bool, "Reference the material's render vars."),
                Param::opt("input", NodePath, "An existing LOP to layer onto (optional)."),
                Param::opt("name", Str, "Node name."),
            ],
        },
        ToolDef {
            name: "usd_edit_material_properties",
            category: "Solaris / LOP / USD",
            description: "Author/edit properties on a material prim (editmaterialproperties LOP).",
            params: vec![
                Param::opt("primpattern", Str, "Target material prim(s)."),
                Param::opt("primpath", Str, "New material prim path."),
                Param::opt("primkind", Str, "USD kind metadata."),
                Param::opt("reftype", Enum(&["none", "reference", "inherit", "specialize", "reffile", "createclass"]), "Composition arc type."),
                Param::opt("primtype", Enum(&["", "UsdShadeMaterial", "UsdShadeShader", "UsdShadeNodeGraph"]), "Material prim type."),
                Param::opt("refparentmat", Bool, "Reference the parent material."),
                Param::opt("instanceable", Bool, "Mark the prim instanceable."),
                Param::opt("classancestor", Str, "Class ancestor prim path."),
                Param::opt("classprimpath", Str, "Class prim path."),
                Param::opt("parentprimtype", Str, "Parent prim type."),
                Param::opt("input", NodePath, "An existing LOP to layer onto (optional)."),
                Param::opt("name", Str, "Node name."),
            ],
        },
        ToolDef {
            name: "usd_material_variation",
            category: "Solaris / LOP / USD",
            description: "Vary a bound material's shader parameters across prims (materialvariation LOP).",
            params: vec![
                Param::req("input", NodePath, "Input Stage (required)."),
                Param::opt("primitivetype", Int { min: 0, max: 1 }, "Primitive type mode."),
                Param::opt("importtime", Num { min: 0.0, max: 1000000.0 }, "Import time."),
                Param::opt("enable", Bool, "Enable the first variation row."),
                Param::opt("matchbyid", Bool, "Match instances by id."),
                Param::opt("bool", Bool, "First variation bool value."),
                Param::opt("int", Int { min: -1000000, max: 1000000 }, "First variation int value."),
                Param::opt("float", Num { min: -1000000000.0, max: 1000000000.0 }, "First variation float value."),
                Param::opt("name", Str, "Node name."),
            ],
        },
        ToolDef {
            name: "usd_unassign_material",
            category: "Solaris / LOP / USD",
            description: "Remove material bindings from matched prims (unassignmaterial LOP).",
            params: vec![
                Param::opt("primpattern", Str, "Target prims."),
                Param::opt("action", Enum(&["all", "n"]), "Unbind all, or the first N."),
                Param::opt("enable", Bool, "Enable the first row."),
                Param::opt("nummat", Int { min: 0, max: 1000 }, "Number of bindings to drop."),
                Param::opt("bindpurpose", Str, "Bind-purpose token to clear."),
                Param::opt("input", NodePath, "An existing LOP to layer onto (optional)."),
                Param::opt("name", Str, "Node name."),
            ],
        },
        ToolDef {
            name: "usd_vary_material_assignment",
            category: "Solaris / LOP / USD",
            description: "Randomly/spatially vary which material is bound across prims (varymaterialassignment LOP).",
            params: vec![
                Param::req("input", NodePath, "Input Stage (required)."),
                Param::opt("bindpurpose", Enum(&["", "full", "preview"]), "Bind purpose."),
                Param::opt("bindstrength", Enum(&["fallbackStrength", "strongerThanDescendants", "weakerThanDescendants"]), "Binding strength."),
                Param::opt("bindmethod", Int { min: 0, max: 1 }, "Binding method."),
                Param::opt("method", Int { min: 0, max: 2 }, "Variation method."),
                Param::opt("spatial_method", Enum(&["byframe", "bytime"]), "Spatial sampling method."),
                Param::opt("bindcollectionexpand", Bool, "Expand bind collection."),
                Param::opt("random_seed", Num { min: 0.0, max: 1000000.0 }, "Random seed."),
                Param::opt("spatial_frame", Num { min: -1000000.0, max: 1000000.0 }, "Spatial frame."),
                Param::opt("integerframes", Bool, "Snap to integer frames."),
                Param::opt("time", Num { min: -1000000.0, max: 1000000.0 }, "Sample time."),
                Param::opt("spatial_cellfreq", NumVec { len: 3 }, "Cell frequency [x,y,z]."),
                Param::opt("spatial_celloffset", NumVec { len: 3 }, "Cell offset [x,y,z]."),
                Param::opt("spatial_celljitter", NumVec { len: 3 }, "Cell jitter [x,y,z]."),
                Param::opt("spatial_noisefreq", NumVec { len: 3 }, "Noise frequency [x,y,z]."),
                Param::opt("spatial_noiseamp", Num { min: 0.0, max: 10000.0 }, "Noise amplitude."),
                Param::opt("name", Str, "Node name."),
            ],
        },

        // ── LIGHTS (generators) ──────────────────────────────────────────────────────────────────────────
        ToolDef {
            name: "usd_light_distant",
            category: "Solaris / LOP / USD",
            description: "Create a UsdLux DistantLight (sun) on the stage (distantlight::2.0 LOP).",
            params: vec![
                Param::opt("primpath", Str, "Light prim path."),
                Param::opt("intensity", Num { min: 0.0, max: 1000000.0 }, "Light intensity."),
                Param::opt("exposure", Num { min: -20.0, max: 20.0 }, "Exposure (stops)."),
                Param::opt("color", NumVec { len: 3 }, "Light color [r,g,b]."),
                Param::opt("angle", Num { min: 0.0, max: 360.0 }, "Angular diameter (deg) for soft shadows."),
                Param::opt("diffuse", Num { min: 0.0, max: 10000.0 }, "Diffuse contribution."),
                Param::opt("specular", Num { min: 0.0, max: 10000.0 }, "Specular contribution."),
                Param::opt("normalize", Bool, "Normalize power by area."),
                Param::opt("enable_temperature", Bool, "Enable color temperature."),
                Param::opt("temperature", Num { min: 500.0, max: 100000.0 }, "Color temperature (Kelvin)."),
                Param::opt("shadow_enable", Bool, "Enable shadows."),
                Param::opt("shadow_color", NumVec { len: 3 }, "Shadow color [r,g,b]."),
                Param::opt("distance", Num { min: 0.0, max: 1000000000.0 }, "Billboard distance."),
                Param::opt("input", NodePath, "An existing LOP to layer onto (optional)."),
                Param::opt("name", Str, "Node name."),
            ],
        },
        ToolDef {
            name: "usd_light_portal",
            category: "Solaris / LOP / USD",
            description: "Create a UsdLux PortalLight (dome-light portal) on the stage (portallight LOP).",
            params: vec![
                Param::opt("primpath", Str, "Light prim path."),
                Param::opt("t", NumVec { len: 3 }, "Translate [x,y,z]."),
                Param::opt("r", NumVec { len: 3 }, "Rotate [x,y,z] (deg)."),
                Param::opt("s", NumVec { len: 3 }, "Scale [x,y,z]."),
                Param::opt("shear", NumVec { len: 3 }, "Shear [xy,xz,yz]."),
                Param::opt("scale", Num { min: 0.0, max: 10000.0 }, "Uniform scale."),
                Param::opt("p", NumVec { len: 3 }, "Pivot translate [x,y,z]."),
                Param::opt("pr", NumVec { len: 3 }, "Pivot rotate [x,y,z]."),
                Param::opt("input", NodePath, "An existing LOP to layer onto (optional)."),
                Param::opt("name", Str, "Node name."),
            ],
        },
        ToolDef {
            name: "usd_light_geometry",
            category: "Solaris / LOP / USD",
            description: "Turn matched geometry into an emissive area light (geometrylight LOP).",
            params: vec![
                Param::opt("primpattern", Str, "Geometry prim(s) to light-ify."),
                Param::opt("apischema", Enum(&["LightAPI", "MeshLightAPI", "VolumeLightAPI"]), "Light API schema."),
                Param::opt("lightAPI_materialSyncMode", Enum(&["materialGlowTintsLight", "independent", "noMaterialResponse"]), "LightAPI material sync mode."),
                Param::opt("meshlightAPI_materialSyncMode", Enum(&["materialGlowTintsLight", "independent", "noMaterialResponse"]), "MeshLightAPI material sync mode."),
                Param::opt("volumelightAPI_materialSyncMode", Enum(&["materialGlowTintsLight", "independent", "noMaterialResponse"]), "VolumeLightAPI material sync mode."),
                Param::opt("intensity", Num { min: 0.0, max: 1000000.0 }, "Light intensity."),
                Param::opt("exposure", Num { min: -20.0, max: 20.0 }, "Exposure (stops)."),
                Param::opt("color", NumVec { len: 3 }, "Light color [r,g,b]."),
                Param::opt("enable_temperature", Bool, "Enable color temperature."),
                Param::opt("temperature", Num { min: 500.0, max: 100000.0 }, "Color temperature (Kelvin)."),
                Param::opt("normalize", Bool, "Normalize power by area."),
                Param::opt("diffuse", Num { min: 0.0, max: 10000.0 }, "Diffuse contribution."),
                Param::opt("specular", Num { min: 0.0, max: 10000.0 }, "Specular contribution."),
                Param::opt("input", NodePath, "An existing LOP to layer onto (optional)."),
                Param::opt("name", Str, "Node name."),
            ],
        },
        ToolDef {
            name: "usd_light_mixer",
            category: "Solaris / LOP / USD",
            description: "Group and transform lights via light collections for look-dev (lightmixer LOP).",
            params: vec![
                Param::opt("primpattern", Str, "Lights to mix."),
                Param::opt("xOrd", Enum(&["srt", "str", "rst", "rts", "tsr", "trs"]), "Transform order."),
                Param::opt("rOrd", Enum(&["xyz", "xzy", "yxz", "yzx", "zxy", "zyx"]), "Rotation order."),
                Param::opt("localxform", Bool, "Apply the transform in local space."),
                Param::opt("t", NumVec { len: 3 }, "Translate [x,y,z]."),
                Param::opt("r", NumVec { len: 3 }, "Rotate [x,y,z] (deg)."),
                Param::opt("s", NumVec { len: 3 }, "Scale [x,y,z]."),
                Param::opt("shear", NumVec { len: 3 }, "Shear [xy,xz,yz]."),
                Param::opt("scale", Num { min: 0.0, max: 10000.0 }, "Uniform scale."),
                Param::opt("p", NumVec { len: 3 }, "Pivot translate [x,y,z]."),
                Param::opt("pr", NumVec { len: 3 }, "Pivot rotate [x,y,z]."),
                Param::opt("collection_prim", Str, "First collection prim path."),
                Param::opt("collection_name", Str, "First collection name."),
                Param::opt("collection_includes", Str, "First collection include pattern."),
                Param::opt("collection_excludes", Str, "First collection exclude pattern."),
                Param::opt("input", NodePath, "An existing LOP to layer onto (optional)."),
                Param::opt("name", Str, "Node name."),
            ],
        },
        ToolDef {
            name: "usd_shadow_catcher",
            category: "Solaris / LOP / USD",
            description: "Turn matched prims into shadow-catcher surfaces for compositing (shadowcatcher LOP).",
            params: vec![
                Param::opt("primpattern", Str, "Prims to catch shadows on."),
                Param::opt("blocklights", Bool, "Block lights behind the catcher."),
                Param::opt("replacematerial", Bool, "Replace the prim's material."),
                Param::opt("matpath", Str, "Shadow-catcher Material prim path."),
                Param::opt("input", NodePath, "An existing LOP to layer onto (optional)."),
                Param::opt("name", Str, "Node name."),
            ],
        },
        ToolDef {
            name: "usd_light_filter_library",
            category: "Solaris / LOP / USD",
            description: "Author a library of light-filter prims and assign them to lights (lightfilterlibrary LOP).",
            params: vec![
                Param::opt("allowparmanim", Bool, "Allow parameter animation."),
                Param::opt("parentprimtype", Str, "Parent prim type."),
                Param::opt("filterpathprefix", Str, "Light-filter prim-path prefix."),
                Param::opt("containerpath", Str, "Container prim path."),
                Param::opt("enable", Bool, "Enable the first filter row."),
                Param::opt("assign", Bool, "Assign the first filter to a light."),
                Param::opt("filterpath", Str, "First filter prim path."),
                Param::opt("lightpath", Str, "Light prim path to assign the filter to."),
                Param::opt("input", NodePath, "An existing LOP to layer onto (optional)."),
                Param::opt("name", Str, "Node name."),
            ],
        },
    ]
}
