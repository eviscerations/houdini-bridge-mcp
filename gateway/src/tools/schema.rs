//! The types every tool is declared with, and the checks every call must pass.
//!
//! A `ToolDef` declares its parameters as typed `Param`s. From that one declaration come both the
//! `inputSchema` a client sees and the validation a call goes through before it reaches the executor.

use anyhow::{bail, Result};
use serde_json::{json, Map, Value};
use std::path::Path;

/// One parameter's type and validation rule. The kind drives schema generation and clamping.
pub enum Kind {
    /// Free-ish string (node name, keyword). Non-empty when required.
    Str,
    /// A node path inside Houdini (e.g. `/obj/foo/OUT`) — a string, not a filesystem path.
    NodePath,
    /// A filesystem path — `realpath`-confined to the working dir. `write` allows a not-yet-existing
    /// leaf (the parent chain is still confined); read requires the file to resolve under the root.
    FsPath { write: bool },
    Int { min: i64, max: i64 },
    Num { min: f64, max: f64 },
    Bool,
    /// Fixed choice set (menu tokens, modes).
    Enum(&'static [&'static str]),
    /// A fixed-length numeric tuple, e.g. a color `[r,g,b]` or translate `[x,y,z]`.
    NumVec { len: usize },
    /// A list of tool ops for the native `batch` meta-tool: an array (1..=64) of `{name, arguments?}`
    /// objects. This Kind is validated STRUCTURALLY ONLY here — it is NOT a code-carrying param and
    /// carries no sub-tool schema. The security-preserving point is that each sub-op is re-looked-up
    /// and re-validated against its REAL target tool at dispatch time (`gateway::call_one`), exactly
    /// as a direct call would be. Nesting is refused (an op named "batch" is rejected here).
    OpList,
    /// A validated safe-VEX attribute snippet (see `houdini_executor/vex_validator.py`). The gateway does
    /// only a CONSERVATIVE pre-check (ASCII/length/`#`/`` ` ``/`$` hard-rejects for a fast typed error);
    /// the EXECUTOR runs the authoritative allowlist-first validator before the snippet is ever set on a
    /// wrangle. `profile` names the validation profile (e.g. "attrib_v1"). This is the ONLY code-carrying
    /// param Kind — the semantic invariant test (`safe_vex_is_the_only_code_path`) keys on that.
    VexSnippet {
        /// Read only by the `#[cfg(test)]` catalog dump (`describe`) + the `safe_vex_is_the_only_code_path`
        /// invariant test; the release paths (`schema`/`validate_value`) match `VexSnippet { .. }`, so it is
        /// dead in the shipped binary — same intentional pattern as `ToolDef::category`.
        #[allow(dead_code)]
        profile: &'static str,
    },
}

pub struct Param {
    pub name: &'static str,
    pub required: bool,
    pub kind: Kind,
    pub desc: &'static str,
}

pub struct ToolDef {
    pub name: &'static str,
    /// Display category (source-of-truth for the doc generator's grouping; not sent over MCP).
    /// Read only by the `#[cfg(test)]` catalog dump (`emit_catalog_json`), so it's dead in the
    /// release binary — that's intended; it keeps categories single-sourced in this boundary file.
    #[allow(dead_code)]
    pub category: &'static str,
    pub description: &'static str,
    pub params: Vec<Param>,
}

impl Param {
    pub(super) const fn req(name: &'static str, kind: Kind, desc: &'static str) -> Self {
        Param { name, required: true, kind, desc }
    }
    pub(super) const fn opt(name: &'static str, kind: Kind, desc: &'static str) -> Self {
        Param { name, required: false, kind, desc }
    }

    /// The JSON-Schema fragment for this one parameter.
    fn schema(&self) -> Value {
        let mut s = match &self.kind {
            Kind::Str | Kind::NodePath | Kind::FsPath { .. } | Kind::VexSnippet { .. } => json!({ "type": "string" }),
            Kind::Int { min, max } => json!({ "type": "integer", "minimum": min, "maximum": max }),
            Kind::Num { min, max } => json!({ "type": "number", "minimum": min, "maximum": max }),
            Kind::Bool => json!({ "type": "boolean" }),
            Kind::Enum(choices) => json!({ "type": "string", "enum": choices }),
            Kind::NumVec { len } => json!({
                "type": "array", "items": { "type": "number" },
                "minItems": len, "maxItems": len
            }),
            Kind::OpList => json!({
                "type": "array",
                "minItems": 1,
                "maxItems": 64,
                "items": {
                    "type": "object",
                    "properties": {
                        "name": { "type": "string" },
                        "arguments": { "type": "object" }
                    },
                    "required": ["name"],
                    "additionalProperties": false
                }
            }),
        };
        if let Some(obj) = s.as_object_mut() {
            obj.insert("description".into(), json!(self.desc));
        }
        s
    }

    /// A flat, typed description of this param for the offline doc generator (kind token + the
    /// kind's own bounds/choices, not nested in a JSON-Schema). Test-only: it exists purely to
    /// emit `reference/catalog.json`, so it never enters the shipped boundary binary.
    #[cfg(test)]
    fn describe(&self) -> Value {
        let mut o = Map::new();
        o.insert("name".into(), json!(self.name));
        o.insert("required".into(), json!(self.required));
        o.insert("desc".into(), json!(self.desc));
        let (kind, extra): (&str, Value) = match &self.kind {
            Kind::Str => ("Str", json!({})),
            Kind::NodePath => ("NodePath", json!({})),
            Kind::FsPath { write } => ("FsPath", json!({ "write": write })),
            Kind::Int { min, max } => ("Int", json!({ "min": min, "max": max })),
            Kind::Num { min, max } => ("Num", json!({ "min": min, "max": max })),
            Kind::Bool => ("Bool", json!({})),
            Kind::Enum(choices) => ("Enum", json!({ "choices": choices })),
            Kind::NumVec { len } => ("NumVec", json!({ "len": len })),
            Kind::OpList => ("OpList", json!({})),
            Kind::VexSnippet { profile } => ("VexSnippet", json!({ "profile": profile })),
        };
        o.insert("kind".into(), json!(kind));
        if let Value::Object(m) = extra {
            for (k, v) in m {
                o.insert(k, v);
            }
        }
        Value::Object(o)
    }
}

impl ToolDef {
    /// The full MCP `inputSchema` (JSON Schema object) generated from the params.
    pub fn input_schema(&self) -> Value {
        let mut props = Map::new();
        let mut required = Vec::new();
        for p in &self.params {
            props.insert(p.name.to_string(), p.schema());
            if p.required {
                required.push(json!(p.name));
            }
        }
        json!({
            "type": "object",
            "properties": Value::Object(props),
            "required": required,
            "additionalProperties": false
        })
    }

    /// The `tools/list` entry a client sees.
    pub fn listing(&self) -> Value {
        json!({
            "name": self.name,
            "description": self.description,
            "inputSchema": self.input_schema()
        })
    }

    /// Flat, typed dump of this tool for the offline doc generator (see `Param::describe`).
    /// Test-only — powers `reference/catalog.json`, never ships in the boundary binary.
    #[cfg(test)]
    pub(super) fn describe(&self) -> Value {
        json!({
            "name": self.name,
            "category": self.category,
            "description": self.description,
            "params": self.params.iter().map(|p| p.describe()).collect::<Vec<_>>(),
        })
    }

    /// Validate caller `arguments` against this tool and return a cleaned param object to send to
    /// the executor: unknown keys rejected, required keys enforced, numerics clamped to range,
    /// enums checked, and filesystem paths `realpath`-confined to `working_dir`. This is the gate;
    /// if it returns `Ok`, the payload is safe to forward.
    pub fn validate(&self, args: &Value, working_dir: &Path) -> Result<Value> {
        let obj = match args {
            Value::Object(m) => m.clone(),
            Value::Null => Map::new(),
            _ => bail!("arguments must be a JSON object"),
        };

        // Reject any parameter we didn't declare — no smuggling unknown keys past the boundary.
        // Self-teaching rejection: name the rule AND list the valid params (+ a did-you-mean), so a
        // caller that guessed a name (e.g. `node` for `input`) learns the real surface from the error
        // instead of round-tripping the schema. Same "name the rule + the fix" pattern as set_parm.
        for key in obj.keys() {
            if !self.params.iter().any(|p| p.name == key) {
                let valid: Vec<&str> = self.params.iter().map(|p| p.name).collect();
                let hint = if key.len() >= 2 {
                    valid
                        .iter()
                        .find(|n| n.contains(key.as_str()) || key.contains(*n))
                        .map(|n| format!(" (did you mean '{n}'?)"))
                        .unwrap_or_default()
                } else {
                    String::new()
                };
                let list = if valid.is_empty() {
                    "(this tool takes no parameters)".to_string()
                } else {
                    valid.join(", ")
                };
                bail!(
                    "unknown parameter '{key}' for tool '{}'{hint}. Valid parameters: {list}",
                    self.name
                );
            }
        }

        let mut out = Map::new();
        for p in &self.params {
            let Some(v) = obj.get(p.name) else {
                if p.required {
                    bail!("missing required parameter '{}' for tool '{}'", p.name, self.name);
                }
                continue;
            };
            out.insert(p.name.to_string(), validate_value(p, v, working_dir)?);
        }
        Ok(Value::Object(out))
    }
}

/// Validate + normalize a single value against its declared kind. Numerics are CLAMPED (not
/// rejected) into range — a request for 10^9 rows becomes the ceiling, never an OOM.
pub(super) fn validate_value(p: &Param, v: &Value, working_dir: &Path) -> Result<Value> {
    let err = |what: &str| format!("parameter '{}' {}", p.name, what);
    Ok(match &p.kind {
        Kind::Str => {
            let s = v.as_str().ok_or_else(|| anyhow::anyhow!(err("must be a string")))?;
            if s.is_empty() {
                bail!(err("must not be empty"));
            }
            json!(s)
        }
        Kind::NodePath => {
            let s = v.as_str().ok_or_else(|| anyhow::anyhow!(err("must be a node path string")))?;
            if s.is_empty() {
                bail!(err("must not be empty"));
            }
            json!(s)
        }
        Kind::FsPath { write } => {
            let s = v.as_str().ok_or_else(|| anyhow::anyhow!(err("must be a path string")))?;
            let confined = confine_path(working_dir, s, *write)?;
            json!(confined)
        }
        Kind::Int { min, max } => {
            let n = v.as_i64().ok_or_else(|| anyhow::anyhow!(err("must be an integer")))?;
            json!(n.clamp(*min, *max))
        }
        Kind::Num { min, max } => {
            let n = v.as_f64().ok_or_else(|| anyhow::anyhow!(err("must be a number")))?;
            if !n.is_finite() {
                bail!(err("must be a finite number"));
            }
            json!(n.clamp(*min, *max))
        }
        Kind::Bool => {
            let b = v.as_bool().ok_or_else(|| anyhow::anyhow!(err("must be a boolean")))?;
            json!(b)
        }
        Kind::Enum(choices) => {
            let s = v.as_str().ok_or_else(|| anyhow::anyhow!(err("must be a string")))?;
            if !choices.contains(&s) {
                bail!(err(&format!("must be one of {choices:?}")));
            }
            json!(s)
        }
        Kind::VexSnippet { .. } => {
            // GATEWAY CONSERVATIVE PRE-CHECK ONLY. The executor's allowlist-first validator
            // (vex_validator.py `validate_attrib_vex`) is the authoritative gate before the snippet is
            // ever set on a wrangle — this arm only gives the LLM a fast typed error on the hard escapes.
            let s = v.as_str().ok_or_else(|| anyhow::anyhow!(err("must be a VEX snippet string")))?;
            if s.trim().is_empty() {
                bail!(err("must not be empty"));
            }
            if !s.is_ascii() {
                bail!(err("must be ASCII (no unicode/homoglyphs)"));
            }
            if s.len() > 2048 {
                bail!(err("snippet too long (max 2048 chars)"));
            }
            if let Some(c) = s.chars().find(|&c| c == '#' || c == '`' || c == '$') {
                bail!(err(&format!(
                    "contains disallowed character '{c}' (preprocessor/hscript escape); executor validates the rest"
                )));
            }
            json!(s)
        }
        Kind::NumVec { len } => {
            let arr = v.as_array().ok_or_else(|| anyhow::anyhow!(err("must be an array")))?;
            if arr.len() != *len {
                bail!(err(&format!("must have exactly {len} numbers")));
            }
            let mut nums = Vec::with_capacity(*len);
            for item in arr {
                let n = item.as_f64().ok_or_else(|| anyhow::anyhow!(err("must be numbers")))?;
                if !n.is_finite() {
                    bail!(err("must be finite numbers"));
                }
                nums.push(n);
            }
            json!(nums)
        }
        Kind::OpList => {
            // STRUCTURAL validation ONLY. Each op must be `{name: <non-empty string>, arguments?: object}`.
            // We do NOT validate the sub-op against its target tool here — that happens at dispatch time
            // (`gateway::call_one`), which is the security-preserving point: every sub-op goes through the
            // SAME lookup + `ToolDef::validate` + confinement as a direct call. Nesting is refused: an op
            // named "batch" is rejected so a batch can never invoke itself.
            let arr = v.as_array().ok_or_else(|| anyhow::anyhow!(err("must be an array of ops")))?;
            if arr.is_empty() {
                bail!(err("must contain at least 1 op"));
            }
            if arr.len() > 64 {
                bail!(err("must contain at most 64 ops"));
            }
            for (i, item) in arr.iter().enumerate() {
                let op = item
                    .as_object()
                    .ok_or_else(|| anyhow::anyhow!(err(&format!("op #{i} must be an object"))))?;
                // Only `name` (required) and `arguments` (optional object) are permitted keys.
                for k in op.keys() {
                    if k != "name" && k != "arguments" {
                        bail!(err(&format!("op #{i} has unexpected key '{k}' (only name, arguments)")));
                    }
                }
                let name = op
                    .get("name")
                    .and_then(Value::as_str)
                    .ok_or_else(|| anyhow::anyhow!(err(&format!("op #{i} must have a string 'name'"))))?;
                if name.is_empty() {
                    bail!(err(&format!("op #{i} 'name' must not be empty")));
                }
                if name == "batch" {
                    bail!(err(&format!("op #{i} 'name' must not be 'batch' (batch cannot nest)")));
                }
                if let Some(a) = op.get("arguments") {
                    if !a.is_object() {
                        bail!(err(&format!("op #{i} 'arguments' must be an object")));
                    }
                }
            }
            // Return the cleaned array as-is; per-op tool validation is deferred to dispatch.
            Value::Array(arr.clone())
        }
    })
}

/// Refuse any `$` in a path part that is not an allowed variable. Houdini fills in `$` variables
/// itself, so a path may only use the ones whose value is known: the frame ($F, $F4, $FF),
/// the time ($T) and the node name ($OS), bare or in braces; and in a file name the bakers' own
/// $(CHANNEL), $(X) and $(Y). The executor has the same rule (`_check_variables` in server.py): keep the
/// two the same.
pub(super) fn check_variables(part: &str, is_file_name: bool) -> Result<()> {
    let is_variable = |name: &str| match name.as_bytes() {
        b"F" | b"FF" | b"T" | b"OS" => true,
        [b'F', digit] => (b'1'..=b'9').contains(digit),
        _ => false,
    };
    // `rest` becomes the part without its allowed variables. `None` = a `$` that is not allowed.
    let rest = (|| {
        let mut pieces = part.split('$');
        let mut rest = pieces.next()?.to_string();
        for piece in pieces {
            if rest.ends_with('\\') {
                return None; // Houdini drops a backslash in front of a `$`
            }
            if let Some(tail) = ["(CHANNEL)", "(X)", "(Y)"].iter().find_map(|t| piece.strip_prefix(t)) {
                if !is_file_name {
                    return None;
                }
                rest.push_str(tail);
                continue;
            }
            // Braces end a variable. Without them it ends at the first character that is no letter, digit
            // or `_`. A `:` after it starts a modifier.
            let (name, tail) = match piece.strip_prefix('{') {
                Some(braced) => braced.split_once('}')?,
                None => piece.split_at(
                    piece
                        .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || !c.is_ascii()))
                        .unwrap_or(piece.len()),
                ),
            };
            if !is_variable(name) || tail.starts_with(':') {
                return None;
            }
            rest.push_str(tail);
        }
        Some(rest)
    })();
    // What is left must still be a name.
    let is_dots = |rest: &str| rest.matches('.').count() > 1 && rest.trim_matches(['.', ' ']).is_empty();
    if rest.map_or(true, |rest| part.contains('$') && is_dots(&rest)) {
        bail!(
            "path uses a `$` that is not allowed here: {part} (allowed: $F, $F1 to $F9, $FF, $T, $OS, also as \
             ${{F4}}; and $(CHANNEL), $(X), $(Y) in a file name)"
        );
    }
    Ok(())
}

/// `realpath`-confine a caller-supplied path to the working directory (defense-in-depth over the
/// executor's own `confined_path`). Resolves the longest existing ancestor with `canonicalize`
/// (following symlinks, collapsing `..`) then re-checks it is under the canonical root — closing
/// the junction/symlink-inside-root escape (V7). For writes, a not-yet-existing leaf is allowed as
/// long as its resolved parent chain stays confined. Returns the confined absolute path as a
/// string to forward to the executor.
pub(crate) fn confine_path(working_dir: &Path, raw: &str, write: bool) -> Result<String> {
    let root = working_dir
        .canonicalize()
        .map_err(|e| anyhow::anyhow!("working directory {} is not accessible: {e}", working_dir.display()))?;

    let candidate = {
        let p = Path::new(raw);
        if p.is_absolute() {
            p.to_path_buf()
        } else {
            root.join(p)
        }
    };

    // Canonicalize the deepest existing prefix; keep the trailing (not-yet-existing) remainder.
    let mut existing = candidate.as_path();
    let mut remainder: Vec<std::ffi::OsString> = Vec::new();
    let resolved_existing = loop {
        match existing.canonicalize() {
            Ok(c) => break c,
            Err(_) => match existing.parent() {
                Some(parent) => {
                    match existing.file_name() {
                        Some(name) => remainder.push(name.to_os_string()),
                        // `file_name()` returns None for a trailing `..` (ParentDir). Left to the
                        // old `if let Some` it was SILENTLY DROPPED, so a `..` in the not-yet-existing
                        // tail redirected a write to a path the caller never named (still under root,
                        // so not an escape — but a silent rewrite). Fail closed instead, like the rest
                        // of this gate: a `..` that can't be resolved against a real ancestor is rejected.
                        None => {
                            if existing.components().next_back()
                                == Some(std::path::Component::ParentDir)
                            {
                                bail!("path '{raw}' contains a '..' segment that does not resolve under the working directory");
                            }
                        }
                    }
                    existing = parent;
                }
                None => bail!("path '{raw}' cannot be resolved"),
            },
        }
    };

    // Reassemble: resolved existing prefix + the non-existent tail (which contained no symlinks
    // because it doesn't exist), then confirm confinement.
    let mut resolved = resolved_existing;
    for name in remainder.iter().rev() {
        resolved.push(name);
    }

    if !resolved.starts_with(&root) {
        bail!("path '{raw}' escapes the working directory");
    }
    if resolved.to_string_lossy().contains('$') {
        let shown = root.to_string_lossy();
        if shown.split('$').skip(1).any(|after| !after.is_empty() && !after.starts_with(std::path::is_separator)) {
            bail!("the working directory has a `$` in its name, which Houdini reads as a variable; choose a folder without one: {shown}");
        }
        let below = resolved.strip_prefix(&root)?;
        let last = below.components().count().saturating_sub(1);
        for (i, part) in below.components().enumerate() {
            check_variables(&part.as_os_str().to_string_lossy(), i == last)?;
        }
    }
    if !write && resolved.metadata().is_err() {
        bail!("path '{raw}' does not exist under the working directory");
    }
    Ok(resolved.to_string_lossy().into_owned())
}
