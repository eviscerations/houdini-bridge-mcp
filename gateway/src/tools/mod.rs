//! The typed tool catalog — the security boundary expressed as data.
//!
//! Each `ToolDef` declares its parameters as typed `Param`s. From that single declaration we
//! derive BOTH the MCP `inputSchema` a client sees AND the server-side validation that every
//! `tools/call` must pass before anything reaches the executor. Nothing is free-form: a numeric
//! param is clamped to a range, an enum param to a fixed set, a path param is `realpath`-confined
//! to the working directory. There is deliberately NO tool for arbitrary code / generic node ops /
//! raw VEX — those simply do not exist in this catalog, so the boundary cannot be talked past.
//!
//! This is the full data-only tool catalog (the authoritative count lives in `reference/catalog.json`,
//! dumped from here by `cargo test emit_catalog_json`). It grows by adding `ToolDef`s here; the
//! protocol layer in `gateway.rs` needs no change.
//!
//! Where things are: the folders and files follow the tool families in `docs/GUIDE.md`. `schema.rs`
//! holds the types and the checks. Every other file holds one set of tools and a `tools()` function
//! that returns them; the big families are folders with one file per topic. To add a tool, put its
//! `ToolDef` in the file for its topic. A new file needs a `mod` line and a `tools()` line in the
//! `mod.rs` above it. `CONTRIBUTING.md` has the full steps.

mod acquire;
mod cleanup;
mod cops;
mod crowd;
mod export;
mod groups_attributes;
mod image;
mod instance;
mod kinefx;
mod labs;
mod look;
mod ml;
mod model;
mod muscle;
mod parameters;
mod point_cloud;
mod render;
mod scene;
mod schema;
mod solaris;
mod solvers;
mod terrain;
mod vex;
mod volumes;

#[cfg(test)]
mod tests;

pub(crate) use schema::confine_path;
pub use schema::ToolDef;

// ----------------------------------------------------------------------------------------------
// Tool catalog — the full typed surface (authoritative count + category breakdown live in
// reference/catalog.json; do not hardcode a total here — it drifts). Params use LIVE-probed names
// from the executor handlers; numeric bounds are the gateway's clamp. RCE-shaped endpoints are
// intentionally ABSENT by design (data-only): no `exec` / `node_op` / raw `wrangle`, and the
// `opencl` / `pythonsnippet` COP nodes are CUT. The ONLY code-carrying path is safe-VEX
// (`set_attrib_expr`, allowlist-validated by vex_validator).
// ----------------------------------------------------------------------------------------------

pub fn mvp_catalog() -> Vec<ToolDef> {
    [
        scene::tools(),
        acquire::tools(),
        look::tools(),
        terrain::tools(),
        model::tools(),
        cleanup::tools(),
        point_cloud::tools(),
        instance::tools(),
        export::tools(),
        solvers::tools(),
        ml::tools(),
        groups_attributes::tools(),
        volumes::tools(),
        image::tools(),
        vex::tools(),
        solaris::tools(),
        parameters::tools(),
        cops::tools(),
        kinefx::tools(),
        crowd::tools(),
        muscle::tools(),
        labs::tools(),
        render::tools(),
    ]
    .into_iter()
    .flatten()
    .collect()
}
