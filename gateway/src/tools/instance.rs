//! Instance & scatter.
//!
//! Python side: `handlers/instance.py`, `handlers/labs_worldbuild_scatter.py`,
//! `handlers/analysis.py`.

use super::schema::Kind::*;
use super::schema::{Param, ToolDef};

pub(super) fn tools() -> Vec<ToolDef> {
    vec![
        // ---- Instance / scatter ----
        ToolDef {
            name: "scatter_copy",
            category: "Instance & scatter",
            description: "One-shot scatter-and-instance: randomly scatter `count` points across a target surface and copy/instance a source shape onto every point (foliage, rocks, ice chunks, debris, greebles). Creates a new /obj geometry containing surface -> scatter -> copytopoints. target = an existing surface SOP path to scatter on (defaults to a 100x100 grid). source = a primitive keyword (box/sphere/tube/torus/grid/circle) or an existing node path to copy. density_attrib biases placement by a point float attribute (e.g. a heightfield mask / slope) so instances grow only where allowed. seed reshuffles the scatter. COST: count multiplies the source's polycount — keep count modest for heavy sources. For copying onto EXISTING points use copy_to_points; to only scatter points use scatter. Emits: copied/instanced geometry (a fresh /obj geo of surface→scatter→copytopoints); needs a scatter target surface + a source shape.",
            params: vec![
                Param::req("name", Str, "Name for the new /obj geometry."),
                Param::opt("count", Int { min: 1, max: 10_000_000 }, "Number of scatter points (each gets a copy of the source — cost multiplier)."),
                Param::opt("target", NodePath, "SOP path of the surface to scatter on (defaults to a grid)."),
                Param::opt("source", Str, "Primitive keyword (box/sphere/tube/torus/grid/circle) or SOP path to copy onto points."),
                Param::opt("scale", Num { min: 0.0, max: 10_000.0 }, "Uniform scale of each copied source shape."),
                Param::opt("density_attrib", Str, "Name of a point float attribute on the target that biases where points land (e.g. a heightfield mask / slope / occlusion) — mask-driven placement."),
                Param::opt("seed", Int { min: 0, max: 1_000_000 }, "Scatter random seed."),
            ],
        },

        // ---- instance ----
        ToolDef {
            name: "copy_to_points",
            category: "Instance & scatter",
            description: "Copy/instance the source SOP geometry onto every point of the target SOP (Copy to Points 2.0) — the core instancing op for foliage, rocks, debris, greebles, crowds. Each copy is transformed by the target point's TRANSFORM intrinsics: N/up orient the copy, pscale scales it, orient (quaternion) rotates it, v/pivot also apply — author those on the target points first (e.g. via attribute_randomize) to vary the copies. Non-transform attributes named in target_attribs (default Cd) are also carried from the target POINTS onto the copies for per-instance colour/variation (a target point attribute of that name must exist). source = geometry to copy (input0, auto-bridged across networks); target = points that receive copies (input1). pack = output lightweight packed primitives (far cheaper memory for large counts). id_attrib matches a variant/piece attribute on BOTH sides for multi-asset instancing. target_group/source_group restrict to a named group. COST: output prims = source prims x target points. To also scatter the points in one call use scatter_copy. Emits: copied geometry, or PACKED prims when pack=true; needs a source geo (input0) + a target POINT cloud (input1). (This is the SOP geometry copy/instancing — NOT a cop_* 2D-image copy.)",
            params: vec![
                Param::req("source", NodePath, "SOP node path of the geometry to copy/instance (input0)."),
                Param::req("target", NodePath, "SOP node path whose points receive copies (input1)."),
                Param::opt("pack", Bool, "Output packed primitives (much lighter memory for large instance counts)."),
                Param::opt("id_attrib", Str, "Variant/piece matching: one attribute name present on BOTH source and target. The source is split into pieces by this attribute, and each target point receives only the piece whose value equals the point's own value -- id-based multi-asset instancing (e.g. a `variant` attr picking among assembled assets). A cross-network source is auto-bridged."),
                Param::opt("target_group", Str, "Copy onto only this named point group / range on the target (subset placement)."),
                Param::opt("source_group", Str, "Use only this named primitive group of the source as the copy geometry."),
                Param::opt("target_attribs", Str, "Glob pattern of NON-transform target POINT attributes to carry onto the copies (default \"Cd\" for per-instance colour; e.g. \"Cd myattr\" or \"*\"). Pass \"\" to carry none. The named attribute must exist on the target points (N/up/pscale/orient are always applied as transforms regardless)."),
            ],
        },
        ToolDef {
            name: "scatter",
            category: "Instance & scatter",
            description: "Randomly scatter/distribute `count` points across the surface of the input geometry (Scatter 2.0) — the point set you then copy instances onto (with copy_to_points) or use as sample locations. count is the total point count. density_attrib biases where points land by a point float attribute (heightfield mask / occlusion / slope). relax_iterations spreads points to a near-even Poisson-disk spacing (removes clumping). seed reshuffles. Outputs points only (no copied geometry — use scatter_copy for scatter+instance in one step). Emits: POINTS only; needs a surface to scatter on. (This scatters points on SOP geometry — NOT a cop_* 2D-image scatter.)",
            params: vec![
                Param::req("input", NodePath, "SOP node path of the surface to scatter points on."),
                Param::opt("count", Int { min: 1, max: 10_000_000 }, "Total number of scatter points."),
                Param::opt("seed", Int { min: 0, max: 1_000_000 }, "Scatter seed."),
                Param::opt("density_attrib", Str, "Name of a point float attribute that biases where points land (e.g. a heightfield mask / occlusion / slope) -- procedural placement control."),
                Param::opt("density_scale", Num { min: 0.0, max: 1_000_000.0 }, "Global multiplier on scatter density."),
                Param::opt("relax_iterations", Int { min: 0, max: 100 }, "Relax iterations (enables relax)."),
                Param::opt("name", Str, "Name for the created node."),
            ],
        },
        ToolDef {
            name: "pack",
            category: "Instance & scatter",
            description: "Collapse the input geometry into packed primitives — a lightweight flat-memory reference to the geometry that is far cheaper to copy/instance and transform in bulk (each packed prim behaves like one point you can move/rotate/scale). pack_by_name makes one packed prim per unique `name` attribute value (per-piece packing for fractured/labelled geometry). viewportlod controls how packed prims draw in the viewport (full/points/box/centroid/hidden) — drop to box/points to keep a huge instance count interactive. Use unpack to expand back to raw geometry. Emits: PACKED primitives; needs any geometry input.",
            params: vec![
                Param::req("input", NodePath, "SOP node path to pack."),
                Param::opt("pack_by_name", Bool, "Make one packed primitive per unique `name` attribute value (per-piece packing)."),
                Param::opt("transfer_attributes", Str, "Attributes to transfer onto the packed prims."),
                Param::opt("viewportlod", Enum(&["full", "points", "box", "centroid", "hidden"]), "Viewport draw level for packed prims (box/points keep huge counts interactive)."),
                Param::opt("name", Str, "Name for the created node."),
            ],
        },
        ToolDef {
            name: "unpack",
            category: "Instance & scatter",
            description: "Expand packed primitives back into raw editable geometry (the inverse of pack) — needed before you can edit/deform the underlying points and polygons of packed instances. Emits: raw editable geometry (polygons/points); needs PACKED primitives as input.",
            params: vec![
                Param::req("input", NodePath, "SOP node path to unpack."),
                Param::opt("transfer_attributes", Str, "Attributes to transfer from the packed prims onto the unpacked geometry."),
                Param::opt("name", Str, "Name for the created node."),
            ],
        },
        ToolDef {
            name: "instance",
            category: "Instance & scatter",
            description: "Instance SOP: tag the input points so each one is expanded into an instanced copy of geometry at render/expand time — deferred point-instancing that stays cheap until rendered. instance_attrib names the string point attribute holding the SOP/geometry path to instance per point (heterogeneous instancing). pack outputs the expanded instances as packed prims. For an immediate (cooked, not deferred) copy onto points use copy_to_points instead. Emits: tagged POINTS (expanded to instances/packed prims at render time); needs a POINT input.",
            params: vec![
                Param::req("input", NodePath, "SOP node path of the points to instance onto."),
                Param::opt("pack", Bool, "Output the expanded instances as packed primitives."),
                Param::opt("instance_attrib", Str, "Name of the string point attribute holding the per-point geometry path to instance."),
                Param::opt("name", Str, "Name for the created node."),
            ],
        },
        ToolDef {
            name: "biome_scatter",
            category: "Instance & scatter",
            description: "Scatter vegetation / plants across input terrain via the Labs Biome Plant Scatter SOP — ecosystem/foliage dressing (grass, shrubs, trees) with density and spacing control. density multiplies the plant count; spacing sets the minimum gap between plants; seed reshuffles. Input should be a terrain/heightfield or ground surface. Emits: scattered plant POINTS/instances; needs a terrain/ground surface input.",
            params: vec![
                Param::req("input", NodePath, "SOP node path of the terrain/ground to scatter plants on."),
                Param::opt("density", Num { min: 0.0, max: 100.0 }, "Plant density multiplier."),
                Param::opt("seed", Int { min: 0, max: 1_000_000 }, "Scatter seed."),
                Param::opt("spacing", Num { min: 0.01, max: 100_000.0 }, "Minimum plant spacing."),
                Param::opt("name", Str, "Name for the created node."),
            ],
        },
        ToolDef {
            name: "point_replicate",
            category: "Instance & scatter",
            description: "Replicate/multiply each input point into `count` new jittered points spread inside a shape around it (Point Replicate SOP) — turns sparse points into a fuller cloud for spray/mist/dust emission or scatter-in-a-shape. count = replicas per input point; shape (box/sphere/cylinder/cone/grid/circle/line) + size set the spread volume; noise adds extra positional jitter; copy_attribs carries the source point's attributes (Cd, pscale, id...) onto its replicas, and attribstocopy names which. COST: output points = input points x count. Emits: POINTS (a denser replicated cloud); needs a source POINT input.",
            params: vec![
                Param::req("input", NodePath, "Source points to replicate from."),
                Param::opt("name", Str, "Name for the created node."),
                Param::opt("count", Int { min: 1, max: 100_000 }, "Replicas generated per input point (cost multiplier)."),
                Param::opt("shape", Enum(&["box", "sphere", "cylinder", "cone", "grid", "circle", "line"]), "Distribution shape the replicas spread inside."),
                Param::opt("size", Num { min: 0.0, max: 1_000_000.0 }, "Shape size (spread radius/extent)."),
                Param::opt("noise", Bool, "Add positional noise to the replicas."),
                Param::opt("seed", Int { min: 0, max: 10_000_000 }, "Random seed."),
                Param::opt("copy_attribs", Bool, "Copy source point attributes onto the replicas."),
                Param::opt("attribstocopy", Str, "Space-separated list of which source attributes to copy (default all; needs copy_attribs)."),
            ],
        },

        // ---- handlers/labs_worldbuild_scatter.py ----
        ToolDef {
            name: "instance_attributes",
            category: "Instance & scatter",
            description: "SideFX Labs Instance Attributes — writes the point attributes an instancer reads (the `instanceattrib` asset-path attribute + per-point pscale/scale/orient) onto the incoming points (`input`, input 0) so a downstream copy/instance can dress a scene. Randomize pscale (randpscale + pscalemin/max), non-uniform scale, and spin about an axis. Data-only: the asset-path variant list is left at HDA default (those are attribute VALUES, not files read here).",
            params: vec![
                Param::req("input", NodePath, "Point SOP to author instance attributes on (input 0)."),
                Param::opt("name", Str, "Name for the created node."),
                Param::opt("instanceattrib", Str, "Instance asset-path attribute name (default 'instancepath')."),
                Param::opt("valuetype", Enum(&["float", "string"]), "Instance attribute value type (default string)."),
                Param::opt("delinstanceattrib", Bool, "Delete the source instance attribute after use (default on)."),
                Param::opt("uniformscale", Num { min: 0.0, max: 1e6 }, "Uniform scale multiplier (default 1)."),
                Param::opt("scaletarget", Enum(&["pscale", "scale", "both"]), "Which scale attribute to write."),
                Param::opt("randpscale", Bool, "Randomize pscale between pscalemin/max (default on)."),
                Param::opt("pscalemin", Num { min: 0.0, max: 1e6 }, "Min random pscale (default 1)."),
                Param::opt("pscalemax", Num { min: 0.0, max: 1e6 }, "Max random pscale (default 1)."),
                Param::opt("randscale", Bool, "Randomize non-uniform scale [x,y,z]."),
                Param::opt("reorient", Enum(&["none", "swap_up_forward", "rotate_up_to_forward"]), "Reorient the instance basis."),
                Param::opt("spinamountmode", Enum(&["uniform", "random", "from_attribute"]), "How the spin amount is chosen."),
                Param::opt("spinaxis", Enum(&["x", "y", "z"]), "Spin axis (default z)."),
                Param::opt("spin_uniform", Num { min: -3600.0, max: 3600.0 }, "Uniform spin (deg)."),
                Param::opt("spin_min", Num { min: -3600.0, max: 3600.0 }, "Random spin min (deg)."),
                Param::opt("spin_max", Num { min: -3600.0, max: 3600.0 }, "Random spin max (deg, default 360)."),
                Param::opt("rand3drot", Bool, "Add random full 3D rotation."),
                Param::opt("rotmin", Num { min: -3600.0, max: 3600.0 }, "3D rotation min (deg)."),
                Param::opt("rotmax", Num { min: -3600.0, max: 3600.0 }, "3D rotation max (deg, default 360)."),
                Param::opt("seed", Num { min: -1e9, max: 1e9 }, "Asset random seed (default 1)."),
            ],
        },
        ToolDef {
            name: "physics_painter",
            category: "Instance & scatter",
            description: "SideFX Labs Physics Painter — scatters objects across the incoming surface (`input`, input 0) and settles them with a short Bullet solve so they rest naturally (rocks on a slope, props on a shelf). Object slots are populated interactively in the UI; this tool drives the GLOBAL physics: npts per stroke, gravity [x,y,z], substeps, scale range, ground plane, restitution/friction. Data-only: object references (objPrevSim / objObjPath#) are node paths (not files) left unset; substeps/npts are clamped (bounded solve cost).",
            params: vec![
                Param::req("input", NodePath, "Surface SOP to scatter/settle objects on (input 0)."),
                Param::opt("name", Str, "Name for the created node."),
                Param::opt("npts", Int { min: 1, max: 2000 }, "Objects per stroke (default 10)."),
                Param::opt("activate_all", Bool, "Activate all placed objects for the solve."),
                Param::opt("stroke_projtype", Enum(&["xy", "yz", "zx", "screen", "geometry"]), "Stroke projection type (default geometry)."),
                Param::opt("reprojection", Enum(&["none", "ray", "primuv"]), "Stroke reprojection onto the surface (default ray)."),
                Param::opt("samplemode", Enum(&["def", "point", "circle", "sphere"]), "Sampling mode along the stroke."),
                Param::opt("stroke_padding", Num { min: 0.0, max: 100.0 }, "Padding between placements (default 0.05)."),
                Param::opt("offset_dist", Num { min: -100.0, max: 100.0 }, "Offset distance above the surface."),
                Param::opt("scale_min", Num { min: 1e-3, max: 1000.0 }, "Min per-object scale (default 1)."),
                Param::opt("scale_max", Num { min: 1e-3, max: 1000.0 }, "Max per-object scale (default 1)."),
                Param::opt("gravity_x", Num { min: -1e5, max: 1e5 }, "Gravity X (default 0)."),
                Param::opt("gravity_y", Num { min: -1e5, max: 1e5 }, "Gravity Y (default -9.80665)."),
                Param::opt("gravity_z", Num { min: -1e5, max: 1e5 }, "Gravity Z (default 0)."),
                Param::opt("substeps", Int { min: 1, max: 100 }, "Bullet substeps (default 10)."),
                Param::opt("ground_plane", Bool, "Enable a ground plane at floor_height (default on)."),
                Param::opt("floor_height", Num { min: -1e6, max: 1e6 }, "Ground plane height (default 0)."),
                Param::opt("density", Num { min: 1e-3, max: 1e9 }, "Static-object density (default 1000)."),
                Param::opt("bounce", Num { min: 0.0, max: 10.0 }, "Restitution/bounce (default 0.5)."),
                Param::opt("friction", Num { min: 0.0, max: 10.0 }, "Friction (default 1)."),
            ],
        },

        // ---- handlers/analysis.py ----
        ToolDef {
            name: "tag_radial",
            category: "Instance & scatter",
            description: "Select/tag all points inside a sphere (center + radius) by writing i@tag = 1 on them — a spherical region selection for isolating or masking part of a point cloud. center = sphere center [x,y,z]. Server-authored VEX, no code input.",
            params: vec![
                Param::req("input", NodePath, "SOP node path of the point cloud."),
                Param::opt("center", NumVec { len: 3 }, "Sphere center [x,y,z]."),
                Param::opt("radius", Num { min: 0.000001, max: 1_000_000_000.0 }, "Sphere radius."),
                Param::opt("name", Str, "Name for the created node."),
            ],
        },
    ]
}
