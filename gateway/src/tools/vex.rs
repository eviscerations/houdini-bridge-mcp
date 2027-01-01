//! The one tool that takes VEX, checked against an allowlist before it runs.
//!
//! Python side: `handlers/vexwrangle.py`.

use super::schema::Kind::*;
use super::schema::{Param, ToolDef};

pub(super) fn tools() -> Vec<ToolDef> {
    vec![
        ToolDef {
            name: "set_attrib_expr",
            category: "VEX (validated safe-VEX)",
            description: "Run a safe VEX snippet on geometry attributes via a wrangle carrying a VALIDATED safe-VEX attribute snippet — the ONLY code-text lane in the bridge. The snippet is validated against a SAFE SUBSET (always halts, call-allowlisted, no file / node / host / network reach; bounded `for` / `foreach` loops need allow_attrib_loops in arm.json, `while` / `do` are never accepted); the EXECUTOR validates it allowlist-first BEFORE it is ever set on the wrangle, and arbitrary code is REJECTED — a human-in-the-loop guarantee, not a bypassable pre-check. DEFAULT-OFF (executor-enforced): requires allow_attrib_expr in arm.json. wrangle_type picks either a SOP wrangle (attribute / point / volume / KineFX-rig / deformation) or a DOP-native wrangle (popwrangle / gasfieldwrangle / geometrywrangle) — the SAME validated snippet, different node context. For a SOP type, dop_target instead places an attribwrangle inside a sopsolver for per-frame constraint work (RBD breaking); for a DOP type, dop_target is the dopnet the wrangle is created in. Powerful but bounded, not arbitrary code.",
            params: vec![
                Param::opt("target", NodePath, "SOP to wire the wrangle after (required for a SOP wrangle_type unless dop_target is set)."),
                Param::opt("wrangle_type", Enum(&["attribwrangle", "pointwrangle", "volumewrangle", "kinefx::rigattribwrangle", "deformationwrangle", "popwrangle", "gasfieldwrangle", "geometrywrangle"]), "Wrangle node type (default attribwrangle). The last three are DOP-native (require dop_target)."),
                Param::opt("run_over", Enum(&["points", "prims", "vertices", "detail", "numbers"]), "Run-over class (default points; applied where the node exposes it — ignored by popwrangle/gasfieldwrangle which have a fixed run-over)."),
                Param::opt("group", Str, "Element group to run over (popwrangle auto-enables its use-group toggle when set)."),
                Param::opt("group_type", Enum(&["guess", "points", "prims", "edges", "vertices"]), "Group type."),
                Param::req("outputs", Str, "Comma-separated attribute names the snippet may WRITE (the write-gate allowlist; any write outside this set is rejected)."),
                Param::req("code", VexSnippet { profile: "attrib_v1" }, "The safe-VEX attribute snippet. Executor-validated (allowlist-first, always halts, no I/O) before it is set."),
                Param::opt("name", Str, "Node name (creators fail on collision)."),
                Param::opt("dop_target", NodePath, "A dopnet. For a SOP wrangle_type: place an attribwrangle inside a sopsolver for per-frame constraint work. For a DOP wrangle_type (popwrangle/gasfieldwrangle/geometrywrangle): the dopnet the wrangle is created in (required)."),
                Param::opt("wire_to", NodePath, "Optional. For a DOP wrangle_type, a node inside dop_target to feed this wrangle's first input (e.g. a solver microsolver chain). Omitted = placed standalone in the dopnet. Ignored for SOP types."),
            ],
        },
    ]
}
