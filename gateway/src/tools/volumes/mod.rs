//! VDB & volumes.

mod advanced;
mod basics;
mod vdb;

use super::schema::ToolDef;

pub(super) fn tools() -> Vec<ToolDef> {
    [
        vdb::tools(),
        basics::tools(),
        advanced::tools(),
    ]
    .into_iter()
    .flatten()
    .collect()
}
