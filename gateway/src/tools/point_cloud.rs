//! Point-cloud analysis: normals, planes, noise removal, levelling, cropping and tagging.
//!
//! Python side: `handlers/analysis.py`.

use super::schema::Kind::*;
use super::schema::{Param, ToolDef};

pub(super) fn tools() -> Vec<ToolDef> {
    vec![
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
        ToolDef {
            name: "level",
            category: "Cleanup & meshing",
            description: "Gravity-align / straighten a tilted point cloud or scan so the ground is flat and horizontal: RANSAC-fit the dominant ground plane, PCA-refine its normal, and rotate the whole cloud so that normal points to +Y (up), via a level xform appended after the input. threshold = RANSAC inlier distance. For drone/LIDAR scans captured at an angle. Returns the fitted ground normal + inlier fraction.",
            params: vec![
                Param::req("input", NodePath, "SOP node path of the cloud to level."),
                Param::opt("threshold", Num { min: 0.0001, max: 1_000_000.0 }, "RANSAC ground-plane inlier distance threshold."),
            ],
        },
        ToolDef {
            name: "isolate",
            category: "Scene, navigation & viewport",
            description: "Crop a point cloud to a region of interest: keep only the points that fall inside an oriented crop box object (uses the box OBJ's own world transform, so a rotated box crops an oriented volume) and delete the rest — trim a scan down to one building/room/area. box = a box OBJ acting as the crop bounds. out optionally writes the cropped cloud to a confined .bgeo/.ply.",
            params: vec![
                Param::req("input", NodePath, "SOP node path of the point cloud to crop."),
                Param::req("box", NodePath, "Box OBJ whose oriented world transform bounds the keep/crop region."),
                Param::opt("out", FsPath { write: true }, "Optional .bgeo/.ply output of the cropped cloud (confined to the working directory)."),
            ],
        },
    ]
}
