# Setup on Linux

The bridge works the same way on Linux as on Windows. This page covers the steps that differ. For
everything else, follow the [README](../README.md).

> **Status: new.** The gateway, the firewall step, and the tests that need no Houdini license run on
> Linux in CI. The bridge has not been tried inside a real Houdini on Linux yet. If you try it, please
> open an issue and say how it went.

You need a Linux system that Houdini 21 supports, with systemd and nftables. Ubuntu, Debian, Rocky and
Fedora have both.

## 1. Get it

Download `houdini-bridge-mcp-linux-x86_64.tar.gz` from [Releases](../../../releases) and unpack it where
you want to keep it. Keep the files together: the program uses the folders beside it.

```
tar xzf houdini-bridge-mcp-linux-x86_64.tar.gz
cd houdini-bridge-mcp-linux-x86_64
./houdini-bridge-mcp
```

Or build it yourself with a [Rust toolchain](https://rustup.rs) and a C compiler:

```
cd gateway
cargo build --release
```

## 2. Install the package, set the folder, turn on auto-arm

Use the window as in Steps 2 and 3 of the README. The Houdini preference folder is `~/houdini21.0`,
unless `HOUDINI_USER_PREF_DIR` says otherwise.

## 3. Close the port to the network

The executor refuses to arm until this is done. Click **Harden network (firewall)** in the window, or
run the script yourself. Use the port shown in **Settings**:

```
sudo bash scripts/harden-firewall.sh --port 8765
```

After this, only your own computer can reach the port. The rule comes back by itself after a restart.

To let other computers on a trusted studio network reach it, name that network, and set
`"network_mode": "lan"` in `~/.houdini-bridge-mcp/arm.json`:

```
sudo bash scripts/harden-firewall.sh --port 8765 --mode lan --subnet 192.168.1.0/24
```

If `ufw` or `firewalld` is also running, allow the port there too for `lan` mode.

To undo it: `sudo bash scripts/harden-firewall.sh --port 8765 --remove`

The script adds one nftables table, one small systemd service that loads it, and one settings file that makes
the system's own nftables service load it again whenever that service clears the rules. Typing
`nft flush ruleset` yourself is different: it wipes every table on the computer, this one included, and
the executor cannot see that. Run the script again if you ever use that command.

## 4. Connect your AI client

Same block as Step 6 of the README, with the Linux path:

```json
{
  "mcpServers": {
    "houdini-bridge-mcp": {
      "command": "/home/you/houdini-bridge-mcp-linux-x86_64/houdini-bridge-mcp",
      "env": { "HMCP_GW_HEADLESS": "1" }
    }
  }
}
```

## What is different

- The `mem` tool reports system memory on Linux, but not graphics card memory. The warnings about low
  graphics memory therefore do not appear.
