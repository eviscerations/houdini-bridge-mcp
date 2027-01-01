//! Scene, navigation & viewport, plus the offline reference tools and `batch`.
//!
//! Python side: `server.py`, `handlers/scene.py`, `handlers/look.py`, `handlers/analysis.py`,
//! `handlers/sceneprep.py`, `handlers/control_surface.py`, `handlers/mixed_finisher_w12.py`.

use super::schema::Kind::*;
use super::schema::{Param, ToolDef};

pub(super) fn tools() -> Vec<ToolDef> {
    vec![
        // ---- Scene / utility ----
        ToolDef {
            name: "scene_info",
            category: "Scene, navigation & viewport",
            description: "Report the current Houdini scene: hip file, frame, version, and /obj contents. The read-current-state tool: what's in the scene, what nodes exist, what have I built so far, current scene state, what does /obj look like right now. For the STRUCTURE of a network (node types + input wiring + flags) use read_network.",
            params: vec![],
        },
        ToolDef {
            name: "read_network",
            category: "Scene, navigation & viewport",
            description: "Read a network's STRUCTURE as text — the durable, token-cheap map for rebuilding your picture of a big node graph (especially after a context compaction) WITHOUT spending budget on a screenshot. For the network at `path` (default /obj) returns each child node's name, type, INPUT WIRING (which sibling feeds each input slot, so the whole DAG is reconstructable), display/render/bypass/template flags, and child-count (is it a divable subnet). READ-ONLY, NO COOK — pure topology. Point it at /obj for the objects, or /obj/<geo> to read the SOP chain wire-by-wire. recursive=true descends into child subnets (depth-capped). params=true ALSO dumps each node's NON-DEFAULT parameters (the artist's actual choices — kept compact), their EXPRESSIONS / channel references verbatim, and the node comment — the fast way to reverse-engineer what an existing/in-progress network actually DOES, not just how it's wired (long/code values truncated, per-node count capped). Complements capture_ui panel=network (the visual) with the structural readout; use find_error_nodes for cook-error state, read_geo_stats for a node's geometry.",
            params: vec![
                Param::opt("path", NodePath, "Network to read (default /obj). e.g. /obj to list objects, or /obj/mygeo to read its SOP chain."),
                Param::opt("recursive", Bool, "Also descend into child subnets, depth-capped by max_depth (default false = the immediate children of `path`)."),
                Param::opt("params", Bool, "Also include each node's NON-DEFAULT parameters + expressions/channel refs + comment (default false = topology only). The reverse-engineering switch."),
                Param::opt("max_depth", Int { min: 1, max: 12 }, "Max recursion depth when recursive=true (default 3)."),
                Param::opt("max_nodes", Int { min: 1, max: 3000 }, "Cap on total nodes returned (default 300); `truncated` flags when hit."),
            ],
        },
        ToolDef {
            name: "clear_scene",
            category: "Scene, navigation & viewport",
            description: "Start fresh in the /obj network without a destructive File->New. mode='hide' (DEFAULT, non-destructive + reversible) turns the display flag OFF on every /obj object so the viewport clears but the nodes remain; mode='delete' REMOVES the /obj objects (destructive — like deleting each). `keep` is a comma-separated list of object names to leave untouched (e.g. the one thing you're keeping). Only touches /obj — never clears the hip file itself, never reaches unsaved work elsewhere. Returns {mode, affected, kept, remaining}. Prefer hide first (you can re-enable display); use delete only when you truly want the objects gone.",
            params: vec![
                Param::opt("mode", Enum(&["hide", "delete"]), "'hide' (default, non-destructive: display off) or 'delete' (remove the /obj objects)."),
                Param::opt("keep", Str, "Comma-separated /obj object names to leave untouched."),
            ],
        },

        // ---- handlers/scene.py ----
        ToolDef {
            name: "set_frame",
            category: "Scene, navigation & viewport",
            description: "Set the current timeline frame / playhead — jump to a point in time so subsequent cooks, snapshots, exports, or simulation reads evaluate at that frame. Moves the current time / animation frame; returns the resulting frame. Use before capturing a viewport or reading time-dependent geometry.",
            params: vec![Param::req("frame", Int { min: -100_000, max: 100_000 }, "Frame number to jump to (the timeline playhead / current time).")],
        },
        ToolDef {
            name: "set_display",
            category: "Scene, navigation & viewport",
            description: "Set the display and/or render flag on a SOP or OBJ node — clean control over what's shown/rendered. Setting a SOP's display flag auto-clears sibling display flags in that network.",
            params: vec![
                Param::req("node", NodePath, "Node path to flag."),
                Param::opt("display", Bool, "Set the display flag to this value (default true)."),
                Param::opt("render", Bool, "If provided, set the render flag to this value; omitted leaves it unchanged."),
            ],
        },
        ToolDef {
            name: "delete_node",
            category: "Scene, navigation & viewport",
            description: "Delete a node (SOP or OBJ) from the scene. With reconnect=true the node's first input is bridged to each of its downstream output connections before deleting, so a mid-chain delete does not break the network (Houdini does not auto-bridge on delete); with no input, downstream inputs are just disconnected.",
            params: vec![
                Param::req("node", NodePath, "Node path to delete."),
                Param::opt("reconnect", Bool, "Bridge the node's first input to its output connections before deleting so the downstream chain stays connected (default false)."),
            ],
        },
        ToolDef {
            name: "save_scene",
            category: "Scene, navigation & viewport",
            description: "Save / write the whole Houdini scene (all nodes and networks) to a .hip / .hipnc / .hiplc project file on disk, confined to the working directory — the 'save my work' / snapshot-the-session op. Preserves the full node graph so the scene can be reopened later. The path must end in .hip / .hipnc / .hiplc; the parent directory is created if needed.",
            params: vec![Param::req("path", FsPath { write: true }, "Output .hip / .hipnc / .hiplc scene-file path (confined to the working directory).")],
        },
        ToolDef {
            name: "select_node",
            category: "Scene, navigation & viewport",
            description: "Select a node (clearing any prior selection) and make it the current node. With dive=true, and if a Network Editor pane is open, set that pane's pwd to the node so its internal child graph is shown (a no-op when the node has no browsable interior).",
            params: vec![
                Param::req("node", NodePath, "Node path to select."),
                Param::opt("dive", Bool, "Dive the Network Editor into this node so its child graph is shown (default false)."),
            ],
        },
        ToolDef {
            name: "frame_selected",
            category: "Scene, navigation & viewport",
            description: "Frame the Scene Viewer on a node — the Shift+H 'home selected' equivalent, for precise framing in mixed-scale scenes where frame-all is useless. With node, select it first then frame it; without, frame the current selection.",
            params: vec![
                Param::opt("node", NodePath, "Node path to select and frame; omit to frame the current selection."),
            ],
        },
        ToolDef {
            name: "layout_nodes",
            category: "Scene, navigation & viewport",
            description: "Auto-arrange a network's children so freshly added nodes don't stack — the Shift+L equivalent. Reach for this when the graph is a stacked mess, nodes are overlapping / piled on top of each other, or you just want to clean up / organize / tidy / untangle the node layout. parent is the network whose children to lay out (e.g. /obj or /obj/terrain). With only `parent` this is Lay Out All. The rest of the network editor's Layout menu is in the optional arguments: `nodes` for only some of them, `op` for a direction, one line, or even steps. Moves node tiles only: no cook, no wires changed.",
            params: vec![
                Param::req("parent", NodePath, "Network node path whose children to lay out."),
                Param::opt("nodes", Str, "Only these children: names or paths (comma/JSON list). Default: all."),
                Param::opt("op", Enum(&["auto", "down", "up", "right", "left", "align_vertical", "align_horizontal", "distribute_vertical", "distribute_horizontal"]), "auto = Houdini's own layout (default). down/up = rows, inputs above outputs (down lines up the first nodes, up the last); right/left = the same in columns, inputs on the left. align_* = one column (vertical) or row (horizontal) on the first node given; distribute_* = even steps between the two outer nodes."),
                Param::opt("horizontal_spacing", Num { min: 0.0, max: 100.0 }, "Free space left and right between tiles (a tile is about 1 wide). Not for align/distribute."),
                Param::opt("vertical_spacing", Num { min: 0.0, max: 100.0 }, "Free space above and below. Not for align/distribute."),
            ],
        },
        ToolDef {
            name: "find_error_nodes",
            category: "Scene, navigation & viewport",
            description: "Read-only diagnostic: scan a subtree for nodes in an error (and optionally warning) state and report their paths, types, and messages so an AI agent can self-correct. root (default /obj) scopes the scan (root plus every descendant); a guarded cook is attempted per node so a broken node (e.g. a File SOP pointing at a missing path) surfaces as a captured error, not a raised exception. Pure introspection — no node is created, deleted, or mutated. Reach for this when you're stuck: my node errored, something broke, why isn't this working, nothing's showing up, the build failed, the graph is red — diagnose, troubleshoot, debug the graph, find the cook error, figure out what went wrong.",
            params: vec![
                Param::opt("root", NodePath, "Subtree root to scan (default /obj)."),
                Param::opt("include_warnings", Bool, "Also report nodes that only have warnings."),
            ],
        },

        // ---- scene ----
        ToolDef {
            name: "list_node_types",
            category: "Scene, navigation & viewport",
            description: "Discover / enumerate / search the available Houdini node-type palette — which operator (SOP/OBJ/LOP/DOP/COP/ROP/VOP/...) types exist by name, with per-category counts. Answers 'what node types can I create / does a node called X exist / find nodes matching Y'. category picks one context (default Sop); contains filters names by substring (e.g. 'constraint', 'height'); full returns every name in every category. For real parameter names of a given type use node_reference instead.",
            params: vec![
                Param::opt("category", Enum(&["Sop", "Object", "Driver", "Dop", "Cop", "Cop2", "Vop", "Lop", "Chop", "Top", "Shop"]), "Node context/category to list (default Sop)."),
                Param::opt("contains", Str, "Filter/search node-type names containing this substring (e.g. 'constraint')."),
                Param::opt("full", Bool, "Return every node-type name in every category (full palette dump)."),
            ],
        },
        ToolDef {
            name: "reload_node",
            category: "Scene, navigation & viewport",
            description: "Force a node to re-read its source file from disk and refresh / recook — use after a File SOP's .bgeo/.obj (or any cached file) was rewritten externally so Houdini picks up the new contents. Presses the node's reload button if it has one, otherwise forces a recook. Returns the refreshed point count when available.",
            params: vec![
                Param::req("node", NodePath, "Node path to reload / refresh / recook (typically a File SOP)."),
            ],
        },
        ToolDef {
            name: "mem",
            category: "Scene, navigation & viewport",
            description: "Report process working set + system RAM + Houdini memory + GPU VRAM (whole-card total/used/avail — the freeze-ceiling signal) for self-monitoring and memory-governed operation sizing: am I running out of memory, how much VRAM / GPU memory headroom is left, what's my memory budget, how much more can I build before it freezes. VRAM is fail-soft ('unavailable' if the GPU query fails).",
            params: vec![],
        },
        ToolDef {
            name: "viewport_optimize",
            category: "Scene, navigation & viewport",
            description: "Speed up a slow / laggy / heavy Scene Viewer by applying display-only performance levers — lower volume quality, cap scene polygon display, enable distance-based packed culling, reduce level-of-detail and antialiasing. Display quality only: NO geometry / data is changed, only how much the viewport draws (fixes low framerate / interactivity on big scenes). mode: balanced (default) or aggressive (harder cuts). Requires an open Scene Viewer (GUI). Returns which levers were applied.",
            params: vec![
                Param::opt("mode", Enum(&["balanced", "aggressive"]), "Optimization profile: balanced (default) | aggressive (stronger display cuts)."),
            ],
        },

        // ---- Batch (native meta-tool: run many ops in one call; each op individually validated) ----
        ToolDef {
            name: "batch",
            category: "Scene, navigation & viewport",
            description: "Run up to 64 tool ops in ONE call to cut per-call latency (e.g. build a node chain in a single round-trip). Each op is `{name, arguments}` and is dispatched through the EXACT same path as a direct call: schema-validated, numerics clamped, filesystem paths confined to the working directory, and audited in order. This is a convenience envelope, NOT a privilege escalation — a batch can only invoke real catalog tools (no arbitrary code, no non-catalog names) and cannot nest (an op named 'batch' is rejected). Ops run in order and continue on error unless stop_on_error=true, in which case the batch stops at the first failing op. Returns a per-op result list ({name, ok, result|error}); isError is true if any op errored.",
            params: vec![
                Param::req("ops", OpList, "Ordered list (1..64) of ops to run, each `{\"name\": \"<tool>\", \"arguments\": { ... }}`. arguments is optional (defaults to {}). Every op is validated and confined exactly as a direct call; 'batch' is not a valid op name."),
                Param::opt("stop_on_error", Bool, "If true, stop at the first op that errors and return what ran so far (default false = continue on error)."),
            ],
        },

        // ---- Capabilities (start-here orientation / discoverability pointer; offline) ----
        ToolDef {
            name: "capabilities",
            category: "Scene, navigation & viewport",
            description: "Start here — getting started, how to use this server, an overview of what it can do, orientation and first steps for a new agent. A cheap, offline orientation call: returns what this Houdini MCP server can do (its typed tool count broken down by category) plus pointers to the deeper references you can query while planning — node_reference (real node types + real parameter names), vex_reference (VEX builtins + a wrangle workflow guide; reference-only, never executes VEX), recipe_reference (canonical tool-mapped workflow recipes), and the running Houdini's local HTTP help server. Call it first when planning a task so you discover exactly which node chains and VEX are possible before building. Takes no arguments; runs offline (no Houdini session).",
            params: vec![],
        },

        // ---- Node reference (authoritative live-probed node catalog; offline, no Houdini) ----
        ToolDef {
            name: "node_reference",
            category: "Scene, navigation & viewport",
            description: "Query the authoritative live-probed Houdini 21.0.671 node reference — verified node types and their real parameter names, the source of truth for what node chains are possible. Pass node=<type> for its parameters, search=<substring> to find node types, or category=<Sop|Object|Dop|Driver|Cop|Cop2|Lop|Vop|Chop|Shop|Top> to list one (Cop = the 262 Copernicus 2D-image node types); no args returns a summary. Sibling references: vex_reference (VEX builtins), recipe_reference (tool-mapped workflows), and the running Houdini's local HTTP help server (URL from capabilities). Runs offline (no Houdini session needed) — use it while planning.",
            params: vec![
                Param::opt("node", Str, "Exact node type name -> its probed parameters (e.g. heightfield_erode::3.0)."),
                Param::opt("search", Str, "Substring to find matching node type names across categories."),
                Param::opt("category", Enum(&["Sop", "Object", "Dop", "Driver", "Cop", "Cop2", "Lop", "Vop", "Chop", "Shop", "Top"]), "List node types in one category."),
            ],
        },

        // ---- VEX reference (offline VEX docs; reference-only, never executes VEX) ----
        ToolDef {
            name: "vex_reference",
            category: "Scene, navigation & viewport",
            description: "Query the authoritative offline Houdini 21.0.671 VEX reference: 1073 builtin functions (verbatim signatures, summaries, help groups) plus a curated wrangle workflow/patterns guide. REFERENCE ONLY — this serves documentation, it never runs VEX. The executor is deliberately data-only (there is no wrangle/exec path, which would be RCE); use this to propose correct VEX *text* for the USER to paste into a wrangle node by hand (the wrangle handoff). When a task needs logic typed tools can't express (threshold breaking, cluster boundary, custom masks — recipe steps flag these as `wrangle_opportunity`), PROACTIVELY surface a wrangle: topic=surface explains WHEN to offer + the consent handshake (propose + teach; run only with user consent via set_attrib_expr+allow_attrib_expr, or hand it over to paste). Pass function=<name> for its signature(s)+summary(+guide examples), search=<substring> to find functions by name or summary, category=<group> to list one group, or topic=<key> for a guide section; no args returns a summary plus the reference-only boundary note. Sibling references: node_reference (node types + parameters), recipe_reference (tool-mapped workflows), and the running Houdini's local HTTP help server (URL from capabilities). Runs offline (no Houdini session) — use it while planning.",
            params: vec![
                Param::opt("function", Str, "Exact VEX function name -> its signature(s), summary, categories, and any matching guide examples (e.g. fit, pcopen, curlnoise)."),
                Param::opt("search", Str, "Substring to match across function names and summaries."),
                Param::opt("category", Enum(&["Arrays", "Attributes and Intrinsics", "BSDFs", "CHOP", "Channel Primitives", "Conversion", "Crowds", "File I/O", "Fuzzy Logic", "Geometry", "Half-edges", "Image Processing", "Interpolation", "Math", "Nodes", "Noise and Randomness", "Open Color IO", "Point Clouds and 3D Images", "Sampling", "Sensor Input", "Shading and Rendering", "Strings", "Subdivision Surfaces", "Tetrahedrons", "Texturing", "Transforms and Space", "Utility", "color", "dict", "displace", "filter", "groups", "hex", "light", "measure", "metaball", "normals", "particles", "usd", "volume", "weightarray"]), "List all functions in one help group."),
                Param::opt("topic", Enum(&["handoff", "surface", "contexts", "types", "core", "noise", "lookups", "groups", "patterns", "gotchas", "index", "kinefx", "curves", "matrix", "rbd", "pyro", "flip", "pops", "vellum", "crowds", "orient", "noise2", "pointclouds", "modeling", "uv", "heightfield", "attribs", "groups_adv", "vdb", "sceneprep", "solver"]), "Return a section of the curated VEX workflow guide. Fundamentals: handoff, surface, contexts, types, core, noise, lookups, groups, patterns, gotchas, index. Cookbook domains: kinefx/curves/matrix (rig, curve & matrix math); rbd/pyro/flip/pops/vellum/crowds (sim & secondary sim); orient/noise2/pointclouds (instancing & procedural distribution); modeling/uv/heightfield (geometry, UV & terrain); attribs/groups_adv/vdb (attribute, group & volume recipes); sceneprep/solver (utility/debug & solver-time feedback)."),
            ],
        },
        ToolDef {
            name: "recipe_reference",
            category: "Scene, navigation & viewport",
            description: "Canonical, tool-mapped workflow recipes — how to ACTUALLY do X with this server's tools, and the ROUTER that picks which recipe fits what you're looking at. New here? Call `capabilities` first for the data-only boundary, the build-to-a-budget governor, and the conventions these recipes assume (plant OUT_ nulls, verify each step, hand off at WIRE-ONLY / wrangle gates). Each recipe is an ordered sequence of real tools + the params that matter + per-step landmark (the OUT_* null to plant) / verify (the cheap read_geo_stats or milestone snapshot check to run) / geometry_out (the class it emits). THE FRONT DOOR: classify=<what you're looking at> ('a building', 'a facade photo', 'terrain', 'water') -> the routing table's matching lane + entry_recipe; then recipe=<entry_recipe> for the ordered steps. Also: recipe=<id> -> full steps; domain=<name> -> a domain's recipes; search=<words> (indexes step tools too, so you can find a recipe by the tool it uses); no args -> the recipe index + routing table. Read-only + offline; serves data, never actuates. Sibling references: node_reference, vex_reference, and the running Houdini's local HTTP help server (URL from capabilities).",
            params: vec![
                Param::opt("classify", Str, "What you're looking at / want to build (e.g. 'a building', 'a facade photo', 'terrain', 'water splash') -> the routing table rows (lane + entry_recipe). Empty string returns the whole routing table. START HERE."),
                Param::opt("recipe", Str, "Exact recipe id -> its full ordered steps + per-step landmark/verify/geometry_out + key params + tips (e.g. flip_splash, image_to_3d_spine, model_hardsurface_kit)."),
                Param::opt("domain", Str, "List the recipes in one domain (brief). Domains: flip, pyro, rbd, procedural, material, terrain, vellum, modeling, ocean, capture (see the index's `domains`)."),
                Param::opt("search", Str, "Words to match across recipe id/title/summary/classify + the step tool names + tool_manifest: rows with the whole phrase, else the ones with most of its words, best first. Also indexes gated-capability opportunity signals — search 'render'/'solver'/'vop'/'wrangle'/'opportunity' to surface recipe steps that carry a *_opportunity handoff (where the AI should proactively offer a WIRE-ONLY render/ROP, a deferred solver, a VOP graph, or a consented safe-VEX wrangle)."),
            ],
        },

        // ---- handlers/look.py ----
        ToolDef {
            name: "viewport_display",
            category: "Scene, navigation & viewport",
            description: "Toggle Scene Viewer display/analysis overlays (point markers, point/prim/vertex normals, point/prim numbers, point positions, point trails) so a snapshot/capture_ui screenshot reads for geometry analysis. All params optional Bool; only supplied ones change, the rest are left untouched. Returns {applied, skipped} so the caller knows which toggles took on this build.",
            params: vec![
                Param::opt("points", Bool, "Show point markers."),
                Param::opt("point_normals", Bool, "Show point normals (N)."),
                Param::opt("prim_normals", Bool, "Show primitive normals."),
                Param::opt("point_numbers", Bool, "Show point numbers."),
                Param::opt("prim_numbers", Bool, "Show primitive numbers."),
                Param::opt("point_trails", Bool, "Show point trails."),
                Param::opt("point_positions", Bool, "Show point positions."),
                Param::opt("vertex_normals", Bool, "Show vertex normals."),
                Param::opt("lights", Bool, "Display light/camera geometry in the viewport (best-effort; reported in skipped if unsupported on this build)."),
            ],
        },

        // ---- handlers/analysis.py ----
        ToolDef {
            name: "read_geo_stats",
            category: "Scene, navigation & viewport",
            description: "Read back structured geometry statistics of a node — point/primitive/vertex counts, bounding box (min/max/size/center), and the full list of point/prim/vertex/detail attributes with their types — via fast intrinsics (safe on multi-GB point clouds; no per-point Python loop). The inspect/measure tool to check what geometry and attributes a node actually produces: how big is this geometry, what's the point / primitive / vertex count, how heavy or dense is this, is this too dense, how large is the mesh. Accepts a SOP or an OBJ with a display SOP. include_prim_types adds a per-primitive-type histogram.",
            params: vec![
                Param::req("node", NodePath, "SOP path, or an OBJ with a display SOP, to inspect."),
                Param::opt("include_prim_types", Bool, "Include a per-prim-type count histogram (capped at 500k prims)."),
            ],
        },

        // ---- scene assembly / prep (NEW lane) ----
        ToolDef {
            name: "object_merge",
            category: "Scene, navigation & viewport",
            description: "Reference / import / pull one or many other SOP or OBJ geometry streams into a network BY PATH, WITHOUT copying the geometry — the large-scene, venue, and multi-object assembly primitive (bring many objects together / combine / gather / instance geometry from elsewhere in the scene, survives huge scenes because nothing is duplicated). Creates an object_merge SOP. sources = one or more source node paths (comma-separated or JSON list). dest = an existing SOP network / geo OBJ to build inside; omit to create a fresh /obj geo named `name` (fails on name collision). xformtype controls the space of the merged geo: none (source's own local space) | local (Into This Object) | object (into the space of xformpath). pack=true packs each source into a packed primitive for flat-memory assembly. group restricts each source to a named group. viewportlod sets display economy (full/points/box/centroid/hidden). Returns the node path and resolved sources.",
            params: vec![
                Param::req("sources", Str, "Source node path(s) to reference/import/merge (comma-separated or JSON list; no list Kind exists)."),
                Param::opt("dest", NodePath, "Existing SOP network / geo OBJ to build inside (else a fresh /obj geo named `name` is created; fails on collision)."),
                Param::opt("xformtype", Enum(&["none", "local", "object"]), "Space of the merged geo: none (source local) | local (Into This Object) | object (into xformpath's space)."),
                Param::opt("xformpath", NodePath, "Reference object whose space to merge into, when xformtype=object."),
                Param::opt("pack", Bool, "Pack each source into a packed primitive (flat-memory assembly of large scenes)."),
                Param::opt("group", Str, "Restrict each source to this primitive/point group."),
                Param::opt("viewportlod", Enum(&["full", "points", "box", "centroid", "hidden"]), "Viewport display level of detail (display economy for heavy assemblies)."),
                Param::opt("name", Str, "Node / new-geo name."),
            ],
        },
        ToolDef {
            name: "subnet_organize",
            category: "Scene, navigation & viewport",
            description: "Organize / tidy / clean up the node graph (data-only, no cook, no geometry change): op=collapse boxes a set of sibling nodes into a subnet (group nodes together); op=create makes an empty subnet container; op=tag labels a node with a network-editor color, a comment/note, and/or a user-data key/value so an assembled graph is navigable and readable. This is the network-editor equivalent of coloring/labeling the NODES (unlike set_color which colors geometry). collapse needs `nodes` all sharing one parent; create needs `parent`; tag needs `node`.",
            params: vec![
                Param::opt("op", Enum(&["collapse", "create", "tag"]), "Operation (default tag)."),
                Param::opt("nodes", Str, "collapse: sibling node paths (comma/JSON list)."),
                Param::opt("parent", NodePath, "create: network to create the subnet in."),
                Param::opt("node", NodePath, "tag: node to tag."),
                Param::opt("color", NumVec { len: 3 }, "tag: network-editor node color [r,g,b] in 0..1."),
                Param::opt("comment", Str, "tag: node comment (shown when set)."),
                Param::opt("user_key", Str, "tag: user-data key."),
                Param::opt("user_value", Str, "tag: user-data value."),
                Param::opt("name", Str, "collapse/create: subnet name."),
            ],
        },
        ToolDef {
            name: "matchsize",
            category: "Scene, navigation & viewport",
            description: "Fit / resize / rescale / reposition / align a geometry input to match a reference bounding box or an explicit target size — the typed 'drop this asset into the scene at the right size and position' / 'normalize / snap-to-bounds' node (matchsize SOP). Provide EITHER reference (a node whose bounding box to match — wired as the 2nd input; cross-network references are auto-bridged with an object_merge) OR size [x,y,z] (an explicit target size). justify sets alignment on all axes: none|min|center|max (e.g. center to origin, min to sit on the ground). doscale scales to match, uniformscale fits uniformly vs stretch-to-fill, dotranslate moves to align. group restricts which part of the input defines the source bbox. Cooks once to realize; returns the node path.",
            params: vec![
                Param::req("input", NodePath, "SOP geometry to move / resize / rescale / fit."),
                Param::opt("reference", NodePath, "Node whose bounding box to match (wired as the 2nd input; justifytarget=input)."),
                Param::opt("size", NumVec { len: 3 }, "Explicit target size [x,y,z] to fit to (justifytarget=explicit)."),
                Param::opt("justify", Enum(&["none", "min", "center", "max"]), "Alignment applied to all axes: none|min|center|max (default center)."),
                Param::opt("doscale", Bool, "Scale the input to match the target (default true)."),
                Param::opt("uniformscale", Bool, "Uniform fit (preserve proportions) vs non-uniform stretch-to-fill (default true)."),
                Param::opt("dotranslate", Bool, "Translate the input to align it (default true)."),
                Param::opt("group", Str, "Restrict the source bounding box to this input group (prim/point pattern)."),
                Param::opt("target", Enum(&["origin", "input", "explicit", "auto"]), "Override justifytarget explicitly (origin|input|explicit|auto)."),
                Param::opt("name", Str, "Node name."),
            ],
        },
        ToolDef {
            name: "scene_assemble",
            category: "Scene, navigation & viewport",
            description: "One-call staged multi-piece scene assembly / composition macro (the venue-portfolio primitive): build a whole navigable assembled scene from many source geometries in a single fresh /obj geo. For each piece it object_merges (packed) the source, optionally places it (per-piece translate t / rotate r / scale s literals) and/or fits it to a reference node's bbox (match), colors + names its network node so the graph is navigable, and optionally assigns a per-piece basecolor material; then merges all pieces into one stream. Optionally stages the merged result to a USD component (to_usd). Built, never auto-rendered — the caller fires any render/export. `pieces` is a JSON array (no object-array Kind exists).",
            params: vec![
                Param::req("name", Str, "Name for the new /obj geometry holding the assembled scene (must not exist)."),
                Param::req("pieces", Str, "JSON array of piece objects: {path (req), t?[3] translate, r?[3] rotate, s?([3]|scalar) scale, match?(node path to fit bbox to), color?[3] node color, material?[3] basecolor, justify?}."),
                Param::opt("to_usd", Bool, "Also stage the merged result to a USD component prim (handoff-ready)."),
                Param::opt("usd_path", Str, "USD stage prim prefix / path when to_usd (default /<name>)."),
            ],
        },

        // ---- control surface: viewport interaction & operator feedback (GUI-only) ----
        ToolDef {
            name: "viewport_snap",
            category: "Scene, navigation & viewport",
            description: "Set / configure Scene Viewer SNAPPING — snap-to-grid, snap to points / prims / geometry / templates / other objects / guides / drawables. `mode` sets the overall snap mode; the per-target `to_*` bools pick what it locks onto. Only supplied params change; at least one required. GUI-only (drives the interactive Scene Viewer). Returns {applied, snapping_mode}.",
            params: vec![
                Param::opt("mode", Enum(&["off", "grid", "prim", "point", "multi"]), "Overall snapping mode."),
                Param::opt("to_geometry", Bool, "Snap to current geometry."),
                Param::opt("to_templates", Bool, "Snap to templated geometry."),
                Param::opt("to_other_objects", Bool, "Snap to other objects."),
                Param::opt("to_guides", Bool, "Snap to guides."),
                Param::opt("to_drawables", Bool, "Snap to drawables."),
            ],
        },
        ToolDef {
            name: "view_message",
            category: "Scene, navigation & viewport",
            description: "Show / flash / display an operator-facing message (notification, on-screen toast, status-line prompt) in the Scene Viewer — the watched-crew UX for telling the human what the agent is doing. type=flash is a transient overlay (duration s); type=prompt sets the persistent status-line prompt at a severity level. Text is display-only (control chars stripped, capped 200) — never evaluated. GUI-only. Returns the shown text + type (+ duration or level).",
            params: vec![
                Param::req("message", Str, "The text to display (<=200 chars; control chars stripped)."),
                Param::opt("type", Enum(&["flash", "prompt"]), "flash = transient overlay (default); prompt = status line."),
                Param::opt("duration", Num { min: 0.1, max: 10.0 }, "Flash duration in seconds (flash only; default 1.0)."),
                Param::opt("level", Enum(&["prompt", "message", "warning", "error"]), "Prompt severity (prompt only; default message)."),
            ],
        },
        ToolDef {
            name: "home_view",
            category: "Scene, navigation & viewport",
            description: "Home / reset / recenter / frame-all the current viewport to the default view DIRECTION for a target (all | selected | grid | non_templated) — distinct from frame_selected, which reframes but KEEPS the current view direction. GUI-only. Returns {homed}.",
            params: vec![
                Param::opt("target", Enum(&["all", "selected", "grid", "non_templated"]), "What to home to (default all)."),
            ],
        },
        ToolDef {
            name: "save_view_to_camera",
            category: "Scene, navigation & viewport",
            description: "Bake / save the current interactive viewport view (transform + lens settings) INTO a camera OBJ node — 'save view to camera' / create-a-camera-from-this-view. Optionally lock the viewport to that camera afterward. GUI-only. Returns {saved_to, locked}.",
            params: vec![
                Param::req("camera", NodePath, "Target camera OBJ node path (must exist)."),
                Param::opt("lock", Bool, "Lock the viewport to its camera after saving."),
            ],
        },
        ToolDef {
            name: "construction_plane",
            category: "Scene, navigation & viewport",
            description: "Show / hide / resize the Scene Viewer construction-plane GRID — visibility, cell size, cell count, cells-per-ruler-line. Only supplied params change; at least one required. GUI-only. Returns {applied}.",
            params: vec![
                Param::opt("visible", Bool, "Show/hide the construction grid."),
                Param::opt("cell_size", Num { min: 0.001, max: 1_000_000.0 }, "Grid cell size (>0)."),
                Param::opt("cells", Int { min: 1, max: 100_000 }, "Number of cells."),
                Param::opt("cells_per_ruler", Int { min: 1, max: 100_000 }, "Cells per ruler line."),
            ],
        },
        ToolDef {
            name: "ui_reference",
            category: "Scene, navigation & viewport",
            description: "Read-only control-surface discoverability / help (sibling of node_reference/vex_reference): DISCOVER the control-surface tools + confirmed enum tokens, and — when a GUI is live — READ the current drivable-UI state (snapping mode, construction-plane visibility, viewer state name, desktop names). Never actuates. Returns the requested reference sections (tools | enums | live | all).",
            params: vec![
                Param::opt("topic", Enum(&["tools", "enums", "live", "all"]), "Narrow the reference: tools | enums | live | all (default all)."),
            ],
        },

        // ---- control surface: pane / desktop / nav + read-only hotkey reference (GUI-only) ----
        ToolDef {
            name: "switch_desktop",
            category: "Scene, navigation & viewport",
            description: "Switch / activate a DESKTOP (workspace / saved pane layout — Build, Animate, Solaris, …) by name. Resolves against the live hou.ui.desktops() set (existing-name allowlist only — no layout is created). GUI-only. Returns {current_desktop, available} (the full desktop list).",
            params: vec![
                Param::req("desktop", Str, "Name of an existing desktop to activate (see the 'available' list returned)."),
            ],
        },
        ToolDef {
            name: "pane_focus_node",
            category: "Scene, navigation & viewport",
            description: "Jump / navigate / point a path-based pane (parm | network | scene) AT a node (quick-nav) — makes it the pane's current node; for network you may also dive into the node's own network. Navigates only, authors nothing. GUI-only. Returns {pane, current_node, dived}.",
            params: vec![
                Param::req("node", NodePath, "Node to focus the pane on (must exist)."),
                Param::opt("pane", Enum(&["parm", "network", "scene"]), "Which path-based pane (default parm)."),
                Param::opt("dive", Bool, "For network: also dive the editor into the node's own network."),
            ],
        },
        ToolDef {
            name: "pane_pin",
            category: "Scene, navigation & viewport",
            description: "Pin / unpin (or set the link group of) a path-based pane so it STOPS following selection — freeze the parm/network/scene pane on the current node. Supply either pin (bool) or link_group. GUI-only. Returns the resulting pin / link-group state.",
            params: vec![
                Param::opt("pane", Enum(&["parm", "network", "scene"]), "Which path-based pane (default parm)."),
                Param::opt("pin", Bool, "True pins; False returns to Follow-Selection."),
                Param::opt("link_group", Enum(&["FollowSelection", "Pinned", "Group1", "Group2", "Group3", "Group4", "Group5", "Group6", "Group7", "Group8", "Group9"]), "Set the pane's link group."),
            ],
        },
        ToolDef {
            name: "pane_tab",
            category: "Scene, navigation & viewport",
            description: "Open / create / close / switch / clone / retype pane TABS by type (data-only) — add a Network Editor / Parameters / Spreadsheet / Details tab, close one, or make one current; op=float opens a new floating panel (the Alt+Shift+W window) that can hold several tabs, e.g. the network and the 3D view, and that capture_ui can picture on its own (floating_panel). op=query lists valid paneTabType tokens + the current tabs (run FIRST to discover pane ids/types); create/set_type/current/clone/close act on the target pane. Creating a tab uses a built-in type only (no Python Panel authoring). GUI-only. Returns the op result (query: types + tab list; create: the new tab; else the acted-on pane).",
            params: vec![
                Param::opt("op", Enum(&["query", "create", "float", "set_type", "current", "clone", "close"]), "Operation (default query)."),
                Param::opt("type", Str, "paneTabType token (required for create/float/set_type; run op=query for the valid set)."),
                Param::opt("pane_id", Int { min: 0, max: 100_000 }, "Target pane id from Pane.id() (default = the pane hosting the Network Editor)."),
                Param::opt("tab", Str, "Tab name from op=query: the tab to act on for set_type/current/clone/close (default = the pane's current tab)."),
            ],
        },
        ToolDef {
            name: "pane_layout",
            category: "Scene, navigation & viewport",
            description: "Split / maximize / restore / arrange the PANE layout of the current desktop (reversible session-UI) — split a pane horizontally or vertically, maximize it, or restore. Target by pane_id (default = the pane hosting the Network Editor). GUI-only. Returns {op, pane_id} (+ new_pane_id on a split, is_maximized on maximize/restore).",
            params: vec![
                Param::req("op", Enum(&["split_h", "split_v", "maximize", "restore"]), "Layout operation."),
                Param::opt("pane_id", Int { min: 0, max: 100_000 }, "Target pane id (default = the pane hosting the Network Editor). Split returns new_pane_id."),
            ],
        },
        ToolDef {
            name: "network_navigate",
            category: "Scene, navigation & viewport",
            description: "Navigate / jump / dive the Network Editor through the node graph — dive into a network (path), select + make a node current (current_node), and/or frame the selection (frame). At least one of path/current_node/frame required; navigation only, authors nothing. GUI-only. Returns what was done + the editor's resulting pwd.",
            params: vec![
                Param::opt("path", NodePath, "Dive the editor into this network (setPwd)."),
                Param::opt("current_node", NodePath, "Select + make this node current."),
                Param::opt("frame", Bool, "Frame the selection afterward."),
                Param::opt("tab", Str, "Name of the network editor tab to drive, e.g. one in a floating panel (names: pane_tab op=query). Default: the desktop's own."),
            ],
        },
        ToolDef {
            name: "hotkey_reference",
            category: "Scene, navigation & viewport",
            description: "Read-only default-hotkey / keyboard-shortcut map reader from hou.hotkeys (sibling of vex_reference/node_reference) — look up / find keyboard shortcuts: context → command → assigned keys + human label, with an optional search filter or category mode. Never actuates and never mutates hotkey config. GUI-session-only (hou.hotkeys is part of the UI layer). Returns the matching command/key entries.",
            params: vec![
                Param::opt("context", Str, "Root context symbol to walk (default 'h' = all of Houdini)."),
                Param::opt("category", Str, "List a hotkey category (commandsInCategory) instead of a tree walk."),
                Param::opt("search", Str, "Case-insensitive filter over symbol/label/keys."),
                Param::opt("unassigned", Bool, "Include commands with no key bound (default: mapped only)."),
                Param::opt("max", Int { min: 1, max: 6000 }, "Entry cap (default 1500)."),
            ],
        },

        // ---- control surface: node flags/org + viewport appearance (inspection) ----
        ToolDef {
            name: "set_node_flags",
            category: "Scene, navigation & viewport",
            description: "Set / toggle NODE FLAGS on one node — display, render, template, bypass, lock, soft-lock, highlight, debug, visible, xray, display-comment, descriptive-name — via setGenericFlag. Only supplied flags change; an inapplicable flag is reported per-flag (in `errors`), not fatal. Works on any node (no GUI needed). Returns the applied flags with read-back + any per-flag errors.",
            params: vec![
                Param::req("node", NodePath, "Target node path."),
                Param::opt("display", Bool, "Display flag."),
                Param::opt("render", Bool, "Render flag."),
                Param::opt("template", Bool, "Template flag."),
                Param::opt("selectable_template", Bool, "Selectable (selectable-template) flag."),
                Param::opt("bypass", Bool, "Bypass flag."),
                Param::opt("lock", Bool, "Lock flag."),
                Param::opt("soft_lock", Bool, "Soft-lock flag."),
                Param::opt("highlight", Bool, "Highlight flag."),
                Param::opt("debug", Bool, "Debug/visualize flag."),
                Param::opt("visible", Bool, "Visible flag."),
                Param::opt("xray", Bool, "X-ray flag."),
                Param::opt("display_comment", Bool, "Show the node comment."),
                Param::opt("display_descriptive_name", Bool, "Show the descriptive name."),
            ],
        },
        ToolDef {
            name: "node_organize",
            category: "Scene, navigation & viewport",
            description: "Organize / tidy / arrange / label / color-code ONE node in the network — set its color, node SHAPE, comment (display-only text), name (rename), and network POSITION. Only supplied fields change; text is never evaluated. (To auto-arrange / lay out a whole network graph, use layout_nodes.) Works on any node (no GUI needed). Returns the applied fields with read-back.",
            params: vec![
                Param::req("node", NodePath, "Target node path."),
                Param::opt("color", NumVec { len: 3 }, "RGB color [r,g,b], each 0..1."),
                Param::opt("shape", Str, "Node-shape token (e.g. circle/rect/oval/star/diamond; invalid tokens rejected with the valid list)."),
                Param::opt("comment", Str, "Display-only comment text (<=200, control chars stripped)."),
                Param::opt("show_comment", Bool, "Also turn on the DisplayComment flag so the comment renders."),
                Param::opt("name", Str, "Rename the node (sanitized to a valid identifier, made unique)."),
                Param::opt("position", NumVec { len: 2 }, "Network-editor position [x,y]."),
            ],
        },
        ToolDef {
            name: "viewport_appearance",
            category: "Scene, navigation & viewport",
            description: "Set GeometryViewport display / inspection / shading settings so geometry is VISIBLE for the visual-acceptance / screenshot loop — shading/display mode (wireframe · shaded · flat · matcap · hidden-line · bounding-box), show point/prim/vertex markers · normals · numbers, backface removal, textures, ambient occlusion, color scheme, lighting. Only supplied params change. GUI-only. Returns {applied}.",
            params: vec![
                Param::opt("display_mode", Str, "Shading/display mode: wireframe | shaded (smooth) | wire_shaded | flat | flat_wire | matcap | hidden_line_invisible | bounding_box (exact glShadingType members also accepted)."),
                Param::opt("point_markers", Str, "Point marker visibility: always | around_pointer | selected | under_pointer (or true=always)."),
                Param::opt("point_normals", Str, "Point normal visibility (see point_markers tokens)."),
                Param::opt("point_numbers", Str, "Point number visibility (see point_markers tokens)."),
                Param::opt("prim_normals", Str, "Primitive normal visibility (see point_markers tokens)."),
                Param::opt("prim_numbers", Str, "Primitive number visibility (see point_markers tokens)."),
                Param::opt("vertex_normals", Str, "Vertex normal visibility (see point_markers tokens)."),
                Param::opt("vertex_numbers", Str, "Vertex number visibility (see point_markers tokens)."),
                Param::opt("boundary", Str, "Boundary display: off | on | view3d | viewuv."),
                Param::opt("remove_backfaces", Bool, "Remove backfaces."),
                Param::opt("textures", Bool, "Display textures."),
                Param::opt("ambient_occlusion", Bool, "Ambient occlusion."),
                Param::opt("ortho_grid", Bool, "Display the ortho grid."),
                Param::opt("hulls_only", Bool, "Show hulls only."),
                Param::opt("xray", Bool, "X-ray drawing."),
                Param::opt("color_scheme", Str, "Viewport color scheme: dark | dark_grey | grey | light."),
                Param::opt("lighting", Str, "Lighting: off | headlight | normal | high_quality | high_quality_with_shadows."),
                Param::opt("headlight_intensity", Num { min: 0.0, max: 10.0 }, "Headlight intensity."),
                Param::opt("display_set", Str, "Which display set the display_mode/visualizers target: display_model (default) | current_model | ghost_object | scene_object | selected_object | template_model."),
            ],
        },
        ToolDef {
            name: "viewport_layout",
            category: "Scene, navigation & viewport",
            description: "Set the Scene Viewer's viewport LAYOUT — how the pane splits into viewports (single | quad | double | triple variants). Distinct from viewport_optimize (which tunes terrain draw). GUI-only. Returns the resulting layout token.",
            params: vec![
                Param::req("layout", Str, "Layout: single | quad | double_side | double_stack | triple_bottom_split | triple_left_split | quad_bottom_split | quad_left_split."),
                Param::opt("single", Int { min: -1, max: 3 }, "Which viewport is the 'single' one (-1 = default)."),
            ],
        },
        ToolDef {
            name: "enter_state",
            category: "Scene, navigation & viewport",
            description: "Enter / activate one of the five FIXED built-in Scene Viewer tool states by name (data-only by construction) — view (look-around) | translate | rotate | scale (transform-handle states) | current_node (the current node's own tool state). Each token maps to a dedicated no-argument hou.SceneViewer.enter*State() method — no name string is ever passed to HOM, so an arbitrary or user-registered (code-backed) viewer state cannot be named. GUI-only. Returns the state entered + the viewer's current-state name.",
            params: vec![
                Param::req("state", Enum(&["view", "translate", "rotate", "scale", "current_node"]), "Built-in state: view (look-around) | translate | rotate | scale (transform-handle states) | current_node (the current node's own tool state)."),
            ],
        },

        // ---- handlers/mixed_finisher_w12.py ----
        ToolDef {
            name: "rivet",
            category: "Scene, navigation & viewport",
            description: "Create a Rivet OBJ (rivet) — a transform locked to a point/primitive on a deforming surface (the classic 'stick a prop to an animated mesh' attach). Data-only OBJ generator; NO select-script / material param. Fails on name collision.",
            params: vec![
                Param::opt("name", Str, "New /obj object name (fails if it already exists)."),
                Param::opt("rivet_geo", NodePath, "Rivet Geometry SOP path to attach to."),
                Param::opt("point_group", Str, "Point group restricting the attach point."),
                Param::opt("use_point_attribs", Bool, "Orient the rivet frame from point vector attributes."),
                Param::opt("x_attrib", Str, "X-axis point attribute name (when use_point_attribs)."),
                Param::opt("z_attrib", Str, "Z-axis point attribute name (when use_point_attribs)."),
                Param::opt("t", NumVec { len: 3 }, "Translate [x,y,z]."),
                Param::opt("r", NumVec { len: 3 }, "Rotate [x,y,z] degrees."),
                Param::opt("s", NumVec { len: 3 }, "Scale [x,y,z]."),
                Param::opt("scale", Num { min: 0.0, max: 10_000.0 }, "Uniform scale."),
            ],
        },
        ToolDef {
            name: "sticky",
            category: "Scene, navigation & viewport",
            description: "Create a Sticky OBJ (sticky) — a transform pinned to a UV coordinate on a surface, so it slides with the surface as it deforms. Data-only OBJ generator; NO select-script / material param. Fails on name collision.",
            params: vec![
                Param::opt("name", Str, "New /obj object name (fails if it already exists)."),
                Param::opt("sticky_geo", NodePath, "Sticky Geometry SOP path to attach to."),
                Param::opt("attribute", Str, "UV attribute name."),
                Param::opt("uv", NumVec { len: 2 }, "Attach UV coordinate [u,v]."),
                Param::opt("rotation", Num { min: -3600.0, max: 3600.0 }, "Twist rotation (degrees)."),
                Param::opt("orient", Bool, "Orient to the surface normal."),
                Param::opt("fetch_world", Bool, "Fetch the surface world transform."),
                Param::opt("t", NumVec { len: 3 }, "Translate offset [x,y,z]."),
                Param::opt("r", NumVec { len: 3 }, "Rotate offset [x,y,z] degrees."),
                Param::opt("s", NumVec { len: 3 }, "Scale [x,y,z]."),
                Param::opt("scale", Num { min: 0.0, max: 10_000.0 }, "Uniform scale."),
            ],
        },
        ToolDef {
            name: "blend_sticky",
            category: "Scene, navigation & viewport",
            description: "Create a Blend Sticky OBJ (blendsticky) — a Sticky whose position is a weighted BLEND of several source sticky objects (parent the source stickies to it). Per-source weights are a viewport multiparm left at default. Fails on name collision.",
            params: vec![
                Param::opt("name", Str, "New /obj object name (fails if it already exists)."),
                Param::opt("attribute", Str, "UV attribute name."),
                Param::opt("orient", Bool, "Orient to the surface normal."),
                Param::opt("fetch_world", Bool, "Fetch the surface world transform."),
                Param::opt("t", NumVec { len: 3 }, "Translate offset [x,y,z]."),
                Param::opt("r", NumVec { len: 3 }, "Rotate offset [x,y,z] degrees."),
                Param::opt("s", NumVec { len: 3 }, "Scale [x,y,z]."),
                Param::opt("scale", Num { min: 0.0, max: 10_000.0 }, "Uniform scale."),
            ],
        },
    ]
}
