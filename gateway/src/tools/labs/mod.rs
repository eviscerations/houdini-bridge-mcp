//! Procedural / SideFX Labs: tools that make or change geometry.
//!
//! Labs tools that import, export, clean up, make images or work on heightfields are with those
//! families.

mod algorithms;
mod analysis;
mod biomes;
mod cutting;
mod deformers;
mod effects;
mod groups_attributes;
mod shapes;
mod trees;
mod uv;
mod worldbuilding;

use super::schema::ToolDef;

pub(super) fn tools() -> Vec<ToolDef> {
    [
        trees::tools(),
        biomes::tools(),
        worldbuilding::tools(),
        shapes::tools(),
        cutting::tools(),
        deformers::tools(),
        uv::tools(),
        analysis::tools(),
        groups_attributes::tools(),
        algorithms::tools(),
        effects::tools(),
    ]
    .into_iter()
    .flatten()
    .collect()
}
