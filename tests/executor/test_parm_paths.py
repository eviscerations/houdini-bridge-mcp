"""set_parm / shader_set_param / usd_draw_mode: string parms that a node builds a file path from.

Many nodes keep a path, or a piece of one, in a plain string parm (a File Cache's `sopoutput`, `cachename`
and `versionstr`). The executor finds those by following the node's own parm links. This checks that such a
parm takes a plain name or a path in the working directory only, that the order of the calls does not
matter, that a set lands in the parm that was checked, and that node paths, USD paths and patterns still
pass unchanged. One small USD file is written to the working directory and removed again."""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.dirname(os.path.realpath(__file__)))))
import hou  # noqa: E402
from houdini_executor import server  # noqa: E402
from houdini_executor.handlers import material, parms, render_waveB, usd, usd_author2  # noqa: E402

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

# --- a node that builds its inside on first use ------------------------------------------------------------------
for piece in ("datasetbasename", "kernelbasename"):
    n = hou.node("/obj").createNode("topnet").createNode("ml_regressionkernel")
    refused("a new ml_regressionkernel", n, piece, "../../a")
    accepted("ml_regressionkernel", n, piece, "set_v2")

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

# --- a plain string with a button that picks a file ------------------------------------------------------------
ELSEWHERE = (OUTSIDE, "../a.usd", "..", "x/../../a.usd", "..\\a.usd", "/abs/a.usd", "//server/a.usd", "\\\\server\\a.usd")
A_USD = os.path.join(BASE, "a.usd")
for where, type_name, name in ((STAGE, "reference::2.0", "filepath1"), (STAGE, "componentgeometry", "sourceusdref"),
                               (STAGE, "componentgeometry", "sourceproxyusdref"),
                               (STAGE, "componentgeometry", "sourcesimproxyusdref"),
                               (STAGE, "editmaterialproperties", "reffilepath"),
                               (STAGE, "materialvariation", "string1"),
                               (hou.node("/obj").createNode("cop2net"), "font", "font")):
    n = where.createNode(type_name)
    for fn, key in ((parms.set_parm, "parm"), (material.shader_set_param, "param")):
        for value in ELSEWHERE:
            refused(type_name, n, name, value, fn=fn, key=key)
        accepted(type_name, n, name, A_USD, fn=fn, key=key)
        accepted(type_name, n, name, "assets/a.usd", os.path.join(BASE, "assets", "a.usd"), fn=fn, key=key)
        if name in ("string1", "font"):  # the others take files only
            accepted(type_name, n, name, "Lato Bold", fn=fn, key=key)
n = hou.node("/obj").createNode("topnet").createNode("hqueuescheduler")
refused("hqueuescheduler", n, "pdg_workingdir", "../a")
refused("hqueuescheduler", n, "pdg_workingdir", "//server/a")

# --- several files in one value: Houdini splits it at the spaces, so each file is checked by itself ---------------
def item(*parts):
    return server.list_item(os.path.join(BASE, *parts))


SPACED = os.path.join(BASE, "hmcp parm paths", "a b.usda")
os.makedirs(os.path.dirname(SPACED), exist_ok=True)
with open(SPACED, "w") as f:
    f.write('#usda 1.0\n(\n    defaultPrim = "a"\n)\ndef Xform "a"\n{\n}\n')
for type_name, name in (("reference::2.0", "filepath1"), ("assetreference", "filepath"),
                        ("componentgeometry", "sourceusdref"), ("editmaterialproperties", "reffilepath")):
    n = STAGE.createNode(type_name)
    for fn, key in ((parms.set_parm, "parm"), (material.shader_set_param, "param")):
        for gap in (" ", "\t", "\n"):
            for second in (OUTSIDE, '"%s"' % OUTSIDE, "'%s'" % OUTSIDE, "../a.usd", "b/../../a.usd", "x/../../../a.usd", "/abs/a.usd",
                           "//server/a.usd", "~/../../a.usd", "$HIP/../a.usd", "file:a.usd", "file:///abs/a.usd"):
                refused("a second path in " + type_name, n, name, "a.usd%s%s" % (gap, second), fn=fn, key=key)
            accepted("two names in " + type_name, n, name, "a.usd%sb.usd" % gap,
                     item("a.usd") + " " + item("b.usd"), fn=fn, key=key)
        for unclear in ('a.usd"b.usd"', '"a.usd', '"a.usd""b.usd"', "a.usd'b.usd'"):
            refused("a value that cannot be split in " + type_name, n, name, unclear, fn=fn, key=key)
        accepted("quotes in " + type_name, n, name, '"my shots/a b.usd" c.usd',
                 item("my shots", "a b.usd") + " " + item("c.usd"), fn=fn, key=key)
        for one in (SPACED, '"%s"' % SPACED, "hmcp parm paths/a b.usda"):
            accepted("one file with spaces in " + type_name, n, name, one, item("hmcp parm paths", "a b.usda"), fn=fn, key=key)
        accepted(type_name, n, name, "", fn=fn, key=key)
n = STAGE.createNode("reference::2.0")
parms.set_parm({"node": n.path(), "parm": "filepath1", "value": SPACED})
n.parm("primpath1").set("/a")
chk("Houdini reads the file with spaces", any(os.path.realpath(x.realPath) == os.path.realpath(SPACED)
                                              for x in n.stage().GetUsedLayers() if x.realPath))
n = hou.node(usd.usd_import({"path": SPACED})["node"])
chk("usd_import takes a file with spaces as one", n.parm("filepath1").unexpandedString() == item("hmcp parm paths", "a b.usda"))
chk("usd_import takes one file", tries(usd.usd_import, path=os.path.join(BASE, "a.usd b/../../c.usd")) is not None)
n = hou.node(usd.usd_import({"path": os.path.join(BASE, "a.usd b.usd")})["node"])
chk("usd_import never makes two files of one path", n.parm("filepath1").unexpandedString() == item("a.usd b.usd"))
os.remove(SPACED)
os.rmdir(os.path.dirname(SPACED))

# --- what is not a file path passes unchanged ------------------------------------------------------------------
n = GEO.createNode("object_merge")
accepted("a node path", n, "objpath1", "../box1")
n = GEO.createNode("blast")
accepted("a group pattern", n, "group", "0-5 !3 @P.y>0 wall/*")
n = STAGE.createNode("setvariant")
accepted("a USD pattern", n, "primpattern1", "/World//Trees/* %type:Mesh")
n = STAGE.createNode("reference::2.0")
accepted("a USD path", n, "primpath1", "/World/chair")
accepted("a USD path that is picked from a file", n, "filerefprimpath1", "/World/chair")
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

# --- karma_render_products puts the product name into the image name ------------------------------------------------
count = len(STAGE.children())
for value in ("x/../../a", "a/b", "a\\b", "..", "C:a", "$HIPNAME"):
    chk("karma_render_products refuses %r" % value, tries(render_waveB.karma_render_products, product_name=value) is not None)
chk("  and leaves no node behind", len(STAGE.children()) == count)
made = hou.node(render_waveB.karma_render_products({"product_name": "beauty"})["node"])
chk("karma_render_products accepts a plain name", made.parm("primname_0").evalAsString() == "beauty")
refused("karmarenderproducts", made, "primname_0", "x/../../a")
refused("karmarenderproducts", made, "primname_0", "a/b")
accepted("karmarenderproducts", made, "primname_0", "beauty_v2")

print("RESULT: %s" % ("FAIL (%d): %s" % (len(FAIL), "; ".join(FAIL)) if FAIL else "PASS"))
sys.exit(1 if FAIL else 0)
