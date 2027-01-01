"""layout_nodes: every op of the Layout menu moves tiles the way its name says, touches only what it was
asked to touch, and leaves wires and parameters alone. Exit 1 on ANY failure."""
import sys
import hou
import houdini_executor.server as srv
import houdini_executor.handlers  # noqa: F401

fn = srv._REGISTRY["layout_nodes"]["fn"]
OK, FAIL = [], []


def check(cond, msg):
    (OK if cond else FAIL).append(msg)
    print(("ok   " if cond else "FAIL ") + msg)


def refused(msg, **params):
    try:
        fn(params)
        check(False, msg)
    except ValueError:
        check(True, msg)


def mid(n, a):
    return n.position()[a] + n.size()[a] / 2.0


def same(vals, tol=1e-3):
    return max(vals) - min(vals) <= tol


# A network all in one pile: a, b -> merge -> out; c hangs on a; lone is wired to nothing.
geo = hou.node("/obj").createNode("geo", "pile")
a, b = geo.createNode("box", "a"), geo.createNode("box", "b")
m, out = geo.createNode("merge", "m"), geo.createNode("null", "OUT")
c, lone = geo.createNode("xform", "c"), geo.createNode("sphere", "lone")
m.setInput(0, a), m.setInput(1, b), out.setInput(0, m), c.setInput(0, a)
ALL = [a, b, m, out, c, lone]
WIRES = [[i and i.name() for i in n.inputs()] for n in ALL]


def pile():
    for n in ALL:
        n.setPosition(hou.Vector2(3, 5))


def spots():
    return [tuple(round(v, 4) for v in n.position()) for n in ALL]


pile()
r = fn({"parent": geo.path()})
check(r == {"laid_out": "/obj/pile", "children": 6}, "parent alone: the same answer as before (%s)" % r)
check(len(set(spots())) == 6, "parent alone: the pile is spread out")

for op, axis, sign in (("down", 1, -1), ("up", 1, -1), ("right", 0, 1), ("left", 0, 1)):
    pile()
    r = fn({"parent": geo.path(), "op": op})
    fwd = all(sign * (mid(y, axis) - mid(x, axis)) > 0.1 for x, y in ((a, m), (b, m), (m, out), (a, c)))
    check(fwd and r["overlaps"] == 0, "%s: outputs come after inputs, nothing overlaps (%s)" % (op, r))
    line = (a, b, lone) if op in ("down", "right") else (out, c, lone)
    check(same([mid(n, axis) for n in line]), "%s: lines up the %s" % (op, "starts" if line[0] is a else "ends"))
    first = spots()
    fn({"parent": geo.path(), "op": op})
    check(first == spots(), "%s: a second call changes nothing" % op)

pile()
fn({"parent": geo.path(), "op": "down"})
near = mid(b, 0) - mid(a, 0)
fn({"parent": geo.path(), "op": "down", "horizontal_spacing": 6})
check(mid(b, 0) - mid(a, 0) > near + 4, "horizontal_spacing widens the rows")

pile()
r = fn({"parent": geo.path(), "nodes": "m,OUT", "op": "down"})
kept = all(tuple(n.position()) == (3, 5) for n in (a, b, c, lone))
check(kept and r["moved"] >= 1 and r["overlaps"] > 0, "nodes: only those move, the rest of the pile is reported (%s)" % r)
pile()
fn({"parent": geo.path(), "nodes": [a.path(), m.path(), out.path()]})
check(all(tuple(n.position()) == (3, 5) for n in (b, c, lone)), "nodes with auto: lays out the chosen ones only")

for i, n in enumerate(ALL):
    n.setPosition(hou.Vector2(i * 1.3 + (i % 2), -i * i * 0.7))
want = mid(b, 0)
fn({"parent": geo.path(), "nodes": "b,a,m", "op": "align_vertical"})
check(same([mid(n, 0) for n in (a, b, m)] + [want]), "align_vertical: one column, on the first node given")
want = mid(c, 1)
fn({"parent": geo.path(), "nodes": "c,lone", "op": "align_horizontal"})
check(same([mid(c, 1), mid(lone, 1), want]), "align_horizontal: one row, on the first node given")
ends = (mid(a, 1), mid(lone, 1))
four = sorted((a, b, m, out), key=lambda n: mid(n, 1))
ends = (mid(four[0], 1), mid(four[-1], 1))
fn({"parent": geo.path(), "nodes": "a,b,m,OUT", "op": "distribute_vertical"})
ys = [mid(n, 1) for n in four]
check(same([y2 - y1 for y1, y2 in zip(ys, ys[1:])]) and same([ys[0], ends[0]]) and same([ys[-1], ends[1]]),
      "distribute_vertical: even steps, the outer two stay")

check(WIRES == [[i and i.name() for i in n.inputs()] for n in ALL], "no wire changed")
other = hou.node("/obj").createNode("geo", "other").createNode("box", "x")
refused("a node from another network is refused", parent=geo.path(), nodes=other.path(), op="down")
refused("an unknown op is refused", parent=geo.path(), op="sideways")
refused("align needs two nodes", parent=geo.path(), nodes="a", op="align_vertical")
refused("distribute needs three nodes", parent=geo.path(), nodes="a,b", op="distribute_horizontal")
refused("an empty network is refused for a direction", parent=hou.node("/obj").createNode("geo", "none").path(), op="down")

# a foreach block, the case that piles up worst
loop = hou.node("/obj").createNode("geo", "loop")
src = loop.createNode("box", "src")
beg, end = loop.createNode("block_begin", "beg"), loop.createNode("block_end", "end")
beg.setInput(0, src)
last = beg
for i in range(12):
    nxt = loop.createNode("xform", "step%d" % i)
    nxt.setInput(0, last)
    last = nxt
end.setInput(0, last)
for n in loop.children():
    n.setPosition(hou.Vector2(0, 0))
r = fn({"parent": loop.path(), "op": "down"})
check(r["overlaps"] == 0 and same([mid(n, 0) for n in loop.children()]), "foreach with 12 steps: one clean column (%s)" % r)

print("\n==== %d ok / %d FAIL ====" % (len(OK), len(FAIL)))
sys.exit(1 if FAIL else 0)
