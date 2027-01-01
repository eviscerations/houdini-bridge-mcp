"""Arrange nodes in the network editor: the Layout menu as one typed tool. Moves node tiles only, so
no cook, no parameter and no wire changes, and it works without a GUI."""

import hou
from houdini_executor.server import endpoint, resolve_node
from houdini_executor.handlers.sceneprep import _coerce_list

_FLOW = {"down", "up", "right", "left"}
_LINE = {"align_vertical", "align_horizontal", "distribute_vertical", "distribute_horizontal"}
_GAP_X, _GAP_Y = 1.0, 0.7          # free space between tiles, in network units (a tile is about 1 x 0.3)


def _pick(parent, paths):
    """The named children of `parent`, each once, in the order given."""
    out = []
    for p in paths:
        node = resolve_node(p if p.startswith("/") else parent.path().rstrip("/") + "/" + p)
        if node.parent() != parent:
            raise ValueError("%s is not directly inside %s" % (node.path(), parent.path()))
        if node not in out:
            out.append(node)
    return out


def _steps(nodes, feeds):
    """node path -> how many wires it is away from the start, by the longest way round. `feeds` maps a
    path to the paths before it. Bounded, so a feedback loop ends instead of counting for ever."""
    step = {n.path(): 0 for n in nodes}
    for _ in range(len(nodes)):
        moved = False
        for p, before in feeds.items():
            want = max([step[b] + 1 for b in before] or [0])
            if step[p] < want < len(nodes):
                step[p], moved = want, True
        if not moved:
            break
    return step


def _flow(nodes, op, gap_x, gap_y):
    """Rows (down/up) or columns (right/left) in wire order: inputs first, outputs after. down/right
    count from the nodes without an input, up/left from the nodes without an output, so the end that
    lines up is the other one. Inside a row each node sits under (beside) what it is wired to."""
    paths = {n.path() for n in nodes}
    ins = {n.path(): [i.path() for i in n.inputs() if i is not None and i.path() in paths] for n in nodes}
    outs = {p: [] for p in paths}
    for p, before in ins.items():
        for b in before:
            outs[b].append(p)
    from_end = op in ("up", "left")
    feeds = outs if from_end else ins
    step = _steps(nodes, feeds)
    last = max(step.values())
    upright = op in ("down", "up")
    across = {n.path(): n.size()[0 if upright else 1] for n in nodes}     # tile size along a row
    along = {n.path(): n.size()[1 if upright else 0] for n in nodes}      # tile size in wire direction
    gap, gap_step = (gap_x, gap_y) if upright else (gap_y, gap_x)

    row, mid = {}, {}
    for s in range(last + 1):
        names = [n.path() for n in nodes if step[n.path()] == s]
        want = {}
        for i, p in enumerate(names):
            known = [mid[b] for b in feeds[p] if b in mid]
            want[p] = sum(known) / len(known) if known else None
        free = max(list(mid.values()) or [0.0])
        for p in names:
            if want[p] is None:                       # nothing to sit under: keep the order, go to the side
                free += across[p] + gap
                want[p] = free
        names.sort(key=lambda q: want[q])
        edge, shift = None, []
        for p in names:
            at = want[p] if edge is None else max(want[p], edge + gap + across[p] / 2.0)
            mid[p], edge = at, at + across[p] / 2.0
            shift.append(at - want[p])
        for p in names:                               # a pushed row goes back to the middle
            mid[p] -= sum(shift) / len(shift)
        row[s] = max(along[p] for p in names)

    place, at = {}, 0.0
    for s in (range(last, -1, -1) if from_end else range(last + 1)):      # inputs first either way
        for n in nodes:
            p = n.path()
            if step[p] != s:
                continue
            side = mid[p] - across[p] / 2.0
            inset = (row[s] - along[p]) / 2.0
            place[n] = (side, -(at + inset + along[p])) if upright else (at + inset, -(side + across[p]))
        at += row[s] + gap_step
    return place


def _line(nodes, op):
    """align_*: one shared column (vertical) or row (horizontal), on the first node given.
    distribute_*: the two outer nodes stay, the ones between get even steps."""
    vertical = op.endswith("vertical")
    place = {n: list(n.position()) for n in nodes}

    def centre(n, a):
        return n.position()[a] + n.size()[a] / 2.0

    if op.startswith("align"):
        a = 0 if vertical else 1
        for n in nodes:
            place[n][a] = centre(nodes[0], a) - n.size()[a] / 2.0
    else:
        a = 1 if vertical else 0
        order = sorted(nodes, key=lambda n: centre(n, a))
        first, last = centre(order[0], a), centre(order[-1], a)
        for i, n in enumerate(order):
            place[n][a] = first + (last - first) * i / (len(order) - 1) - n.size()[a] / 2.0
    return place


def _overlaps(nodes):
    """How many pairs of tiles lie on top of each other."""
    box = sorted((n.position()[0], n.position()[1], n.size()[0], n.size()[1]) for n in nodes)
    count = 0
    for i, (x, y, w, h) in enumerate(box):
        for x2, y2, _w2, h2 in box[i + 1:]:
            if x2 >= x + w - 1e-4:
                break
            count += y2 < y + h - 1e-4 and y < y2 + h2 - 1e-4
    return count


@endpoint("layout_nodes")
def layout_nodes(params):
    """Arrange a network's children so they don't stack (the network editor's Layout menu).
    `parent` is the network (e.g. /obj or /obj/terrain). Everything else is optional:
      nodes : only these children (names or paths; JSON array or comma list). Default: all of them.
      op    : auto (default; Houdini's own Lay Out All / Lay Out Selected)
              down | up       -> rows, inputs above outputs; down lines up the first nodes, up the last
              right | left    -> the same in columns, inputs on the left
              align_vertical | align_horizontal           -> one column / one row, on the first node
              distribute_vertical | distribute_horizontal -> even steps between the two outer nodes
      horizontal_spacing / vertical_spacing : the space between tiles (not for align / distribute).
    down/up/right/left keep the group's top-left corner where it was. Dots and network boxes stay where
    they are in every op but auto. Returns {laid_out, children} + {op, moved, overlaps} when more than
    `parent` was given; `overlaps` counts the pairs still on top of each other in the whole network."""
    parent = resolve_node(params["parent"])
    if not hasattr(parent, "layoutChildren"):
        raise ValueError("node %s cannot lay out children" % parent.path())
    op = str(params.get("op") or "auto")
    if op != "auto" and op not in _FLOW | _LINE:
        raise ValueError("op must be one of: auto, %s" % ", ".join(sorted(_FLOW | _LINE)))
    asked = _coerce_list(params.get("nodes"))
    children = list(parent.children())
    nodes = _pick(parent, asked) if asked else children
    sx, sy = params.get("horizontal_spacing"), params.get("vertical_spacing")
    need = {"align": 2, "distr": 3}.get(op[:5], 1)
    if op != "auto" and len(nodes) < need:
        raise ValueError("%s needs at least %d nodes, %s gives %d" % (op, need, parent.path(), len(nodes)))

    before = {n: tuple(n.position()) for n in nodes}
    if op == "auto":
        try:
            parent.layoutChildren(tuple(nodes) if asked else (),
                                  -1.0 if sx is None else float(sx), -1.0 if sy is None else float(sy))
        except (hou.OperationFailed, AttributeError, TypeError) as exc:
            raise ValueError("cannot lay out children of %s: %s" % (parent.path(), exc))
    else:
        if op in _LINE:
            place = _line(nodes, op)
        else:
            place = _flow(nodes, op, _GAP_X if sx is None else float(sx), _GAP_Y if sy is None else float(sy))
            left = min(p[0] for p in before.values()) - min(x for x, _y in place.values())
            top = (max(before[n][1] + n.size()[1] for n in nodes)
                   - max(y + n.size()[1] for n, (_x, y) in place.items()))
            place = {n: (x + left, y + top) for n, (x, y) in place.items()}
        for n, at in place.items():
            n.setPosition(hou.Vector2(at))

    out = {"laid_out": parent.path(), "children": len(children)}
    if len(params) > 1:
        out.update(op=op, overlaps=_overlaps(children),
                   moved=sum(1 for n in nodes if max(abs(a - b) for a, b in zip(before[n], n.position())) > 1e-3))
    return out
