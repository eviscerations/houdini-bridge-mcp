//! SideFX Labs algorithms: fractals, Wang tiles, wave function collapse, connectivity.
//!
//! Python side: `handlers/labs_geo_algo.py`.

use super::super::schema::Kind::*;
use super::super::schema::{Param, ToolDef};

pub(super) fn tools() -> Vec<ToolDef> {
    vec![
        // ---- SideFX Labs: Geometry/Algorithmic + Partition + Volume ----
        ToolDef {
            name: "chaotic_shapes",
            category: "Model & geometry",
            description: "SideFX Labs Chaotic Shapes — a fresh /obj geo holding a point cloud traced from a chaotic (strange-attractor) system. The four coefficients `a`/`b`/`c`/`d` shape the attractor; `pointcount` is how many points to trace (COST — hard-clamped to <=2,000,000). `computedensity` estimates a local point density (with `searchdistance`/`maxpts`) for downstream coloring/scaling. Fails on name collision. Data-only (no file surface).",
            params: vec![
                Param::req("name", Str, "Name for the new /obj geometry (must not exist)."),
                Param::opt("a", Num { min: -1e4, max: 1e4 }, "Attractor coefficient a."),
                Param::opt("b", Num { min: -1e4, max: 1e4 }, "Attractor coefficient b."),
                Param::opt("c", Num { min: -1e4, max: 1e4 }, "Attractor coefficient c."),
                Param::opt("d", Num { min: -1e4, max: 1e4 }, "Attractor coefficient d."),
                Param::opt("pointcount", Int { min: 1, max: 2_000_000 }, "Points to trace (COST; default 250000)."),
                Param::opt("computedensity", Bool, "Estimate local point density for coloring/scaling."),
                Param::opt("searchdistance", Num { min: 1e-5, max: 1e4 }, "Density neighbour-search radius."),
                Param::opt("maxpts", Int { min: 1, max: 10000 }, "Max neighbours per density query."),
            ],
        },
        ToolDef {
            name: "mandelbulb_generator",
            category: "Model & geometry",
            description: "SideFX Labs Mandelbulb Generator — a fresh /obj geo holding a 3D Mandelbulb fractal. `voxelsize` is the sampling resolution (COST — smaller explodes memory/time; hard floor 0.005), `power`/`nvalue`/`iteration`/`phase` shape the fractal, `maxiter` is the escape-iteration cap (clamped <=200). `convertto` (ordered-menu index 0..3) picks the output representation; `npts` caps the emitted point budget (clamped <=2,000,000). `useocl` toggles the OpenCL evaluator (leave on where a GPU/OpenCL device is available). Fails on name collision. Data-only (no file surface).",
            params: vec![
                Param::req("name", Str, "Name for the new /obj geometry (must not exist)."),
                Param::opt("voxelsize", Num { min: 0.005, max: 10.0 }, "Sampling resolution (COST; default 0.01)."),
                Param::opt("useocl", Bool, "Use the OpenCL evaluator (default on)."),
                Param::opt("nvalue", Num { min: 0.0, max: 64.0 }, "Fractal n value (default 8)."),
                Param::opt("iteration", Num { min: 0.0, max: 1000.0 }, "Iteration parameter."),
                Param::opt("maxiter", Int { min: 1, max: 200 }, "Escape-iteration cap (COST; default 35)."),
                Param::opt("phase", Num { min: -1e4, max: 1e4 }, "Phase offset."),
                Param::opt("power", Num { min: 0.0, max: 64.0 }, "Fractal power (default 1)."),
                Param::opt("convertto", Int { min: 0, max: 3 }, "Output representation (ordered-menu index 0..3)."),
                Param::opt("npts", Int { min: 1, max: 2_000_000 }, "Emitted point budget (COST; default 100000)."),
                Param::opt("addcolor", Bool, "Add a color attribute to the output."),
            ],
        },
        ToolDef {
            name: "wang_tiles_sample",
            category: "Model & geometry",
            description: "SideFX Labs Wang Tiles Sample — a fresh /obj geo holding a stochastic Wang-tile sampling (an aperiodic tiling seed set that the Wang Tiles Decoder later expands). `mode` (ordered-menu index 0..2) picks the sampling scheme; `bVertexColor` writes the tile code as vertex color; `bAlignAndDistribute` lays the tiles out on a grid. Fails on name collision. Data-only.",
            params: vec![
                Param::req("name", Str, "Name for the new /obj geometry (must not exist)."),
                Param::opt("mode", Int { min: 0, max: 2 }, "Sampling scheme (ordered-menu index 0..2)."),
                Param::opt("bVertexColor", Bool, "Write the tile code as vertex color."),
                Param::opt("bAlignAndDistribute", Bool, "Lay the tiles out on a grid."),
            ],
        },
        ToolDef {
            name: "wfc_initialize",
            category: "Model & geometry",
            description: "SideFX Labs WFC Initialize — a fresh /obj geo holding a blank Wave-Function-Collapse grid (`rows` x `cols`, each clamped <=1024) that the WFC sample/paint tools then solve. With `bFromTexture` on, the grid resolution/seed is read from an input image at `filename` (data-only: the path is confined to the working directory; only set when supplied). Fails on name collision.",
            params: vec![
                Param::req("name", Str, "Name for the new /obj geometry (must not exist)."),
                Param::opt("bFromTexture", Bool, "Read the grid from an input image instead of rows/cols."),
                Param::opt("filename", Str, "Image path for texture mode (confined to the working directory)."),
                Param::opt("rows", Int { min: 1, max: 1024 }, "Grid rows (default 20)."),
                Param::opt("cols", Int { min: 1, max: 1024 }, "Grid cols (default 20)."),
            ],
        },
        ToolDef {
            name: "wang_tiles_decoder",
            category: "Model & geometry",
            description: "SideFX Labs Wang Tiles Decoder — decodes a Wang-tile point grid (`input`, input 0; e.g. a wang_tiles_sample output) into a `rows` x `cols` aperiodic tiling. `mMode` and `mColorChannel` (ordered-menu indices 0..2) pick the decode scheme and which color channel carries the tile code; `bVertexColor` re-emits the tile color. Data-only (no file surface).",
            params: vec![
                Param::req("input", NodePath, "Wang-tile point grid SOP wired to input 0."),
                Param::opt("name", Str, "Name for the decoder node."),
                Param::opt("mMode", Int { min: 0, max: 2 }, "Decode scheme (ordered-menu index 0..2)."),
                Param::opt("mColorChannel", Int { min: 0, max: 2 }, "Tile-code color channel (index 0..2)."),
                Param::opt("rows", Int { min: 1, max: 512 }, "Output rows (default 20)."),
                Param::opt("cols", Int { min: 1, max: 512 }, "Output cols (default 20)."),
                Param::opt("bVertexColor", Bool, "Re-emit the tile color as vertex color."),
            ],
        },
        ToolDef {
            name: "connectivity_and_segmentation",
            category: "Model & geometry",
            description: "SideFX Labs Connectivity and Segmentation — partitions the input polygons (`input`, input 0) into segments and writes a segment id to `segmentattrib`. `connectivitytoggle`+`connectmenu` (ordered-menu index 0..1) do plain connectivity; `inputattr`+`attrname` segment by an existing attribute; `buckettoggle`+`targetbucket` (clamped) do a k-means style clustering into ~N buckets seeded by `clusterseed`. The Refine group (`enable`, `depth` index 0..1, `extweight`, `iterations` clamped) cleans bucket boundaries. `edgegroupoutput`+`edgegroup` emit the segment-boundary edges as a group. Data-only (attribute/group names are labels, not paths).",
            params: vec![
                Param::req("input", NodePath, "Polygon SOP wired to input 0."),
                Param::opt("name", Str, "Name for the node."),
                Param::opt("connectivitytoggle", Bool, "Segment by plain connectivity."),
                Param::opt("connectmenu", Int { min: 0, max: 1 }, "Connectivity type (ordered-menu index 0..1)."),
                Param::opt("inputattr", Bool, "Segment by an existing attribute instead."),
                Param::opt("attrname", Str, "Attribute name to segment by (when inputattr on)."),
                Param::opt("buckettoggle", Bool, "Cluster into ~N buckets (k-means style)."),
                Param::opt("targetbucket", Int { min: 1, max: 1_000_000 }, "Target bucket count (default 2048)."),
                Param::opt("clusterseed", Num { min: -1e9, max: 1e9 }, "Cluster seed."),
                Param::opt("enable", Bool, "Enable Refine-Bucket-Boundary cleanup."),
                Param::opt("depth", Int { min: 0, max: 1 }, "Refine depth (ordered-menu index 0..1)."),
                Param::opt("extweight", Num { min: 0.0, max: 1e4 }, "Refine exterior weight."),
                Param::opt("iterations", Int { min: 0, max: 100 }, "Refine iterations (COST)."),
                Param::opt("segmentattrib", Str, "Output segment-id attribute name."),
                Param::opt("edgegroupoutput", Bool, "Output the segment-boundary edges as a group."),
                Param::opt("edgegroup", Str, "Boundary edge-group name."),
            ],
        },
        ToolDef {
            name: "multi_bounding_box",
            category: "Model & geometry",
            description: "SideFX Labs Multi Bounding Box — builds bounding boxes over the input mesh (`input`, input 0). `iOutputMode` (ordered index) selects the output flavour (e.g. one box for the whole mesh vs. a subdivided grid of boxes); `divisions` sets the subdivision count (clamped <=256); `isolate_index`+`index` emit just one cell. Data-only (no file surface).",
            params: vec![
                Param::req("input", NodePath, "Input mesh SOP wired to input 0."),
                Param::opt("name", Str, "Name for the node."),
                Param::opt("iOutputMode", Int { min: 0, max: 8 }, "Output mode (ordered index; default 0)."),
                Param::opt("divisions", Int { min: 1, max: 256 }, "Subdivision count (COST)."),
                Param::opt("isolate_index", Bool, "Emit only one cell."),
                Param::opt("index", Int { min: 0, max: 1_000_000 }, "Which cell to isolate."),
            ],
        },
        ToolDef {
            name: "wavefunction_collapse_2d",
            category: "Model & geometry",
            description: "SideFX Labs 2D Wave Function Collapse — synthesises a larger 2D tiling that locally resembles a small colour/tile sample. `input` (input 0) = the OUTPUT GRID whose size is filled and whose per-point `name` attribute is the (optionally empty) user-constraint layer; `sample` (input 1) = the SAMPLE GRID whose per-point `name` string supplies the tile patterns (BOTH inputs must carry a point `name` attribute to cook). `iPatternSearchSize` (clamped <=8) is the pattern neighbourhood; `iSeed` seeds the solve; `bGenerateRotations`/`bPeriodicInputPatterns`/`bTileableOutput` expand or constrain the pattern set; `bAutomaticInputSizeDetection`/`bAutomaticOutputSizeDetection` read the grid sizes from the inputs; `iNumSolveAttempts` (clamped) retries a failed collapse. Data-only (no file surface). Named `wavefunction_collapse_2d` because a bare tool name cannot begin with a digit.",
            params: vec![
                Param::req("input", NodePath, "OUTPUT GRID SOP (input 0); its points' `name` attr = user constraints (may be empty)."),
                Param::req("sample", NodePath, "SAMPLE GRID SOP (input 1); its points' `name` string supplies the tile patterns."),
                Param::opt("name", Str, "Name for the node."),
                Param::opt("bAutomaticInputSizeDetection", Bool, "Read the sample grid size from its geometry (default on)."),
                Param::opt("iPatternSearchSize", Int { min: 1, max: 8 }, "Pattern neighbourhood size (COST; default 3)."),
                Param::opt("bPeriodicInputPatterns", Bool, "Treat the sample as periodic."),
                Param::opt("bAutomaticOutputSizeDetection", Bool, "Read the output grid size from its geometry (default on)."),
                Param::opt("bGenerateRotations", Bool, "Add rotated variants of each pattern."),
                Param::opt("bTileableOutput", Bool, "Make the output edge-tileable."),
                Param::opt("iSeed", Int { min: 0, max: 1_000_000_000 }, "Solve seed (default 42)."),
                Param::opt("iNumSolveAttempts", Int { min: 1, max: 100 }, "Retries on a contradiction (default 50)."),
            ],
        },
        ToolDef {
            name: "wfc_sample_paint",
            category: "Model & geometry",
            description: "SideFX Labs WFC Sample Paint — the paint front-end of the Wave-Function-Collapse workflow: `input` (input 0) = the WFC grid (a wfc_initialize output); optional `modules` (input 1) = the tile/module set. This is fundamentally an INTERACTIVE paint SOP — the actual constraint strokes are drawn in the viewport and cannot be issued head-lessly; the data-only wrapper wires the inputs, toggles `displaygroup`, and sets the `domirror`/`mirror_t`/`mirror_dir` symmetry so a downstream solve is set up. All brush/stroke/callback parms are left at default. Data-only (no file surface).",
            params: vec![
                Param::req("input", NodePath, "WFC grid SOP (wfc_initialize output) wired to input 0."),
                Param::opt("modules", NodePath, "Optional tile/module set wired to input 1."),
                Param::opt("name", Str, "Name for the node."),
                Param::opt("displaygroup", Bool, "Show the painted group."),
                Param::opt("domirror", Bool, "Mirror the painted constraints (symmetry)."),
                Param::opt("mirror_t", Num { min: -1e6, max: 1e6 }, "Mirror-plane translate."),
                Param::opt("mirror_dir", Num { min: -1e6, max: 1e6 }, "Mirror-plane direction."),
            ],
        },
    ]
}
