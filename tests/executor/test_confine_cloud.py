"""Cloud-CI-safe SECURITY test: confined_path traversal + symlink-escape, WITHOUT a Houdini license.

`server.py` imports `hou`/`hwebserver` at module load, so we STUB them in sys.modules first (the
"hou-mock" approach) — then import the real `server` and exercise the real `confined_path`, which itself
uses only os/pathlib. This makes the executor's last-line-of-defense path jail a VISIBLE cloud-CI check
(previously only the Rust `confine_path` ran in CI; the Python `confined_path` needed a licensed hython).

Runs on a bare GitHub runner: `python tests/executor/test_confine_cloud.py` (exit 0 = pass).
The full, hython-only boundary test stays in test_confinement.py."""
import json
import os
import sys
import types
import tempfile

# --- stub the Houdini modules so `import hou` / `import hwebserver` succeed off a licensed box -------
for _name in ("hou", "hwebserver"):
    if _name not in sys.modules:
        sys.modules[_name] = types.ModuleType(_name)

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.dirname(os.path.realpath(__file__)))))
from houdini_executor import server  # noqa: E402

FAIL = []


def chk(label, cond):
    print(("  OK  " if cond else " FAIL ") + label)
    if not cond:
        FAIL.append(label)


# Pin the confinement root deterministically (bypass arm.json / global WORKING_DIR across any host).
BASE = os.path.realpath(tempfile.mkdtemp(prefix="hmcp_ci_confine_"))
server._effective_working_dir = lambda: BASE  # noqa: SLF001 — test seam

# 1. accepts a path under the root
inside = os.path.join(BASE, "sub", "ok.txt")
try:
    chk("accepts in-dir path", server.confined_path(inside) == os.path.realpath(inside))
except Exception as e:  # noqa: BLE001
    chk("accepts in-dir path (raised %r)" % e, False)

# 2. rejects an absolute path outside the root
try:
    server.confined_path(os.path.realpath(os.sep))
    chk("rejects absolute-outside", False)
except PermissionError:
    chk("rejects absolute-outside", True)

# 3. rejects a parent-traversal escape
try:
    server.confined_path(os.path.join(BASE, "..", "escape.txt"))
    chk("rejects ../ traversal", False)
except PermissionError:
    chk("rejects ../ traversal", True)

# 4. rejects a SYMLINK-escape (the audit's crux Windows vector): a link inside the root that points
#    outside must not tunnel out — confined_path realpath-resolves the link before checking containment.
outside = os.path.realpath(tempfile.mkdtemp(prefix="hmcp_ci_outside_"))
link = os.path.join(BASE, "sneaky_link")
try:
    os.symlink(outside, link, target_is_directory=True)
    have_symlink = True
except (OSError, NotImplementedError, AttributeError):
    have_symlink = False  # no symlink privilege on this runner -> skip (do NOT fail the suite)
if have_symlink:
    try:
        server.confined_path(os.path.join(link, "escape.txt"))
        chk("rejects symlink-escape", False)
    except PermissionError:
        chk("rejects symlink-escape", True)
else:
    print("  SKIP symlink-escape (no symlink privilege on this host)")

# 5. rejects a path inside the bridge CONFIG / trust-root dir even when the working dir is an ANCESTOR of
#    it (the arm.json-rewrite vector, red-team #8). Simulate the mis-config by pointing _CONFIG_DIR at a
#    subdir of the working root, then confirm arm.json there is refused though it is "under" the root.
cfg_dir = os.path.join(BASE, ".houdini-bridge-mcp")
os.makedirs(cfg_dir, exist_ok=True)
server._CONFIG_DIR = os.path.realpath(cfg_dir)  # noqa: SLF001 — test seam (mimic working_dir ancestor)
try:
    server.confined_path(os.path.join(cfg_dir, "arm.json"))
    chk("rejects a path inside the config/trust-root dir", False)
except PermissionError:
    chk("rejects a path inside the config/trust-root dir", True)
# a normal in-dir path still works with the guard installed
try:
    ok_path = os.path.join(BASE, "normal", "ok.txt")
    chk("still accepts a normal in-dir path with the config guard on",
        server.confined_path(ok_path) == os.path.realpath(ok_path))
except Exception as e:  # noqa: BLE001
    chk("still accepts a normal in-dir path (raised %r)" % e, False)

# 6. Houdini variables in a path. The same lists are in gateway/src/tools/tests.rs.
def refused(fn, *args, error=(PermissionError, ValueError)):
    try:
        fn(*args)
        return False
    except error:
        return True


for good in ("cache/smoke.$F4.vdb", "cache/smoke_${F4}_v1.vdb", "${OS}2.obj", "$F.obj", "$FF.obj",
             "$T.obj", "${T}.obj", "$OS.obj", "$OS/$OS.$F4.exr", "${OS}/a.$F.b", "$F4$OS.obj", "bake/$(CHANNEL).png", "bake/tile_$(X)_$(Y).$F.png"):
    # Always forward slashes here: Houdini drops a backslash in front of a `$`.
    want = os.path.join(BASE, good).replace("\\", "/")
    chk("allows " + good, not refused(server.confined_path, os.path.join(BASE, good))
        and server.confined_path(os.path.join(BASE, good)) == want)
for bad in ("$HIP/a.obj", "$JOB/a.obj", "$NAME/a.obj", "a_$SF.obj", "a_$ST.obj", "a_$N.obj", "$F0.obj", "$F10.obj",
            "$F4X.obj", "$f.obj", "$OS_a.obj", "$F4\u00e9.obj", "${F.obj", "${}.obj", "${ F }.obj", "${NAME}.obj",
            "${F4X}.obj", "$$F.obj", "$.obj", "a$", "$(CHANNEL)/a.png", "$(NAME).png", "$(${F}X).png", "$F4../a.obj",
            ".$F4./a.obj", ".${OS}./a.obj"):
    chk("refuses " + ascii(bad), refused(server.confined_path, os.path.join(BASE, bad), error=PermissionError))
for bad in ("$F4:e", "${F4:e}", "${F4}:e", "a\\$F4"):
    chk("refuses " + bad, refused(server._check_variables, [bad], error=PermissionError))  # noqa: SLF001
# 6b. A path is one path. Some nodes split a value at the spaces and read each part as a file.
for good in ("my shots/a b.usd", "shot 01, take 2/a.usd", "a - b.usd", "Bob's shots/a.usd", "wait ...usd"):
    chk("allows " + good, not refused(server.confined_path, os.path.join(BASE, good)))
for bad in ("a.usd /b/c.usd", "a.usd  //server/c.usd", "a.usd C:/c.usd", "a.usd\tC:c.usd", "a.usd\n/c.usd", 'a.usd "/b/c.usd"',
            '"a.usd" "/b/c.usd"', "a.usd '/b/c.usd", "a.usd ../c.usd", "a.usd ~/c.usd", "a.usd;/c.usd", "a.usd,/c.usd",
            "a.usd file:c.usd", "a.usd file:///b/c.usd", "d/e/a.usd b/../../../c.usd", "d/a.usd\tb/../c.usd", "d/a.usd\nb/../c.usd"):
    chk("refuses " + ascii(bad), refused(server.confined_path, os.path.join(BASE, bad), error=PermissionError))
chk("allows a step up without a space", not refused(server.confined_path, os.path.join(BASE, "d/../a.usd")))
chk("a list item without a space is unchanged", server.list_item(os.path.join("x", "a.usd")) == os.path.join("x", "a.usd"))
for item in ("a b.usd", "a\tb.usd", "Bob's.usd"):
    chk("quotes the list item " + ascii(item), server.list_item(os.path.join("x", item)) == '"x/%s"' % item)
chk("refuses a quote in a list item", refused(server.list_item, 'a".usd', error=PermissionError))
for good in ("smoke", "smoke_v1.2", "$OS", "$OS.$F4", "$(CHANNEL)", "*crag.usd", "wood_\u00e9"):
    chk("allows the name " + ascii(good), not refused(server.safe_name, good) and server.safe_name(good) == good)
for bad in ("../a", "a/b", "a\\b", "C:a", "..", "$HIPNAME", "${F:e}", ".${F}."):
    chk("refuses the name " + bad, refused(server.safe_name, bad))

# A working directory with a variable in its name gets a clear message; a `$` at the end of a name, as in
# a hidden share, stays a plain character.
for folder, works in (("shots$ZZ", False), ("shots$", True)):
    named = os.path.join(BASE, folder)
    server._effective_working_dir = lambda named=named: named  # noqa: SLF001
    try:
        server.confined_path(os.path.join(named, "a.$F4.obj"))
        chk("working directory %s works" % folder, works)
    except PermissionError as e:
        chk("working directory %s is refused clearly" % folder, not works and "working directory has a `$`" in str(e))
server._effective_working_dir = lambda: BASE  # noqa: SLF001

# 7. _dispatch refuses a backtick anywhere in the params BEFORE the handler runs: Houdini would run the
#    text between backticks as an expression, even in a parm that was set as a literal.
class _Response:
    def __init__(self, body, status=200, **_kw):
        self.body, self.status = body, status


class _Request:
    def __init__(self, params):
        self._body = json.dumps(params).encode()

    def body(self):
        return self._body


sys.modules["hwebserver"].Response = _Response
server.run_on_main = lambda fn, params: fn(params)
seen = []
server._REGISTRY["_backtick_probe"] = {"fn": lambda p: seen.append(p) or {}, "auth": False}  # noqa: SLF001
for label, bad in (
        ("a plain value", {"a": '`pythonexprs("1+1")`'}),
        ("the middle of a value", {"a": "name_`1+1`_x"}),
        ("a list", {"a": ["ok", "`1`"]}),
        ("a nested dict", {"a": [{"b": {"c": "`1`"}}]}),
        ("a key", {"`1`": 1}),
        ("a JSON string that a handler decodes later", {"a": r'["\u0060 1 \u0060"]'})):
    seen.clear()
    status = server._dispatch("_backtick_probe", _Request(bad)).status  # noqa: SLF001
    chk("refuses a backtick in " + label, status == 400 and not seen)
good = {"a": "wood_01 $F4 'quoted' [1,2]", "b": 1.5, "c": [True, None, "x"], "d": {"e": "C:\\work\\out.usd"}}
seen.clear()
status = server._dispatch("_backtick_probe", _Request(good)).status  # noqa: SLF001
chk("passes ordinary params through unchanged", status == 200 and seen == [good])
del server._REGISTRY["_backtick_probe"]  # noqa: SLF001

print("confined_path cloud test:", "ALL GREEN" if not FAIL else "FAILURES: %s" % FAIL)
sys.exit(0 if not FAIL else 1)
