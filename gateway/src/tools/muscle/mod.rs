//! Muscle & tissue.

mod muscles;
mod solvers;
mod tissue_and_skin;

use super::schema::ToolDef;

pub(super) fn tools() -> Vec<ToolDef> {
    [
        muscles::tools(),
        tissue_and_skin::tools(),
        solvers::tools(),
    ]
    .into_iter()
    .flatten()
    .collect()
}
