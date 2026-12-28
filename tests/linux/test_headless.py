"""Start the built gateway the way an AI client does (headless, over stdin/stdout) and check that it
answers and serves its whole catalog. No Houdini needed.

    python3 tests/linux/test_headless.py gateway/target/release/houdini-bridge-mcp
"""
import json
import os
import stat
import subprocess
import sys
import tempfile

binary = os.path.abspath(sys.argv[1])
home = tempfile.mkdtemp(prefix="hmcp_headless_")
env = {"HOME": home, "PATH": os.environ["PATH"], "HMCP_GW_HEADLESS": "1"}
requests = [
    {"jsonrpc": "2.0", "id": 1, "method": "initialize",
     "params": {"protocolVersion": "2024-11-05", "capabilities": {}, "clientInfo": {"name": "ci", "version": "0"}}},
    {"jsonrpc": "2.0", "method": "notifications/initialized"},
    {"jsonrpc": "2.0", "id": 2, "method": "tools/list", "params": {}},
]
p = subprocess.Popen([binary], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                     env=env, cwd=home)
out, err = p.communicate("".join(json.dumps(r) + "\n" for r in requests).encode(), timeout=60)
replies = {}
for line in out.decode().splitlines():
    msg = json.loads(line)  # stdout must carry nothing but the protocol
    if "id" in msg:
        replies[msg["id"]] = msg
if 1 not in replies or 2 not in replies:
    sys.exit("no answer from the gateway:\n" + err.decode()[-2000:])
tools = replies[2]["result"]["tools"]
print("  OK  answers as", replies[1]["result"]["serverInfo"])
print("  OK  serves", len(tools), "tools")
if len(tools) < 1000:
    sys.exit("  FAIL  the catalog looks incomplete")

config = os.path.join(home, ".config", "houdini-bridge-mcp", "config.toml")
mode = stat.S_IMODE(os.stat(config).st_mode)
if mode != 0o600:
    sys.exit("  FAIL  config.toml holds the token but has mode %o" % mode)
print("  OK  only the owner can read config.toml")
print("headless gateway: ALL GREEN")
