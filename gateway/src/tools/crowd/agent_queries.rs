//! Reading an agent: transforms, clip weights, layers and rig joints.
//!
//! Python side: `handlers/crowd_6.py`.

use super::super::schema::Kind::*;
use super::super::schema::{Param, ToolDef};

pub(super) fn tools() -> Vec<ToolDef> {
    vec![
        // ---- crowd_6 (Crowd) ----
        ToolDef {
            name: "agent_transforms",
            category: "Crowd",
            description: "Crowd Agent Transforms (agenttransforms) — data-provider VOP reading an agent primitive's transform matrices. Built inside a Geometry VOP network (Attribute VOP): agents = input-0 agent geometry (a new attribvop sibling hosts the VOP), else vop_network = an existing VOP network (wire-only). space selects the transform space (e.g. world/local).",
            params: vec![
                Param::opt("agents", NodePath, "Input-0 agent geometry — a new Attribute VOP is built as its sibling to host the VOP and cooked."),
                Param::opt("vop_network", NodePath, "Existing VOP network (attribvop) to build the VOP inside (WIRE-ONLY, not cooked)."),
                Param::opt("name", Str, "Optional container node name."),
                Param::opt("node_name", Str, "Optional VOP node name."),
                Param::opt("agent_file", Str, "Optional agent-definition Geometry File (read-confined)."),
                Param::opt("prim", Int { min: 0, max: 10_000_000 }, "Agent primitive number to read."),
                Param::opt("space", Str, "Transform space token (e.g. world / local / agentdefinition)."),
            ],
        },
        ToolDef {
            name: "agent_transform_names",
            category: "Crowd",
            description: "Crowd Agent Transform Names (agenttransformnames) — data-provider VOP reading the ordered transform (joint) names of an agent's rig. Built inside a Geometry VOP network: agents = input-0 agent geometry, else vop_network (wire-only).",
            params: vec![
                Param::opt("agents", NodePath, "Input-0 agent geometry — a new Attribute VOP is built as its sibling to host the VOP and cooked."),
                Param::opt("vop_network", NodePath, "Existing VOP network (attribvop) to build the VOP inside (WIRE-ONLY, not cooked)."),
                Param::opt("name", Str, "Optional container node name."),
                Param::opt("node_name", Str, "Optional VOP node name."),
                Param::opt("agent_file", Str, "Optional agent-definition Geometry File (read-confined)."),
                Param::opt("prim", Int { min: 0, max: 10_000_000 }, "Agent primitive number to read."),
            ],
        },
        ToolDef {
            name: "agent_transform_count",
            category: "Crowd",
            description: "Crowd Agent Transform Count (agenttransformcount) — data-provider VOP outputting the number of transforms (joints) in an agent's rig. Built inside a Geometry VOP network: agents = input-0 agent geometry, else vop_network (wire-only).",
            params: vec![
                Param::opt("agents", NodePath, "Input-0 agent geometry — a new Attribute VOP is built as its sibling to host the VOP and cooked."),
                Param::opt("vop_network", NodePath, "Existing VOP network (attribvop) to build the VOP inside (WIRE-ONLY, not cooked)."),
                Param::opt("name", Str, "Optional container node name."),
                Param::opt("node_name", Str, "Optional VOP node name."),
                Param::opt("agent_file", Str, "Optional agent-definition Geometry File (read-confined)."),
                Param::opt("prim", Int { min: 0, max: 10_000_000 }, "Agent primitive number to read."),
            ],
        },
        ToolDef {
            name: "agent_rig_find",
            category: "Crowd",
            description: "Crowd Agent Rig Find (agentrigfind) — data-provider VOP returning the transform index of a named joint in an agent's rig. Built inside a Geometry VOP network: agents = input-0 agent geometry, else vop_network (wire-only). transform_name = the joint name to look up.",
            params: vec![
                Param::opt("agents", NodePath, "Input-0 agent geometry — a new Attribute VOP is built as its sibling to host the VOP and cooked."),
                Param::opt("vop_network", NodePath, "Existing VOP network (attribvop) to build the VOP inside (WIRE-ONLY, not cooked)."),
                Param::opt("name", Str, "Optional container node name."),
                Param::opt("node_name", Str, "Optional VOP node name."),
                Param::opt("agent_file", Str, "Optional agent-definition Geometry File (read-confined)."),
                Param::opt("prim", Int { min: 0, max: 10_000_000 }, "Agent primitive number to read."),
                Param::opt("transform_name", Str, "Joint (transform) name to look up."),
            ],
        },
        ToolDef {
            name: "agent_rig_children",
            category: "Crowd",
            description: "Crowd Agent Rig Children (agentrigchildren) — data-provider VOP returning the child transform indices of a joint in an agent's rig hierarchy. Built inside a Geometry VOP network: agents = input-0 agent geometry, else vop_network (wire-only). transform = the parent joint index.",
            params: vec![
                Param::opt("agents", NodePath, "Input-0 agent geometry — a new Attribute VOP is built as its sibling to host the VOP and cooked."),
                Param::opt("vop_network", NodePath, "Existing VOP network (attribvop) to build the VOP inside (WIRE-ONLY, not cooked)."),
                Param::opt("name", Str, "Optional container node name."),
                Param::opt("node_name", Str, "Optional VOP node name."),
                Param::opt("agent_file", Str, "Optional agent-definition Geometry File (read-confined)."),
                Param::opt("prim", Int { min: 0, max: 10_000_000 }, "Agent primitive number to read."),
                Param::opt("transform", Int { min: -1, max: 10_000_000 }, "Parent joint (transform) index."),
            ],
        },
        ToolDef {
            name: "agent_rig_parent",
            category: "Crowd",
            description: "Crowd Agent Rig Parent (agentrigparent) — data-provider VOP returning the parent transform index of a joint in an agent's rig hierarchy. Built inside a Geometry VOP network: agents = input-0 agent geometry, else vop_network (wire-only). transform = the child joint index.",
            params: vec![
                Param::opt("agents", NodePath, "Input-0 agent geometry — a new Attribute VOP is built as its sibling to host the VOP and cooked."),
                Param::opt("vop_network", NodePath, "Existing VOP network (attribvop) to build the VOP inside (WIRE-ONLY, not cooked)."),
                Param::opt("name", Str, "Optional container node name."),
                Param::opt("node_name", Str, "Optional VOP node name."),
                Param::opt("agent_file", Str, "Optional agent-definition Geometry File (read-confined)."),
                Param::opt("prim", Int { min: 0, max: 10_000_000 }, "Agent primitive number to read."),
                Param::opt("transform", Int { min: -1, max: 10_000_000 }, "Child joint (transform) index."),
            ],
        },
        ToolDef {
            name: "agent_clip_weights",
            category: "Crowd",
            description: "Crowd Agent Clip Weights (agentclipweights) — data-provider VOP reading the active per-clip blend weights of an agent. Built inside a Geometry VOP network: agents = input-0 agent geometry, else vop_network (wire-only).",
            params: vec![
                Param::opt("agents", NodePath, "Input-0 agent geometry — a new Attribute VOP is built as its sibling to host the VOP and cooked."),
                Param::opt("vop_network", NodePath, "Existing VOP network (attribvop) to build the VOP inside (WIRE-ONLY, not cooked)."),
                Param::opt("name", Str, "Optional container node name."),
                Param::opt("node_name", Str, "Optional VOP node name."),
                Param::opt("agent_file", Str, "Optional agent-definition Geometry File (read-confined)."),
                Param::opt("prim", Int { min: 0, max: 10_000_000 }, "Agent primitive number to read."),
            ],
        },
        ToolDef {
            name: "agent_layers",
            category: "Crowd",
            description: "Crowd Agent Layers (agentlayers) — data-provider VOP reading the list of layer names on an agent definition. Built inside a Geometry VOP network: agents = input-0 agent geometry, else vop_network (wire-only).",
            params: vec![
                Param::opt("agents", NodePath, "Input-0 agent geometry — a new Attribute VOP is built as its sibling to host the VOP and cooked."),
                Param::opt("vop_network", NodePath, "Existing VOP network (attribvop) to build the VOP inside (WIRE-ONLY, not cooked)."),
                Param::opt("name", Str, "Optional container node name."),
                Param::opt("node_name", Str, "Optional VOP node name."),
                Param::opt("agent_file", Str, "Optional agent-definition Geometry File (read-confined)."),
                Param::opt("prim", Int { min: 0, max: 10_000_000 }, "Agent primitive number to read."),
            ],
        },
        ToolDef {
            name: "agent_layer_name",
            category: "Crowd",
            description: "Crowd Agent Layer Name (agentlayername) — data-provider VOP resolving a layer name for an agent (e.g. current / collision layer). Built inside a Geometry VOP network: agents = input-0 agent geometry, else vop_network (wire-only). layer = the layer selector/name.",
            params: vec![
                Param::opt("agents", NodePath, "Input-0 agent geometry — a new Attribute VOP is built as its sibling to host the VOP and cooked."),
                Param::opt("vop_network", NodePath, "Existing VOP network (attribvop) to build the VOP inside (WIRE-ONLY, not cooked)."),
                Param::opt("name", Str, "Optional container node name."),
                Param::opt("node_name", Str, "Optional VOP node name."),
                Param::opt("agent_file", Str, "Optional agent-definition Geometry File (read-confined)."),
                Param::opt("prim", Int { min: 0, max: 10_000_000 }, "Agent primitive number to read."),
                Param::opt("layer", Str, "Layer selector / name."),
            ],
        },
        ToolDef {
            name: "agent_layer_bindings",
            category: "Crowd",
            description: "Crowd Agent Layer Bindings (agentlayerbindings) — data-provider VOP reading the shape->transform bindings of a named agent layer. Built inside a Geometry VOP network: agents = input-0 agent geometry, else vop_network (wire-only). layer = layer name; shape_type = a shape-type filter.",
            params: vec![
                Param::opt("agents", NodePath, "Input-0 agent geometry — a new Attribute VOP is built as its sibling to host the VOP and cooked."),
                Param::opt("vop_network", NodePath, "Existing VOP network (attribvop) to build the VOP inside (WIRE-ONLY, not cooked)."),
                Param::opt("name", Str, "Optional container node name."),
                Param::opt("node_name", Str, "Optional VOP node name."),
                Param::opt("agent_file", Str, "Optional agent-definition Geometry File (read-confined)."),
                Param::opt("prim", Int { min: 0, max: 10_000_000 }, "Agent primitive number to read."),
                Param::opt("layer", Str, "Layer name."),
                Param::opt("shape_type", Str, "Shape-type filter."),
            ],
        },
        ToolDef {
            name: "agent_layer_shapes",
            category: "Crowd",
            description: "Crowd Agent Layer Shapes (agentlayershapes) — data-provider VOP reading the shape names in a named agent layer, optionally filtered by shape type. Built inside a Geometry VOP network: agents = input-0 agent geometry, else vop_network (wire-only). layer = layer name; shape_type = a shape-type filter.",
            params: vec![
                Param::opt("agents", NodePath, "Input-0 agent geometry — a new Attribute VOP is built as its sibling to host the VOP and cooked."),
                Param::opt("vop_network", NodePath, "Existing VOP network (attribvop) to build the VOP inside (WIRE-ONLY, not cooked)."),
                Param::opt("name", Str, "Optional container node name."),
                Param::opt("node_name", Str, "Optional VOP node name."),
                Param::opt("agent_file", Str, "Optional agent-definition Geometry File (read-confined)."),
                Param::opt("prim", Int { min: 0, max: 10_000_000 }, "Agent primitive number to read."),
                Param::opt("layer", Str, "Layer name."),
                Param::opt("shape_type", Str, "Shape-type filter."),
            ],
        },
        ToolDef {
            name: "agent_convert_transforms",
            category: "Crowd",
            description: "Crowd Agent Convert Transforms (agentconverttransforms) — data-provider VOP converting an agent's transforms array between spaces (e.g. local <-> world). Built inside a Geometry VOP network: agents = input-0 agent geometry, else vop_network (wire-only). convert = the conversion selector.",
            params: vec![
                Param::opt("agents", NodePath, "Input-0 agent geometry — a new Attribute VOP is built as its sibling to host the VOP and cooked."),
                Param::opt("vop_network", NodePath, "Existing VOP network (attribvop) to build the VOP inside (WIRE-ONLY, not cooked)."),
                Param::opt("name", Str, "Optional container node name."),
                Param::opt("node_name", Str, "Optional VOP node name."),
                Param::opt("agent_file", Str, "Optional agent-definition Geometry File (read-confined)."),
                Param::opt("prim", Int { min: 0, max: 10_000_000 }, "Agent primitive number to read."),
                Param::opt("convert", Str, "Conversion selector (e.g. local/world)."),
            ],
        },
    ]
}
