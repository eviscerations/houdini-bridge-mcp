//! Cleanup & meshing.
//!
//! Python side: `handlers/mesh.py`, `handlers/labs_gameengine.py`, `handlers/labs_integration.py`,
//! `handlers/analysis.py`.

use super::schema::Kind::*;
use super::schema::{Param, ToolDef};

pub(super) fn tools() -> Vec<ToolDef> {
    vec![
        // ---- handlers/mesh.py ----
        ToolDef {
            name: "mesh_pointcloud",
            category: "Cleanup & meshing",
            description: "Turn a point cloud into a mesh (cloud → VDB → polygons) with optional reduction, color transfer, and export. Emits: a POLYGON mesh in a fresh /obj geo; needs a point-cloud input.",
            params: vec![
                Param::req("name", Str, "Name for the new /obj geometry."),
                Param::req("input", NodePath, "SOP node path of the source point cloud."),
                Param::opt("voxel_size", Num { min: 0.0001, max: 10_000.0 }, "VDB voxel size."),
                Param::opt("particle_scale", Num { min: 0.1, max: 100.0 }, "Particle radius scale."),
                Param::opt("adaptivity", Num { min: 0.0, max: 1.0 }, "Surface adaptivity."),
                Param::opt("reduce_percent", Num { min: 0.1, max: 100.0 }, "Optional polyreduce percentage."),
                Param::opt("transfer_color", Bool, "Transfer Cd from the cloud."),
                Param::opt("export_path", FsPath { write: true }, "Optional export path (confined to the working directory)."),
            ],
        },
        ToolDef {
            name: "quad_remesh",
            category: "Cleanup & meshing",
            description: "Field-aligned QUAD remesh (native quadremesh SOP — no Labs/3rd-party license): turn a triangulated / scan mesh into a clean all-quad mesh for subdivision or animation. resolution chooses how density is specified: quad_count (an absolute target_quads, the default), quad_area (target_area per quad), tolerance, or a relative/absolute scale. adaptivity (+curvature_weight) concentrates quads on curvature so silhouettes stay crisp with fewer quads; feature_boundaries aligns the quad flow to hard edges. decimation_level pre-decimates the input for speed on dense scans. Input: one closed-ish surface (works best manifold). Cost grows with target_quads — quad-remeshing is heavier than polyreduce; size the count to the delivery budget. Emits: an all-QUAD polygon mesh; needs a triangulated/closed-ish surface (best manifold — analytic primitives/curves misbehave, divide/convert first).",
            params: vec![
                Param::req("input", NodePath, "SOP node path to quad-remesh."),
                Param::opt("resolution", Enum(&["quad_count", "quad_area", "tolerance", "relative_scale", "absolute_scale"]), "How output density is specified (default quad_count)."),
                Param::opt("target_quads", Int { min: 4, max: 100_000_000 }, "Target output quad count (resolution=quad_count; default ~10000)."),
                Param::opt("target_area", Num { min: 0.0, max: 1.0 }, "Target area per quad (resolution=quad_area)."),
                Param::opt("adaptivity", Num { min: 0.0, max: 1.0 }, "Adaptivity weight — concentrate quads on curvature (enables adaptivity)."),
                Param::opt("curvature_weight", Num { min: 0.0, max: 10.0 }, "Local curvature influence on the guide field (node localcurvatureweight; default 1)."),
                Param::opt("decimation_level", Int { min: 1, max: 12 }, "Pre-decimate the input this many levels for speed (enables decimation; default 2)."),
                Param::opt("feature_boundaries", Bool, "Align quads to feature boundaries."),
                Param::opt("group", Str, "Restrict to this primitive group."),
                Param::opt("name", Str, "Name for the created node."),
            ],
        },
        ToolDef {
            name: "polydoctor",
            category: "Cleanup & meshing",
            description: "Diagnose and repair non-manifold / ill-formed polygons (PolyDoctor) — the pre-boolean / pre-VDB / pre-sim mesh sanitiser. Each defect class is handled ignore | mark | repair: repair_nonmanifold fixes non-manifold points (edges shared by >2 faces), repair_intersections fixes self-intersecting faces. repair_windings makes face windings consistent; delete_small_manifolds (+smallmanifoldsize) drops tiny disconnected manifold shells; max_passes caps the iterative repair loop. Input: one messy polygon mesh (scan output, boolean result). GOTCHA: use before boolean/vdb_from_polygons — those need manifold input. Emits: a repaired POLYGON mesh; needs a polygon mesh input.",
            params: vec![
                Param::req("input", NodePath, "SOP node path to repair."),
                Param::opt("repair_windings", Bool, "Fix polygon windings."),
                Param::opt("delete_small_manifolds", Bool, "Delete small disconnected manifold shells."),
                Param::opt("smallmanifoldsize", Int { min: 0, max: 1000 }, "Max prim count of a manifold shell to delete (with delete_small_manifolds)."),
                Param::opt("repair_nonmanifold", Enum(&["ignore", "mark", "repair"]), "Handling of non-manifold points (node nonmanifoldpt)."),
                Param::opt("repair_intersections", Enum(&["ignore", "mark", "repair"]), "Handling of self-intersecting faces (node intersect)."),
                Param::opt("max_passes", Int { min: 1, max: 100 }, "Max iterative repair passes (node maxpasses; default 50)."),
                Param::opt("name", Str, "Name for the created node."),
            ],
        },
        ToolDef {
            name: "polyfill",
            category: "Cleanup & meshing",
            description: "Fill boundary holes (LIDAR/scan dropouts, boolean gaps) with patch polygons (PolyFill). fillmode picks the patch topology: tris / trifan / quadfan / quads / gridquads (grid of quads, best for later subdivision) or none (just group the hole). smooth (+smooth_strength, up to 50) relaxes the new patch to blend with the surrounding surface; tangent_strength controls how strongly the patch follows the border tangents (0..2, default 0.4). patch_group tags the created patch polys for later selection. Input: one mesh with open boundary loops. Fills every boundary loop by default. Emits: polygons (the input mesh + new patch faces); needs a polygon mesh with OPEN boundary loops.",
            params: vec![
                Param::req("input", NodePath, "SOP node path to fill."),
                Param::opt("fillmode", Enum(&["none", "tris", "trifan", "quadfan", "quads", "gridquads"]), "Patch topology (gridquads = subdivision-friendly; none only groups the hole)."),
                Param::opt("smooth", Bool, "Smooth/relax the fill patch (default on)."),
                Param::opt("smooth_strength", Num { min: 0.0, max: 50.0 }, "Patch smoothing strength (node range 0..50, default 50)."),
                Param::opt("tangent_strength", Num { min: 0.0, max: 2.0 }, "How strongly the patch follows the border tangents (default 0.4)."),
                Param::opt("corner_offset", Int { min: -1000, max: 1000 }, "Rotate the Quadrilateral-Grid corner assignment (fillmode=gridquads) to align the quad routing across the hole."),
                Param::opt("patch_group", Str, "Primitive group name for the created patch polys (enables patchgrouptoggle)."),
                Param::opt("name", Str, "Name for the created node."),
            ],
        },
        ToolDef {
            name: "mesh_repair",
            category: "Cleanup & meshing",
            description: "SideFX Labs repair toolkit multiplexed by op. repair (Labs Repair): close holes + fix non-manifold geometry — fillmode chooses the hole-patch topology (tris..gridquads), iterations = repair passes. delete_small_parts: remove disconnected junk shells — mode perimeter|area, threshold is the relative size cut, extract_largest keeps only the single biggest piece (great for isolating a scanned object from noise). clean_seams: dissolve UV-island seam edges. fast_remesh (Labs Fast Remesh): GPU-style uniform retriangulation — target_polycount sets the output size, iterations = remesh passes. Input: one polygon mesh. Emits: a repaired/remeshed POLYGON mesh; needs a polygon mesh input.",
            params: vec![
                Param::req("input", NodePath, "SOP node path."),
                Param::opt("op", Enum(&["repair", "delete_small_parts", "clean_seams", "fast_remesh"]), "Repair op (default repair)."),
                Param::opt("fillmode", Enum(&["none", "tris", "trifan", "quadfan", "quads", "gridquads"]), "op=repair: hole-patch topology."),
                Param::opt("threshold", Num { min: 0.0, max: 1_000_000_000.0 }, "op=delete_small_parts: relative size cut (node range ~0..10)."),
                Param::opt("mode", Enum(&["perimeter", "area"]), "op=delete_small_parts: measure pieces by perimeter or area."),
                Param::opt("extract_largest", Bool, "op=delete_small_parts: keep only the single largest piece."),
                Param::opt("target_polycount", Int { min: 0, max: 2_000_000 }, "op=fast_remesh: target output polygon count (node default 50000)."),
                Param::opt("iterations", Int { min: 0, max: 50 }, "Iterations (op=repair/fast_remesh; node soft-max ~100/10)."),
                Param::opt("name", Str, "Name for the created node."),
            ],
        },
        ToolDef {
            name: "clean",
            category: "Cleanup & meshing",
            description: "Clean SOP — parametric cleanup of dirty/scan geometry (the toggle-driven complement to polydoctor/mesh_repair). Only supplied toggles change: consolidate (+distance) fuses near-coincident points; remove_degenerate (+degenerate_tol) drops zero-area/length prims; delete_unused_points; fix_overlap (+delete_overlap); orient makes winding consistent; delete_nans; make_manifold; delete_small (+min_prims) removes tiny disconnected pieces. Emits: a cleaned POLYGON mesh (class preserved); needs a polygon mesh input.",
            params: vec![
                Param::req("input", NodePath, "SOP node path."),
                Param::opt("consolidate", Bool, "Fuse near-coincident points."),
                Param::opt("distance", Num { min: 0.0, max: 1_000_000.0 }, "Consolidate distance."),
                Param::opt("remove_degenerate", Bool, "Remove zero-area/zero-length prims."),
                Param::opt("degenerate_tol", Num { min: 0.0, max: 1_000_000.0 }, "Degenerate tolerance."),
                Param::opt("delete_unused_points", Bool, "Delete unused points."),
                Param::opt("fix_overlap", Bool, "Fix overlapping prims."),
                Param::opt("delete_overlap", Bool, "Delete overlapping prims (with fix_overlap)."),
                Param::opt("orient", Bool, "Make winding consistent."),
                Param::opt("reverse_winding", Bool, "Reverse winding."),
                Param::opt("delete_nans", Bool, "Delete NaN/inf points."),
                Param::opt("make_manifold", Bool, "Make manifold."),
                Param::opt("delete_small", Bool, "Delete small disconnected pieces."),
                Param::opt("min_prims", Int { min: 1, max: 1_000_000 }, "Min prims per kept piece (delete_small)."),
                Param::opt("name", Str, "Name for the created node."),
            ],
        },

        // ---- SideFX Labs: Game-Engine + Real-Time + FX ----
        // ---- SideFX Labs Game Engine (SOP prep + WIRE-ONLY exporters) ----
        ToolDef {
            name: "gameres",
            category: "Cleanup & meshing",
            description: "SideFX Labs GameRes — reduce a high-res mesh (`input`, input 0) to a game-resolution LOD via polyreduce / Instant Meshes / voxel-remesh; the cooked SOP output IS the reduced mesh. finalcount targets the poly budget; use_instantmeshes swaps to quad-remesh; enable_voxelization+resolution do a voxel rebuild. Data-only: the embedded map bake is WIRE-ONLY (execute never pressed), the FBX low/high side-exports are FORCED OFF, and sOutputFile (bake dir) is confined to the working dir.",
            params: vec![
                Param::req("input", NodePath, "High-res mesh SOP to reduce (input 0)."),
                Param::opt("name", Str, "Name for the created node."),
                Param::opt("finalcount", Int { min: 1, max: 5_000_000 }, "Target polygon count for the LOD."),
                Param::opt("use_instantmeshes", Bool, "Use Instant Meshes quad-remesh instead of polyreduce."),
                Param::opt("reducepassedtarget", Bool, "Keep reducing past the target if needed."),
                Param::opt("qualitytolerance", Num { min: 0.0, max: 1.0 }, "Reduction quality tolerance (0..1)."),
                Param::opt("originalpoints", Bool, "Snap reduced points back onto the original surface."),
                Param::opt("preservequads", Bool, "Preserve quad topology where possible."),
                Param::opt("equalizelengths", Num { min: 0.0, max: 1.0 }, "Edge-length equalization (0..1)."),
                Param::opt("method", Enum(&["0", "1", "3", "4"]), "Remesh method (ordered menu token)."),
                Param::opt("enable_voxelization", Bool, "Rebuild the mesh via voxelization."),
                Param::opt("resolution", Num { min: 1e-3, max: 4096.0 }, "Voxel resolution (voxelize mode)."),
                Param::opt("adaptivity", Num { min: 0.0, max: 1.0 }, "Voxel-remesh adaptivity (0..1)."),
                Param::opt("dilate_erode", Num { min: -100.0, max: 100.0 }, "Voxel dilate(+)/erode(-)."),
                Param::opt("project", Bool, "Project the remeshed surface back onto the input."),
                Param::opt("post_smooth", Int { min: 0, max: 100 }, "Post-remesh smoothing iterations."),
                Param::opt("sharpen_features", Bool, "Preserve/sharpen hard feature edges."),
                Param::opt("edge_tolerance", Num { min: 0.0, max: 180.0 }, "Feature-edge angle tolerance (deg)."),
                Param::opt("num_points", Int { min: 1, max: 5_000_000 }, "Target point count (instant-meshes)."),
                Param::opt("sOutputFile", Str, "Map-bake output dir (confined to the working dir; bake NEVER auto-fired)."),
            ],
        },

        // ---- SideFX Labs / Integration (DCC-interop) ----
        ToolDef {
            name: "instant_meshes",
            category: "Cleanup & meshing",
            description: "SideFX Labs Instant Meshes — field-aligned quad/tri REMESH of the input mesh via the compiled Instant Meshes core (no external executable is launched; data-only cook). Optional `guide` (input 1) supplies an orientation/feature stream. `v_count` is the target vertex budget, hard-clamped. Data-only (no file/code surface).",
            params: vec![
                Param::req("input", NodePath, "Mesh to remesh (input 0)."),
                Param::opt("guide", NodePath, "Optional orientation/feature stream wired to input 1."),
                Param::opt("v_count", Int { min: 4, max: 2_000_000 }, "Target vertex budget — polycount lever, hard-clamped (default 1000)."),
                Param::opt("cr_angle", Num { min: 0.0, max: 180.0 }, "Crease angle in degrees (default 30)."),
                Param::opt("num_smooth_iter", Int { min: 0, max: 100 }, "Field smoothing iterations (default 5)."),
                Param::opt("traceLines", Bool, "Trace the orientation-field streamlines."),
                Param::opt("deterministic", Bool, "Deterministic solve for reproducible output (default on)."),
            ],
        },

        // ---- analysis ----
        ToolDef {
            name: "point_normals",
            category: "Cleanup & meshing",
            description: "Estimate a per-point surface normal for a raw point cloud (LIDAR/photogrammetry scan) by plane-fitting each point's neighbourhood (covariance / PCA) — needed before meshing (Poisson/VDB) or wall-vs-floor segmentation, since scans have no normals. radius_m = neighbourhood search radius (metres); maxpts caps neighbours per point (cost). Writes v@N (normal) and f@planar (local flatness 0..1). Server-authored VEX, no code input.",
            params: vec![
                Param::req("input", NodePath, "SOP node path of the point cloud."),
                Param::opt("radius_m", Num { min: 0.0001, max: 1_000_000.0 }, "Neighbourhood search radius in metres."),
                Param::opt("maxpts", Int { min: 3, max: 256 }, "Max neighbours per point (cost cap)."),
                Param::opt("name", Str, "Name for the created node."),
            ],
        },
        ToolDef {
            name: "segment_planar",
            category: "Cleanup & meshing",
            description: "Classify/segment point-cloud points as vertical WALL vs horizontal FLOOR/CEILING from their normal v@N (run point_normals first) — building/interior scan structure extraction. kwall/coshoriz are the |N.y| thresholds (near 0 = wall, near 1 = horizontal). Writes i@wall and i@horiz group flags. Server-authored VEX, no code input.",
            params: vec![
                Param::req("input", NodePath, "SOP node path with a v@N normal attribute."),
                Param::opt("kwall", Num { min: 0.0, max: 1.0 }, "|N.y| below this = wall (vertical)."),
                Param::opt("coshoriz", Num { min: 0.0, max: 1.0 }, "|N.y| above this = horizontal (floor/ceiling)."),
                Param::opt("name", Str, "Name for the created node."),
            ],
        },
        ToolDef {
            name: "despeckle",
            category: "Cleanup & meshing",
            description: "Denoise a point cloud by deleting isolated outlier/stray points that have fewer than min_nbrs neighbours within radius — removes scanner noise/speckle/flyers before meshing. radius = neighbour search distance; min_nbrs = keep threshold. Server-authored VEX, no code input.",
            params: vec![
                Param::req("input", NodePath, "SOP node path of the point cloud."),
                Param::opt("radius", Num { min: 0.0001, max: 1_000_000.0 }, "Neighbour search radius."),
                Param::opt("min_nbrs", Int { min: 1, max: 256 }, "Minimum neighbour count to keep a point (below = deleted as noise)."),
                Param::opt("name", Str, "Name for the created node."),
            ],
        },
        ToolDef {
            name: "level",
            category: "Cleanup & meshing",
            description: "Gravity-align / straighten a tilted point cloud or scan so the ground is flat and horizontal: RANSAC-fit the dominant ground plane, PCA-refine its normal, and rotate the whole cloud so that normal points to +Y (up), via a level xform appended after the input. threshold = RANSAC inlier distance. For drone/LIDAR scans captured at an angle. Returns the fitted ground normal + inlier fraction.",
            params: vec![
                Param::req("input", NodePath, "SOP node path of the cloud to level."),
                Param::opt("threshold", Num { min: 0.0001, max: 1_000_000.0 }, "RANSAC ground-plane inlier distance threshold."),
            ],
        },
    ]
}
