//! Parameters and keyframes.
//!
//! Python side: `handlers/parms.py`.

use super::schema::Kind::*;
use super::schema::{Param, ToolDef};

pub(super) fn tools() -> Vec<ToolDef> {
    vec![
        // ---- parameters: literal-only get/set (set_parm bends the no-exec stance — see handlers/parms.py) ----
        ToolDef {
            name: "set_parm",
            category: "Parameters",
            description: "Set / write / drive one node parameter to a LITERAL value (literal-only, never an expression) — the safe, data-only counterpart to a generic parm setter. Handles float / int / toggle / string / menu parms and a single component of a parm tuple (via `parm` + `index`). REFUSES code-carrying parms (Python-SOP code, wrangle snippets, ROP/render scripts, callback/button parms — caught by name AND parm-template inspection), expression-language string values (backtick / op: / $), and unsettable parm types. File-path (FileReference) parm values are CONFINED to the working directory — a path escaping it is rejected. Clears keyframes then parm.set(); NEVER setExpression. Returns the stored value, the resolved parm type, and whether it read back as an expression / keyframed (proving it stuck as a plain literal).",
            params: vec![
                Param::req("node", NodePath, "Node owning the parameter."),
                Param::req("parm", Str, "Parameter/component name (e.g. 'tx', 'group', 'file')."),
                Param::req("value", Str, "Literal value; coerced to the parm's type (float/int/toggle 0|1|true|false/string/menu token). Expression-language strings are rejected."),
                Param::opt("index", Int { min: 0, max: 1000 }, "Component index when addressing a parm tuple by its tuple name (e.g. parm='t', index=0 → tx)."),
            ],
        },
        ToolDef {
            name: "get_parm",
            category: "Parameters",
            description: "Read / get / inspect one node parameter value (read-only, data-only): returns the evaluated value, the raw / unexpanded value, the parm type, whether it currently holds an expression or keyframes (with the expression string), and whether it is a denied code parm (so an injected expression is visible). Never writes.",
            params: vec![
                Param::req("node", NodePath, "Node owning the parameter."),
                Param::req("parm", Str, "Parameter/component name."),
                Param::opt("index", Int { min: 0, max: 1000 }, "Component index for a parm tuple."),
            ],
        },
        ToolDef {
            name: "set_keyframe",
            category: "Parameters",
            description: "Set / add one keyframe to animate a numeric parm at a frame with a LITERAL numeric value + an optional allowlisted interpolation (constant / linear / bezier / ease / …) — literal-value animation for float / int / toggle / menu parms. REFUSES code-carrying parms, string parms, non-numeric / expression-looking values, and any interpolation token outside the fixed allowlist — the caller never supplies an expression string. Returns the stored keyframe (frame, value, interpolation) read back from the parm.",
            params: vec![
                Param::req("node", NodePath, "Node owning the parameter."),
                Param::req("parm", Str, "Parameter/component name (e.g. 'tx')."),
                Param::req("frame", Num { min: -100_000.0, max: 100_000.0 }, "Frame number (non-integer allowed)."),
                Param::req("value", Num { min: -1_000_000_000.0, max: 1_000_000_000.0 }, "Literal numeric value (coerced to the parm type)."),
                Param::opt("interpolation", Enum(&["constant", "linear", "cubic", "bezier", "quintic", "ease", "easein", "easeout", "qlinear", "spline"]), "Interpolation (default bezier)."),
                Param::opt("index", Int { min: 0, max: 1000 }, "Component index for a parm tuple."),
            ],
        },
        ToolDef {
            name: "delete_keyframes",
            category: "Parameters",
            description: "Remove / clear / delete keyframes on a parm so it returns to a static literal value (un-animate). With no start/end, removes ALL keyframes; with a range, removes keyframes whose frame is in [start, end] (inclusive). Returns the removed frames, the remaining frames, and the resulting static value.",
            params: vec![
                Param::req("node", NodePath, "Node owning the parameter."),
                Param::req("parm", Str, "Parameter/component name."),
                Param::opt("start", Num { min: -100_000.0, max: 100_000.0 }, "Range start frame (inclusive)."),
                Param::opt("end", Num { min: -100_000.0, max: 100_000.0 }, "Range end frame (inclusive)."),
                Param::opt("index", Int { min: 0, max: 1000 }, "Component index for a parm tuple."),
            ],
        },
        ToolDef {
            name: "list_keyframes",
            category: "Parameters",
            description: "Read-only list of a parm's keyframes / animation — each keyframe's frame, literal value, and interpolation string (e.g. 'bezier()'), so an agent can inspect the animation. Data-only; never writes.",
            params: vec![
                Param::req("node", NodePath, "Node owning the parameter."),
                Param::req("parm", Str, "Parameter/component name."),
                Param::opt("index", Int { min: 0, max: 1000 }, "Component index for a parm tuple."),
            ],
        },
    ]
}
