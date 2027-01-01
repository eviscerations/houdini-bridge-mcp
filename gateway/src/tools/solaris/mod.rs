//! Solaris, LOPs and USD.

mod instancing;
mod layout;
mod materials_and_lights;
mod primitives;
mod shots;
mod stage;
mod variants_and_layers;

use super::schema::ToolDef;

pub(super) fn tools() -> Vec<ToolDef> {
    [
        stage::tools(),
        primitives::tools(),
        layout::tools(),
        instancing::tools(),
        materials_and_lights::tools(),
        variants_and_layers::tools(),
        shots::tools(),
    ]
    .into_iter()
    .flatten()
    .collect()
}
