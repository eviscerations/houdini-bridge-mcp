//! Terrain & heightfields.

mod biomes;
mod heightfields;

use super::schema::ToolDef;

pub(super) fn tools() -> Vec<ToolDef> {
    [
        heightfields::tools(),
        biomes::tools(),
    ]
    .into_iter()
    .flatten()
    .collect()
}
