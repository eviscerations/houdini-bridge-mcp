//! Groups & attributes.

mod attribute_adjust;
mod attributes;
mod groups;

use super::schema::ToolDef;

pub(super) fn tools() -> Vec<ToolDef> {
    [
        groups::tools(),
        attributes::tools(),
        attribute_adjust::tools(),
    ]
    .into_iter()
    .flatten()
    .collect()
}
