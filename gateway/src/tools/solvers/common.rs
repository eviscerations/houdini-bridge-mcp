//! The general solver, and helpers that several solvers use: velocities and debris sources.
//!
//! Python side: `handlers/sim.py`.

use super::super::schema::Kind::*;
use super::super::schema::{Param, ToolDef};

pub(super) fn tools() -> Vec<ToolDef> {
    vec![
        ToolDef {
            name: "point_velocity",
            category: "Solvers & simulation",
            description: "Author the point velocity attribute v (Point Velocity SOP) — the FX seed-velocity workhorse. Compute from deformation / keep incoming / set to value / from attribute, optionally ADD a constant velocity and layer coherent-gust CURL noise.",
            params: vec![
                Param::req("input", NodePath, "SOP whose points get the v attribute."),
                Param::opt("group", Str, "Point group to limit to."),
                Param::opt("mode", Enum(&["compute", "keep", "set", "attrib"]), "How v is computed (compute=from deformation, keep=keep incoming, set=to value, attrib=from an attribute)."),
                Param::opt("value", NumVec { len: 3 }, "Velocity value (added when add=true, else the set value)."),
                Param::opt("add", Bool, "Add a constant velocity on top."),
                Param::opt("add_velocity", NumVec { len: 3 }, "Explicit constant velocity to add (when add=true)."),
                Param::opt("merge", Enum(&["replace", "add", "multiply"]), "How the result merges with incoming v."),
                Param::opt("noise", Bool, "Layer curl noise (coherent gusts)."),
                Param::opt("noise_scale", Num { min: 0.0, max: 1_000_000.0 }, "Curl-noise magnitude (cnscale)."),
                Param::opt("noise_swirl", Num { min: 0.0, max: 1_000_000.0 }, "Curl-noise swirl size (bigger = coherent)."),
                Param::opt("noise_turb", Int { min: 0, max: 20 }, "Curl-noise turbulence octaves."),
            ],
        },
        ToolDef {
            name: "volume_velocity",
            category: "Solvers & simulation",
            description: "Author a velocity VOLUME (Volume Velocity SOP) — the non-simulated 'wind tunnel' velocity field that drives crest-spray / snow / rain via pop_force(advect). input = the volume/VDB to write into; optional points input rasterizes v. Additive uniform wind + curl noise + point velocities.",
            params: vec![
                Param::req("input", NodePath, "The volume/VDB SOP to write velocity into."),
                Param::opt("name", Str, "Name for the created node."),
                Param::opt("uniform_vel", NumVec { len: 3 }, "Uniform wind velocity vector."),
                Param::opt("curl", Bool, "Add curl noise (big coherent swirls)."),
                Param::opt("curl_scale", Num { min: 0.0, max: 1_000_000.0 }, "Curl-noise scale."),
                Param::opt("curl_swirl", Num { min: 0.0, max: 1_000_000.0 }, "Curl-noise swirl size."),
                Param::opt("curl_octaves", Int { min: 1, max: 20 }, "Curl-noise octaves."),
                Param::opt("points", NodePath, "Optional points SOP to rasterize v from (input1)."),
                Param::opt("point_attr", Str, "Point velocity attribute (default v)."),
                Param::opt("point_scale", Num { min: -1_000_000.0, max: 1_000_000.0 }, "Scale on the point velocities."),
            ],
        },
        ToolDef {
            name: "debris_source",
            category: "Solvers & simulation",
            description: "Emit a secondary-DEBRIS source (Debris Source SOP) off a fractured/static piece surface — the per-frame emission map (density/age/distance attribs) feeding an emit-RBD or POP secondary 'juice' sim.",
            params: vec![
                Param::req("input", NodePath, "Source geometry (fractured/static pieces)."),
                Param::opt("name", Str, "Name for the created node."),
                Param::opt("density", Num { min: 0.0, max: 1_000_000_000.0 }, "Per-area scatter density scale."),
                Param::opt("dist_threshold", Num { min: 0.0, max: 1_000_000.0 }, "Distance threshold gating emission."),
                Param::opt("lifespan", Num { min: 0.0, max: 1_000_000.0 }, "Debris lifespan."),
                Param::opt("lifespan_type", Enum(&["time", "frame"]), "Lifespan units."),
                Param::opt("remove_unreleased", Bool, "Remove pieces not yet released."),
                Param::opt("remove_at_life", Bool, "Remove pieces at end of life."),
            ],
        },

        // ---- Solvers: generic SOP feedback loop + Vellum + MPM (physics sim_* live above) ----
        ToolDef {
            name: "solver",
            category: "Solvers & simulation",
            description: "Generic SOP feedback / time-loop solver -- the general-purpose iterative primitive (accumulative erosion, growth, cellular automata, any per-frame feedback), distinct from the DOP sim_* family. Wires a solver SOP after `input`; build the per-frame network inside its sub-network (the Prev_Frame node feeds the previous result back; Input_1 holds the original geometry). start_frame = loop start (empty before it); substeps = sub-iterations per frame; cache = in-memory sim cache (for scrubbing); cache_to_disk spills to disk at the memory cap (full history, slower); cache_memory = cache cap in MB. BUILT.",
            params: vec![
                Param::req("input", NodePath, "SOP path feeding the loop's initial state (first input / Input_1)."),
                Param::opt("start_frame", Int { min: -100_000, max: 100_000 }, "Frame the feedback loop starts on (geometry is empty before it)."),
                Param::opt("substeps", Int { min: 1, max: 100 }, "Sub-steps per frame (finer feedback, higher cost; default 1)."),
                Param::opt("cache", Bool, "Enable the in-memory sim cache (needed for scrubbing; default on)."),
                Param::opt("cache_to_disk", Bool, "Spill old cache entries to disk at the memory cap instead of discarding them (full history, slower)."),
                Param::opt("cache_memory", Int { min: 1, max: 10_000_000 }, "In-memory sim-cache cap in MB (default 5000)."),
                Param::opt("name", Str, "Node name."),
            ],
        },
    ]
}
