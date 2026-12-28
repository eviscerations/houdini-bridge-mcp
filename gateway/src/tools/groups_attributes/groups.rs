//! Groups: create, promote, expand, transfer and delete.
//!
//! Python side: `handlers/model.py`, `handlers/groups.py`, `handlers/attrib.py`.

use super::super::schema::Kind::*;
use super::super::schema::{Param, ToolDef};

pub(super) fn tools() -> Vec<ToolDef> {
    vec![
        // ---- P0 tool-gap batch: groups/attributes (SOP) + Solaris/LOP/USD ----
        ToolDef {
            name: "group_create",
            category: "Groups & attributes",
            description: "Create a NAMED, persistent point/prim/edge group (groupcreate) — the setup step for every targeted op (blast, bevel a group, dissolve, transform-a-group). Unlike select_group's blunt delete-inverse, this only TAGS elements; geometry is untouched. Selectors combine (intersection): base_group seeds from an existing group/pattern; bbox=[minx,miny,minz,maxx,maxy,maxz] selects inside a box; normal_axis=[x,y,z] + normal_angle selects by facing direction. EDGE-ANGLE (the crease-seam idiom — forces edge type): edge_angle_min/edge_angle_max select edges by the angle between adjacent faces (e.g. min 55 max 180 = only sharp structural seams, ready to feed `crease`); unshared_edges=true selects boundary/open edges (loop selection for bridge/polyfill). merge_op combines with base_group (replace|union|intersect|subtract). With no selector you get an empty named group to fill later. (This is the SOP geometry grouping — NOT a crowd/POP group.)",
            params: vec![
                Param::req("input", NodePath, "SOP path to group."),
                Param::req("group_name", Str, "Name of the group to create."),
                Param::opt("group_type", Enum(&["primitive", "point", "edge", "vertex"]), "Group class (default point; auto-forced to edge when an edge selector is used)."),
                Param::opt("base_group", Str, "Seed the group from an existing group name/pattern."),
                Param::opt("bbox", NumVec { len: 6 }, "Bounding-box selector [minx,miny,minz,maxx,maxy,maxz]."),
                Param::opt("normal_axis", NumVec { len: 3 }, "By-normal selector direction [x,y,z]."),
                Param::opt("normal_angle", Num { min: 0.0, max: 180.0 }, "By-normal angle tolerance (deg)."),
                Param::opt("edge_angle_min", Num { min: 0.0, max: 180.0 }, "Min angle (deg) between adjacent faces to include an edge (the crease-seam idiom, e.g. 55). Forces edge type."),
                Param::opt("edge_angle_max", Num { min: 0.0, max: 180.0 }, "Max angle (deg) between adjacent faces (e.g. 180). Forces edge type."),
                Param::opt("unshared_edges", Bool, "Select boundary / open (unshared) edges — loop selection for bridge/polyfill. Forces edge type."),
                Param::opt("merge_op", Enum(&["replace", "union", "intersect", "subtract"]), "Combine with base_group (group algebra)."),
                Param::opt("name", Str, "Node name."),
            ],
        },
        ToolDef {
            name: "blast",
            category: "Groups & attributes",
            description: "Delete geometry by group — the fundamental targeted-delete primitive. group = the group name/pattern (from the group tools) or a raw element range; group_type guides interpretation (guess|points|prims|edges|breakpoints). delete_non_selected INVERTS: keep ONLY the group, delete everything else (the isolate idiom). fill_hole caps the holes left behind; remove_group drops the group tag afterward. Unlike dissolve (which merges adjacent faces), blast removes elements outright and leaves an open boundary.",
            params: vec![
                Param::req("input", NodePath, "SOP path to delete from."),
                Param::req("group", Str, "Group name/pattern to delete (or keep, with delete_non_selected)."),
                Param::opt("group_type", Enum(&["guess", "breakpoints", "edges", "points", "prims"]), "How to interpret the group (default guess)."),
                Param::opt("delete_non_selected", Bool, "Keep ONLY the group, deleting everything else (default false)."),
                Param::opt("fill_hole", Bool, "Cap holes left by deleted prims (default false)."),
                Param::opt("remove_group", Bool, "Drop the group after deleting (default false)."),
                Param::opt("name", Str, "Node name."),
            ],
        },

        // ---- handlers/groups.py ----
        ToolDef {
            name: "group_promote",
            category: "Groups & attributes",
            description: "Convert a group between element classes (grouppromote) — e.g. point group -> prim group, with boundary/unshared options.",
            params: vec![
                Param::req("input", NodePath, "SOP path."),
                Param::opt("group", Str, "Existing group name/pattern to promote."),
                Param::opt("from_class", Enum(&["auto", "points", "prims", "edges", "vertices"]), "Source class (auto = detect)."),
                Param::opt("to_class", Enum(&["points", "prims", "edges", "vertices"]), "Destination class."),
                Param::opt("new_name", Str, "New group name (else in place)."),
                Param::opt("only_boundary", Bool, "Keep only boundary elements."),
                Param::opt("include_unshared", Bool, "Include unshared elements."),
                Param::opt("preserve", Bool, "Preserve the original group."),
                Param::opt("name", Str, "Node name."),
            ],
        },
        ToolDef {
            name: "group_range",
            category: "Groups & attributes",
            description: "Group elements by numeric index range and/or every-Nth stride (grouprange) — select piece-id subsets, alternate rows, deterministic slices. group_name = group to create. class: points|prims|vertices. method: absolute (index start..end) | relative (fractional 0..1 of the total) | length | partition (split into num_partitions even blocks). start/end bound the window; select_amount ('of') + select_total ('every') + select_offset give an every-Nth stride (of=1 every=3 => every 3rd). invert flips membership; merge combines with an existing same-named group.",
            params: vec![
                Param::req("input", NodePath, "SOP path."),
                Param::opt("group_name", Str, "Name of the group to create (default 'range')."),
                Param::opt("class", Enum(&["points", "prims", "vertices"]), "Element class (default points)."),
                Param::opt("method", Enum(&["absolute", "relative", "length", "partition"]), "Range method (default absolute)."),
                Param::opt("merge", Enum(&["replace", "union", "intersect", "subtract"]), "Combine with an existing group (default replace)."),
                Param::opt("start", Int { min: 0, max: 2_000_000_000 }, "Range start index (absolute) or fraction*scale (relative)."),
                Param::opt("end", Int { min: 0, max: 2_000_000_000 }, "Range end index."),
                Param::opt("length", Int { min: 0, max: 2_000_000_000 }, "Range length (method=length)."),
                Param::opt("num_partitions", Int { min: 1, max: 2_000_000_000 }, "Partition count (method=partition)."),
                Param::opt("select_amount", Int { min: 0, max: 2_000_000_000 }, "Select N of each group of..."),
                Param::opt("select_total", Int { min: 1, max: 2_000_000_000 }, "...M elements (every-Nth stride)."),
                Param::opt("select_offset", Int { min: 0, max: 2_000_000_000 }, "Stride offset."),
                Param::opt("invert", Bool, "Invert the selection."),
                Param::opt("name", Str, "Node name."),
            ],
        },
        ToolDef {
            name: "group_expand",
            category: "Groups & attributes",
            description: "Grow or shrink a group by edge-connected steps (groupexpand) — negative steps shrink.",
            params: vec![
                Param::req("input", NodePath, "SOP path."),
                Param::opt("group", Str, "Group to expand."),
                Param::opt("output_group", Str, "Output group name (else in place)."),
                Param::opt("class", Enum(&["auto", "points", "prims", "edges", "vertices"]), "Element class."),
                Param::opt("steps", Int { min: -100_000, max: 100_000 }, "Grow (+) or shrink (-) steps."),
                Param::opt("flood_fill", Bool, "Flood-fill connected region."),
                Param::opt("prim_share_edge", Bool, "Prims must share an edge to expand."),
                Param::opt("by_normal", Bool, "Restrict expansion by normal angle."),
                Param::opt("normal_angle", Num { min: 0.0, max: 180.0 }, "Normal angle limit (deg)."),
                Param::opt("name", Str, "Node name."),
            ],
        },
        ToolDef {
            name: "group_transfer",
            category: "Groups & attributes",
            description: "Transfer group membership from one geometry to another by proximity (grouptransfer). Input 0 = onto, source = from.",
            params: vec![
                Param::req("input", NodePath, "Destination SOP path (input 0)."),
                Param::opt("source", NodePath, "Source geometry to transfer from (input 1)."),
                Param::opt("do_points", Bool, "Transfer point groups."),
                Param::opt("do_prims", Bool, "Transfer primitive groups."),
                Param::opt("do_edges", Bool, "Transfer edge groups."),
                Param::opt("point_groups", Str, "Point group name/pattern."),
                Param::opt("prim_groups", Str, "Primitive group name/pattern."),
                Param::opt("edge_groups", Str, "Edge group name/pattern."),
                Param::opt("use_threshold", Bool, "Limit transfer by max distance."),
                Param::opt("max_distance", Num { min: 0.0, max: 1_000_000_000.0 }, "Max transfer distance."),
                Param::opt("on_conflict", Enum(&["skipgroup", "overwrite", "addsuffix"]), "Group-name conflict policy."),
                Param::opt("name", Str, "Node name."),
            ],
        },
        ToolDef {
            name: "group_delete",
            category: "Groups & attributes",
            description: "Remove group definitions (geometry untouched) — groupdelete.",
            params: vec![
                Param::req("input", NodePath, "SOP path."),
                Param::opt("group", Str, "Group name/pattern to delete."),
                Param::opt("class", Enum(&["any", "points", "prims", "edges", "vertices"]), "Group class."),
                Param::opt("name", Str, "Node name."),
            ],
        },
        ToolDef {
            name: "group_rename",
            category: "Groups & attributes",
            description: "Rename a group (grouprename).",
            params: vec![
                Param::req("input", NodePath, "SOP path."),
                Param::opt("group", Str, "Existing group name."),
                Param::opt("new_name", Str, "New group name."),
                Param::opt("class", Enum(&["any", "points", "prims", "edges", "vertices"]), "Group class."),
                Param::opt("name", Str, "Node name."),
            ],
        },
        ToolDef {
            name: "group_geo",
            category: "Groups & attributes",
            description: "Deep geometric group selection (groupcreate) — the modes group_create lacks: bounding sphere/object/volume/convex, backface-by-camera, edge-angle, unshared/open edges. Superset of group_create's bbox/normal.",
            params: vec![
                Param::req("input", NodePath, "SOP path."),
                Param::opt("group_name", Str, "Name of the group to create."),
                Param::opt("class", Enum(&["primitive", "point", "edge", "vertex"]), "Group class."),
                Param::opt("base_group", Str, "Seed from an existing group."),
                Param::opt("merge", Enum(&["replace", "union", "intersect", "subtract"]), "Combine with the base group."),
                // bounding
                Param::opt("enable_bounding", Bool, "Enable a bounding-region selector."),
                Param::opt("bound_type", Enum(&["usebbox", "usebsphere", "usebobject", "usebvolume", "usebconvex"]), "Bounding shape."),
                Param::opt("bbox", NumVec { len: 6 }, "Bounding box [minx,miny,minz,maxx,maxy,maxz]."),
                Param::opt("bound_size", NumVec { len: 3 }, "Bounding size [x,y,z]."),
                Param::opt("bound_center", NumVec { len: 3 }, "Bounding center [x,y,z]."),
                Param::opt("bound_object", NodePath, "Bounding object SOP (input 1)."),
                Param::opt("keep_partial", Bool, "Keep partially-contained elements."),
                Param::opt("invert_volume", Bool, "Invert the volume selection."),
                // normal / backface
                Param::opt("enable_normal", Bool, "Enable a by-normal selector."),
                Param::opt("normal_axis", NumVec { len: 3 }, "Normal direction [x,y,z]."),
                Param::opt("normal_angle", Num { min: 0.0, max: 180.0 }, "Normal angle spread (deg)."),
                Param::opt("camera", NodePath, "Camera for backface selection."),
                Param::opt("opposite_normals", Bool, "Select backfacing instead."),
                // edges
                Param::opt("enable_edges", Bool, "Enable an edge selector."),
                Param::opt("min_edge_angle", Num { min: 0.0, max: 360.0 }, "Min edge (crease) angle."),
                Param::opt("max_edge_angle", Num { min: 0.0, max: 360.0 }, "Max edge angle."),
                Param::opt("min_edge_len", Num { min: 0.0, max: 1_000_000_000.0 }, "Min edge length (enables the length filter)."),
                Param::opt("max_edge_len", Num { min: 0.0, max: 1_000_000_000.0 }, "Max edge length (enables the length filter)."),
                Param::opt("unshared", Bool, "Select unshared/open edges."),
                // primitive-type + random subset
                Param::opt("geo_type", Enum(&["all", "poly", "polysoup", "mesh", "sphere", "tube", "vdb", "volume", "PackedFragment", "PackedGeometry", "PackedDisk", "PackedUSD", "PackedAgent"]), "Filter to a single primitive type (default all)."),
                Param::opt("random_percent", Num { min: 0.0, max: 100.0 }, "Group a random subset of this percentage (enables random)."),
                Param::opt("random_seed", Num { min: 0.0, max: 1_000_000_000_000.0 }, "Random-subset seed."),
                Param::opt("name", Str, "Node name."),
            ],
        },

        // ---- handlers/attrib.py ----
        ToolDef {
            name: "group_combine",
            category: "Groups & attributes",
            description: "Boolean-combine two named groups into a result group (groupcombine). result = new group name. group_a / group_b = existing source group names. operation: union (in either) | intersect (in both) | xor (in exactly one) | subtract (in A but not B). group_type = the class of all three groups (guess auto-detects).",
            params: vec![
                Param::req("input", NodePath, "SOP path."),
                Param::req("result", Str, "Name of the result group."),
                Param::req("group_a", Str, "First source group."),
                Param::req("group_b", Str, "Second source group."),
                Param::opt("operation", Enum(&["union", "intersect", "xor", "subtract"]), "Combine op (default union)."),
                Param::opt("group_type", Enum(&["guess", "points", "prims", "edges", "vertices"]), "Group class (default guess)."),
                Param::opt("name", Str, "Node name."),
            ],
        },
    ]
}
