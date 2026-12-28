"""set_parm / shader_set_param / usd_draw_mode: string parms that a node builds a file path from.

Many nodes keep a path, or a piece of one, in a plain string parm (a File Cache's `sopoutput`, `cachename`
and `versionstr`). The executor finds those by following the node's own parm links. This checks that such a
parm takes a plain name or a path in the working directory only, that the order of the calls does not
matter, that a set lands in the parm that was checked, and that node paths, USD paths and patterns still
pass unchanged. Nothing is written to disk."""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.dirname(os.path.realpath(__file__)))))
import hou  # noqa: E402
from houdini_executor import server  # noqa: E402
from houdini_executor.handlers import material, parms, usd_author2  # noqa: E402

FAIL = []
BASE = os.path.realpath(server._effective_working_dir())  # noqa: SLF001
OUTSIDE = os.path.join(os.path.dirname(BASE), "hmcp_other", "a.bgeo.sc").replace("\\", "/")


def chk(label, cond):
    print(("  OK  " if cond else " FAIL ") + label)
    if not cond:
        FAIL.append(label)


def tries(fn, **params):
    """The error text if the call is refused, else None."""
    try:
        fn(params)
        return None
    except (ValueError, PermissionError) as exc:
        return str(exc)


def refused(label, node, parm, value, fn=parms.set_parm, key="parm"):
    before = node.parm(parm).rawValue()
    err = tries(fn, node=node.path(), value=value, **{key: parm})
    chk("refuses %s: %s = %r" % (label, parm, value), err is not None and node.parm(parm).rawValue() == before)


def accepted(label, node, parm, value, want=None, fn=parms.set_parm, key="parm"):
    err = tries(fn, node=node.path(), value=value, **{key: parm})
    got = node.parm(parm).unexpandedString()
    chk("accepts %s: %s = %r%s" % (label, parm, value, " (%s)" % err if err else ""),
        err is None and got == (value if want is None else want))


GEO = hou.node("/obj").createNode("geo", "hmcp_parm_paths")
STAGE = hou.node("/stage")
IN_DIR = os.path.join(BASE, "cache", "a.bgeo.sc")

# --- the pieces of a cache name, and the parms that hold the whole path ---------------------------------
for type_name in ("filecache::2.0", "rbdio::2.0", "vellumio::2.0", "kinefx::characterio::2.0"):
    n = GEO.createNode(type_name)
    for piece in ("cachename", "versionstr", "framestr"):
        if n.parm(piece) is not None:
            for value in ("/../../a", "a/b", "a\\b", "C:a", "..", " . "):
                refused(type_name, n, piece, value)
            accepted(type_name, n, piece, "smoke_v2")
    for whole in ("sopoutput", "cachedir"):
        refused(type_name, n, whole, OUTSIDE)
        refused(type_name, n, whole, "../a")
        accepted(type_name, n, whole, IN_DIR)

n = STAGE.createNode("filecache")
for piece in ("basename", "cachename", "versionstr"):
    refused("LOP filecache", n, piece, "../../a")
    accepted("LOP filecache", n, piece, "layout_v2")
refused("LOP filecache", n, "lopoutput", OUTSIDE)

# --- the order of the calls does not matter ---------------------------------------------------------------
n = GEO.createNode("filecache::2.0")
n.parm("enableversion").set(0)
refused("a piece that is switched off", n, "versionstr", "/../../a")
n.parm("filemethod").set(1)
refused("a piece while an explicit file is used", n, "cachename", "/../../a")

# --- links that take the "/" out, and links with a computed name ----------------------------------------------
n = STAGE.createNode("componentoutput")
accepted("a USD path that names a file", n, "rootprim", "/chair")
refused("a USD path that names a file", n, "rootprim", "/chair\\..\\a")
refused("componentoutput", n, "name", "../a")
refused("componentoutput", n, "filename", "../a.usd")
accepted("componentoutput", n, "filename", "chair.usd")
n = STAGE.createNode("karmacryptomatte")
n.parm("kinds_folder").set(2)
refused("a multiparm instance", n, "kindcryptoname2", "/../../a")
accepted("a multiparm instance", n, "kindcryptoname2", "CryptoKind_prop")

# --- what is not a file path passes unchanged ------------------------------------------------------------------
n = GEO.createNode("object_merge")
accepted("a node path", n, "objpath1", "../box1")
n = GEO.createNode("blast")
accepted("a group pattern", n, "group", "0-5 !3 @P.y>0 wall/*")
n = STAGE.createNode("setvariant")
accepted("a USD pattern", n, "primpattern1", "/World//Trees/* %type:Mesh")
n = STAGE.createNode("reference::2.0")
accepted("a USD path", n, "primpath1", "/World/chair")
n = hou.node("/out").createNode("hq_sim")
accepted("a server address", n, "hq_server", "render-farm:5000")

# --- a set lands in the parm that was checked -----------------------------------------------------------------
a, b = GEO.createNode("null", "ref_a"), GEO.createNode("null", "ref_b")
for node in (a, b):
    group = node.parmTemplateGroup()
    group.append(hou.StringParmTemplate("label", "Label", 1))
    node.setParmTemplateGroup(group)
for fn, key in ((parms.set_parm, "parm"), (material.shader_set_param, "param")):
    for how in ("text", "expression"):
        a.parm("label").set("keep")
        if how == "text":
            b.parm("label").set('`chs("../ref_a/label")`')
        else:
            b.parm("label").setExpression('chs("../ref_a/label")', hou.exprLanguage.Hscript)
        accepted("a parm that refers to another (%s)" % how, b, "label", "new", fn=fn, key=key)
        chk("  and leaves the other parm alone", a.parm("label").evalAsString() == "keep")

n = STAGE.createNode("componentoutput")
before = n.parm("lopoutput").unexpandedString()
refused("a parm that its node links to another", n, "assetidentifier", "chair")
chk("  and leaves the other parm alone", n.parm("lopoutput").unexpandedString() == before)

# --- shader_set_param follows the rules of set_parm ------------------------------------------------------------
shader = {"fn": material.shader_set_param, "key": "param"}
refused("code", GEO.createNode("python"), "python", "x", **shader)
refused("code", GEO.createNode("attribwrangle"), "snippet", "x", **shader)
refused("code", hou.node("/out").createNode("geometry"), "prerender", "x", **shader)
n = GEO.createNode("filecache::2.0")
refused("a piece", n, "cachename", "/../../a", **shader)
refused("a path", n, "sopoutput", OUTSIDE, **shader)
library = STAGE.createNode("materiallibrary")
n = library.createNode("mtlximage")
refused("a variable", n, "layer", "$HOME", **shader)
accepted("a color space", n, "filecolorspace", "srgb_texture", **shader)
accepted("a texture in the working directory", n, "file", os.path.join(BASE, "wood.png"), **shader)
accepted("an attribute name", library.createNode("mtlxgeompropvalue"), "geomprop", "Cd", **shader)

# --- usd_draw_mode names card textures after its pattern --------------------------------------------------------
count = len(STAGE.children())
for value in ("/World/../a", "/World\\a"):
    chk("usd_draw_mode refuses %r" % value, tries(usd_author2.usd_draw_mode, primpattern=value) is not None)
chk("  and leaves no node behind", len(STAGE.children()) == count)
chk("usd_draw_mode accepts a USD pattern",
    tries(usd_author2.usd_draw_mode, primpattern="/World//Trees/*") is None)

print("RESULT: %s" % ("FAIL (%d): %s" % (len(FAIL), "; ".join(FAIL)) if FAIL else "PASS"))
sys.exit(1 if FAIL else 0)
