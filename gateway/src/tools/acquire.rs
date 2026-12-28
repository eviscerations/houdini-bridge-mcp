//! Acquire & import: terrain data, point clouds, geometry and map files.
//!
//! Python side: `handlers/acquire.py`, `server.py`, `handlers/labs_integration.py`,
//! `handlers/labs_pipeline_io.py`, `handlers/ingest.py`, `handlers/tet_topo_usd_w10.py`.

use super::schema::Kind::*;
use super::schema::{Param, ToolDef};

pub(super) fn tools() -> Vec<ToolDef> {
    vec![
        // ---- Acquire terrain (name a place -> Houdini-ready DEM tiles; runs the downloader) ----
        ToolDef {
            name: "acquire_terrain",
            category: "Acquire & import",
            description: "Fetch real-world elevation for a place and prep it to Houdini-ready tiles in the working directory. Give a lat/lon (+radius) OR a bbox. Source auto-selects (US -> USGS 3DEP, elsewhere -> Copernicus GLO-30). mode 'flat' = local metric heightfields (import_heightfield); mode 'globe' = ECEF tiles for build_globe. Returns the prepped tile paths. This is the tool's one network fetch, confined to trusted DEM hosts.",
            params: vec![
                Param::opt("lat", Num { min: -90.0, max: 90.0 }, "Centre latitude (use with lon + radius_m)."),
                Param::opt("lon", Num { min: -180.0, max: 180.0 }, "Centre longitude."),
                Param::opt("radius_m", Num { min: 100.0, max: 500_000.0 }, "Half-extent in metres around lat/lon."),
                Param::opt("bbox", NumVec { len: 4 }, "Explicit [min_lon, min_lat, max_lon, max_lat] (overrides lat/lon)."),
                Param::opt("scale", Enum(&["small", "med", "large"]), "Detail tier: small ~30 m, med ~10 m, large ~1 m lidar. Presets source/product."),
                Param::opt("source", Enum(&["auto", "3dep", "1m", "mt_lidar", "wa_lidar", "id_lidar", "copernicus", "srtm"]), "DEM source (default auto). 1m = 3DEP lidar via TNM (US-wide). mt_lidar/wa_lidar/id_lidar = native state portals (Montana full deliveries w/ hillshades, Washington DNR, Idaho ImageServer)."),
                Param::opt("product", Enum(&["1", "13"]), "3DEP product: 1 (~30 m) or 13 (~10 m)."),
                Param::opt("mode", Enum(&["flat", "globe"]), "flat = local heightfields; globe = ECEF globe tiles."),
                Param::opt("res", Num { min: 1.0, max: 1000.0 }, "flat: target metres (omit = native)."),
                Param::opt("max_side", Int { min: 32, max: 8000 }, "globe: decimate each tile to this longest side."),
                Param::opt("max_tiles", Int { min: 1, max: 64 }, "High-res (1m/quad) tile cap before refusing (default 9); raise to authorize a larger download."),
            ],
        },

        // ---- Acquire / import ----
        ToolDef {
            name: "create_geo",
            category: "Acquire & import",
            description: "Create an empty /obj geometry, optionally seeded with a starting primitive SOP.",
            params: vec![
                Param::req("name", Str, "Name for the new /obj geometry (must not already exist)."),
                Param::opt("prim", Str, "Optional starting primitive SOP type, e.g. box, sphere, grid."),
            ],
        },
        ToolDef {
            name: "import_pointcloud",
            category: "Acquire & import",
            description: "Load / import a .ply or .bgeo POINT CLOUD (LIDAR, photogrammetry, scan points) into a new /obj geometry via a File SOP. up_axis z_up rotates Z-up survey data into Houdini's Y-up; downsample keeps every Nth point to lighten heavy clouds; recenter moves it to the origin. Returns point count + whether a Cd colour attribute is present. (LAS/LAZ/E57 -> las_import; meshes -> import_geo.)",
            params: vec![
                Param::req("path", FsPath { write: false }, "Point-cloud file (.ply/.bgeo) inside the working directory."),
                Param::req("name", Str, "Name for the new /obj geometry."),
                Param::opt("up_axis", Enum(&["y_up", "z_up"]), "Source up-axis; z_up applies a -90° X rotation (Z-up survey -> Houdini Y-up)."),
                Param::opt("downsample", Int { min: 1, max: 4096 }, "Keep every Nth point (modulo decimate) to lighten a heavy cloud."),
                Param::opt("recenter", Bool, "Recenter the cloud to the origin."),
            ],
        },
        ToolDef {
            name: "import_heightfield",
            category: "Acquire & import",
            description: "Import a prepared DEM (.npy + .json sidecar) as a Houdini height volume, placed at true elevation on a shared project origin (Z-negated). The core of terrain first-light.",
            params: vec![
                Param::req("npy", FsPath { write: false }, "Prepared .npy elevation array (its .json sidecar must sit beside it), inside the working directory."),
                Param::req("name", Str, "Name for the new /obj terrain geometry."),
                Param::opt("display", Bool, "Show in the viewport immediately (default off — heavy terrain tessellation)."),
            ],
        },
        ToolDef {
            name: "import_ecef_tile",
            category: "Acquire & import",
            description: "Pin a prepped DEM tile (a prep_ecef .npy of (H,W,3) positions) onto the globe as a curved quad mesh at its true position and elevation. Use the SAME anchor as build_globe so every tile lands in registration.",
            params: vec![
                Param::req("npy", FsPath { write: false }, "prep_ecef .npy tile (its .json sidecar beside it), confined to the working directory."),
                Param::req("name", Str, "Name for the new /obj tile geometry."),
                Param::opt("display", Bool, "Show in the viewport immediately (default off)."),
            ],
        },
        ToolDef {
            name: "import_geo",
            category: "Acquire & import",
            description: "Load / import a MESH geometry file — .obj, .bgeo/.bgeo.sc, .fbx, .stl, .ply, .geo and other File-SOP formats — into a new /obj geometry. include_prim_types loads as packed geometry (flat-memory for heavy assets). Returns point + primitive counts. (Alembic .abc -> import_alembic; point clouds -> import_pointcloud; LAS/LAZ -> las_import.)",
            params: vec![
                Param::req("path", FsPath { write: false }, "Geometry file (.obj/.bgeo/.fbx/.stl/.ply/...) inside the working directory."),
                Param::req("name", Str, "Name for the new /obj geometry."),
                Param::opt("include_prim_types", Bool, "Load as packed geometry (packedgeo loadtype; flat-memory)."),
            ],
        },
        ToolDef {
            name: "import_alembic",
            category: "Acquire & import",
            description: "Load / import an Alembic archive (.abc) — animated/cached meshes, cameras and transforms — into a new /obj geometry via an Alembic SOP. groupnames chooses how archive paths become primitive groups; polysoup loads polygons as memory-light polygon-soup primitives. Returns point + primitive counts.",
            params: vec![
                Param::req("path", FsPath { write: false }, "Alembic .abc file inside the working directory."),
                Param::req("name", Str, "Name for the new /obj geometry."),
                Param::opt("groupnames", Enum(&["none", "shape", "xform", "basename", "xformbase"]), "How Alembic archive paths become primitive groups (default none)."),
                Param::opt("polysoup", Enum(&["none", "polymesh", "subd"]), "Load polygons as polygon-soup primitives: none | polymesh | subd (default none)."),
            ],
        },
        ToolDef {
            name: "trace_raster",
            category: "Acquire & import",
            description: "Trace / vectorize an image raster (.png/.jpg/.tif) into 2D outline CURVES via the Trace SOP — turn a logo, silhouette, mask or map into polygon curves to extrude/sweep. Returns the traced primitive (curve) count.",
            params: vec![
                Param::req("file", FsPath { write: false }, "Image file (.png/.jpg/.tif) inside the working directory."),
                Param::req("name", Str, "Name for the new /obj geometry."),
                Param::opt("threshold", Num { min: 0.0, max: 1.0 }, "Brightness cutoff for the traced boundary (0..1)."),
                Param::opt("step", Num { min: 0.001, max: 10.0 }, "Curve resample step (0.001..10; smaller = finer, more points)."),
            ],
        },

        // ---- acquire ----
        ToolDef {
            name: "list_working_dir",
            category: "Acquire & import",
            description: "List the files + folders in the confined WORKING DIRECTORY so you can DISCOVER what assets are present before importing — the answer to 'can you see my file?'. READ-ONLY and confined: it only sees inside the working dir (never elsewhere on disk, never the bridge config), and realpath-skips any symlink that escapes. Use it to find the exact path to hand an importer (import_geo / obj_importer / import_pointcloud / import_alembic). subdir scopes to a relative subfolder; pattern is a glob on the file NAME (e.g. '*.obj', '*.{fbx,obj}' is NOT supported — one glob); recursive walks subfolders (depth-capped). Folders are always listed; files are filtered by pattern. Returns {root, entries:[{path, size_bytes, is_dir}], count, truncated} with paths RELATIVE to the working-dir root.",
            params: vec![
                Param::opt("subdir", Str, "Relative subfolder under the working dir to list (default: the root). Confined — an out-of-dir path is refused."),
                Param::opt("pattern", Str, "Glob on the file name, e.g. '*.obj' or '*.fbx' (default '*' = all). Applies to files only; folders are always shown."),
                Param::opt("recursive", Bool, "Walk subfolders too (depth-capped by max_depth). Default false = this folder only."),
                Param::opt("max_entries", Int { min: 1, max: 5000 }, "Cap on returned entries (default 500). `truncated` flags when the cap was hit."),
                Param::opt("max_depth", Int { min: 1, max: 20 }, "Max recursion depth when recursive=true (default 4)."),
            ],
        },

        // ---- handlers/labs_integration.py ----
        ToolDef {
            name: "osm_filter",
            category: "Acquire & import",
            description: "SideFX Labs OSM Filter — keeps only the wanted feature classes from imported OpenStreetMap geometry (input 0 = an osm_import output). Toggle the building / road / footway / other classes to pass; everything else is culled. Feeds osm_buildings downstream. Data-only (pure tag filter; no file/code surface).",
            params: vec![
                Param::req("input", NodePath, "Imported OSM geometry (input 0; an osm_import output)."),
                Param::opt("buildings", Bool, "Keep building footprints (default on)."),
                Param::opt("building_parts", Bool, "Keep building:part features (default on)."),
                Param::opt("roads", Bool, "Keep road ways (default off)."),
                Param::opt("motorway_roads", Bool, "Keep motorways (when roads on; default on)."),
                Param::opt("primary_roads", Bool, "Keep primary roads (default on)."),
                Param::opt("secondary_roads", Bool, "Keep secondary roads (default on)."),
                Param::opt("tertiary_roads", Bool, "Keep tertiary roads (default on)."),
                Param::opt("residential_roads", Bool, "Keep residential roads (default on)."),
                Param::opt("footway_roads", Bool, "Keep footways (default on)."),
                Param::opt("pedestrian_roads", Bool, "Keep pedestrian ways (default on)."),
                Param::opt("other_roads", Bool, "Keep other road classes (default off)."),
                Param::opt("other_data", Bool, "Keep other/uncategorized features (default off)."),
            ],
        },
        ToolDef {
            name: "osm_buildings",
            category: "Acquire & import",
            description: "SideFX Labs OSM Buildings — extrudes 3D building masses from the closed OpenStreetMap footprint polygons on input 0 (an osm_import / osm_filter output carrying the `building` prim attribute). `level_height` sets the per-storey height; `shrink_factor` insets the footprint; `seed` varies randomized storey counts. NOTE: footprints must be at real-world (metre) scale — sub-metre synthetic footprints are area-culled to nothing. Data-only (no file/code surface).",
            params: vec![
                Param::req("input", NodePath, "OSM footprints (input 0; osm_import/osm_filter output with the `building` prim attribute)."),
                Param::opt("level_height", Num { min: 0.1, max: 1000.0 }, "Per-storey height in metres (default 4)."),
                Param::opt("shrink_factor", Num { min: -100.0, max: 100.0 }, "Footprint inset/shrink (default 0)."),
                Param::opt("seed", Num { min: -1e9, max: 1e9 }, "Random seed for storey-count variation (default 0)."),
                Param::opt("boolean_buildings", Bool, "Boolean-merge overlapping building masses."),
                Param::opt("gen_nodata", Bool, "Also generate placeholder masses where OSM height data is missing."),
                Param::opt("visualize_buildings", Bool, "Visualize the building classification."),
                Param::opt("height_min", Num { min: 0.0, max: 1e5 }, "Min randomized building height (metres, default 10)."),
                Param::opt("height_max", Num { min: 0.0, max: 1e5 }, "Max randomized building height (metres, default 30)."),
            ],
        },

        // ---- SideFX Labs — Pipeline / IO (READ importers, COOK ops, WIRE-ONLY writers) ----
        ToolDef {
            name: "obj_importer",
            category: "Acquire & import",
            description: "SideFX Labs OBJ Importer — a fresh /obj geo that imports a Wavefront .obj file (`file`, READ-confined) with an optional custom .mtl (`custom_mtl`, READ-confined). Fails on name collision. Data-only: both paths are realpath-confined to the working directory.",
            params: vec![
                Param::req("name", Str, "Name for the new /obj geometry (must not exist)."),
                Param::req("file", FsPath { write: false }, "Wavefront .obj file inside the working directory."),
                Param::opt("custom_mtl", FsPath { write: false }, "Optional custom .mtl file inside the working directory (enables the custom-MTL toggle)."),
            ],
        },
        ToolDef {
            name: "fbx_archive_import",
            category: "Acquire & import",
            description: "SideFX Labs FBX Archive Import — a fresh /obj geo that imports an FBX file (`file`, READ-confined) as merged Houdini geometry, optionally with materials / animation / bones. Fails on name collision. Data-only: `file` is realpath-confined to the working directory; `import_path` is a plain in-archive filter string, not a filesystem path.",
            params: vec![
                Param::req("name", Str, "Name for the new /obj geometry (must not exist)."),
                Param::req("file", FsPath { write: false }, "FBX file inside the working directory."),
                Param::opt("import_materials", Bool, "Import FBX materials."),
                Param::opt("embedded_import", Bool, "Extract embedded media on import."),
                Param::opt("convert_units", Bool, "Convert FBX units to the scene units."),
                Param::opt("import_animation", Bool, "Import animation."),
                Param::opt("import_skinning", Bool, "Import bones and skinning."),
                Param::opt("convert_yup", Bool, "Convert to Y-up."),
                Param::opt("unlock_geometry", Bool, "Unlock the imported geometry for editing."),
                Param::opt("per_prim_path", Bool, "Create a per-primitive source-path string attribute."),
                Param::opt("pack", Bool, "Pack geometry before merging."),
                Param::opt("import_path", Str, "In-archive import-path filter (a name filter, not a filesystem path)."),
            ],
        },
        ToolDef {
            name: "multi_file",
            category: "Acquire & import",
            description: "SideFX Labs Multi File — a fresh /obj geo that imports up to eight geometry files at once (`file1`..`file8`, each READ-confined) and merges them, optionally stamping a `name` attribute from each filename. `file1` is required. Fails on name collision. Data-only: every file path is realpath-confined to the working directory.",
            params: vec![
                Param::req("name", Str, "Name for the new /obj geometry (must not exist)."),
                Param::req("file1", FsPath { write: false }, "First geometry file inside the working directory."),
                Param::opt("file2", FsPath { write: false }, "Geometry file 2 (confined)."),
                Param::opt("file3", FsPath { write: false }, "Geometry file 3 (confined)."),
                Param::opt("file4", FsPath { write: false }, "Geometry file 4 (confined)."),
                Param::opt("file5", FsPath { write: false }, "Geometry file 5 (confined)."),
                Param::opt("file6", FsPath { write: false }, "Geometry file 6 (confined)."),
                Param::opt("file7", FsPath { write: false }, "Geometry file 7 (confined)."),
                Param::opt("file8", FsPath { write: false }, "Geometry file 8 (confined)."),
                Param::opt("name_from_filename", Bool, "Stamp a `name` primitive attribute from each source filename."),
                Param::opt("output_source_path", Bool, "Add a source-path attribute per piece."),
            ],
        },
        ToolDef {
            name: "regions_from_image",
            category: "Acquire & import",
            description: "SideFX Labs Regions From Image — a fresh /obj geo that reads an image (`image`, READ-confined) and generates color-quantized region geometry (`num_colors` regions; `smoothing` softens the boundaries). `input_type` selects an image file vs a COP network node (`cop_network`, a scene node path). Fails on name collision. Data-only: `image` is realpath-confined; `cop_network` is a scene node path (data, not a file).",
            params: vec![
                Param::req("name", Str, "Name for the new /obj geometry (must not exist)."),
                Param::opt("input_type", Enum(&["image", "cop"]), "Source: an image file (default) or a COP network."),
                Param::opt("image", FsPath { write: false }, "Image file inside the working directory (input_type=image)."),
                Param::opt("cop_network", NodePath, "COP network node path (input_type=cop)."),
                Param::opt("num_colors", Int { min: 1, max: 256 }, "Number of quantized region colors (default 8)."),
                Param::opt("smoothing", Num { min: 0.0, max: 100.0 }, "Region boundary smoothing (default 1)."),
                Param::opt("scale", Num { min: 1e-4, max: 1e6 }, "Uniform scale of the generated geometry."),
                Param::opt("extended_influence", Num { min: 0.0, max: 100.0 }, "Neighbor-consolidation extended influence weight."),
                Param::opt("iterations", Int { min: 0, max: 500 }, "Neighbor-consolidation iterations."),
                Param::opt("add_index", Bool, "Add a per-region index attribute."),
            ],
        },
        ToolDef {
            name: "trace_psd_file",
            category: "Acquire & import",
            description: "SideFX Labs Trace PSD File — a fresh /obj geo that reads a layered image (`file`, READ-confined; a Photoshop .psd) and traces its layers into 2D polygon outlines. Fails on name collision. Data-only: `file` is realpath-confined to the working directory.",
            params: vec![
                Param::req("name", Str, "Name for the new /obj geometry (must not exist)."),
                Param::req("file", FsPath { write: false }, "Layered .psd image inside the working directory."),
            ],
        },

        // ---- Moat: native geospatial ingestion (no competitor ships any geodata support) ----
        ToolDef {
            name: "las_import",
            category: "Acquire & import",
            description: "Native LAS/LAZ/E57 LIDAR ingestion (the real survey/aerial delivery format) into a new /obj geo.",
            params: vec![
                Param::req("name", Str, "Name for the new /obj geometry (must not exist)."),
                Param::req("file", FsPath { write: false }, "LAS/LAZ/E57 file (read-confined)."),
                Param::opt("precision", Enum(&["32", "64"]), "Point storage precision in bits (node offers 32 or 64; default 32)."),
                Param::opt("loadtype", Enum(&["points", "infobbox", "info"]), "Load points or just metadata (default points)."),
                Param::opt("max_points", Int { min: 0, max: 2_000_000_000 }, "Cap the loaded point count (0 = all)."),
                Param::opt("color", Enum(&["none", "from_ptcloud", "from_images"]), "Color source (default none)."),
                Param::opt("intensity", Bool, "Load the intensity attribute."),
                Param::opt("normals", Bool, "Load normals."),
                Param::opt("classification", Bool, "Load the ASPRS classification attribute."),
                Param::opt("return_data", Bool, "Load return-number data."),
                Param::opt("point_source", Bool, "Load the point-source id."),
                Param::opt("delete_invalid", Bool, "Drop invalid points."),
                Param::opt("scale", Num { min: 0.000_000_001, max: 1_000_000_000.0 }, "Uniform scale for georeferenced coords."),
                Param::opt("centroid", Enum(&["metadata", "calculated"]), "Centroid source for recentering (default metadata)."),
                Param::opt("display", Bool, "Show in the viewport (default off; heavy)."),
            ],
        },
        ToolDef {
            name: "osm_import",
            category: "Acquire & import",
            description: "Import OpenStreetMap roads/buildings/footprints (venue-context geometry) into a new /obj geo.",
            params: vec![
                Param::req("name", Str, "Name for the new /obj geometry (must not exist)."),
                Param::req("file", FsPath { write: false }, "OpenStreetMap (.osm) file (read-confined)."),
                Param::opt("build_nodes", Bool, "Extrude 3D buildings from footprints."),
                Param::opt("building_colors", Bool, "Read OSM building colors."),
                Param::opt("close_only", Bool, "Limit to closed building ways (default true)."),
                Param::opt("display", Bool, "Show in the viewport (default off)."),
            ],
        },

        // ── SOP <-> USD bridges ─────────────────────────────────────────────────────────────
        ToolDef {
            name: "usd_import_sop",
            category: "Acquire & import",
            description: "Import a USD file into SOP geometry inside a fresh /obj geo (the SOP-context `usdimport` — the read bridge from a USD stage down into native Houdini SOPs). Creates a NEW /obj geo (fails on name collision). file is realpath READ-confined to the working directory. unpack=false keeps lightweight packed-USD prims (feed those to unpack_usd); unpack=true unpacks to native geometry. Does NOT force the cook.",
            params: vec![
                Param::req("file", FsPath { write: false }, "USD file (.usd/.usda/.usdc/.usdz) to read (confined to the working directory)."),
                Param::opt("name", Str, "Name for the new /obj geo (fails on collision)."),
                Param::opt("primitives", Str, "USD primitive-pattern to import (default all)."),
                Param::opt("traversal", Enum(&["std:components", "std:boundables", "std:groups", "none"]), "What counts as a leaf primitive."),
                Param::opt("path_attrib", Str, "Write the source USD path onto this attribute."),
                Param::opt("name_attrib", Str, "Write the source USD name onto this attribute."),
                Param::opt("import_frame", Num { min: -1000000.0, max: 1000000.0 }, "Sample the stage at this frame."),
                Param::opt("unpack", Bool, "Unpack to native geometry (true) or keep packed-USD prims (false)."),
                Param::opt("geometry_type", Enum(&["packedprims", "polygons"]), "Unpack target type when unpack=true."),
                Param::opt("display_as", Enum(&["full", "points", "box", "centroid", "hidden"]), "Viewport LOD."),
                Param::opt("pivot", Enum(&["origin", "centroid"]), "Pivot location."),
                Param::opt("missing_file", Enum(&["error", "empty"]), "Behaviour when the file is absent."),
                Param::opt("display", Bool, "Set the display/render flags (forces a load cook)."),
            ],
        },
    ]
}
