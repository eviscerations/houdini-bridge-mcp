#!/usr/bin/env bash
# Manage the firewall rule that scopes the houdini-bridge-mcp executor port's network reach (Linux).
# This is the Linux counterpart of harden-firewall.ps1.
#
# The in-Houdini executor serves on a local HTTP port, but SideFX `hwebserver.run()` cannot bind
# 127.0.0.1 only: it listens on all interfaces. This script sets the boundary with nftables:
#
#   --mode loopback (default)  Only this computer can reach the port.
#   --mode lan --subnet CIDR   This computer and that network can reach the port, nothing else.
#                              Token auth still gates every call. A deliberate opt-in.
#
# The rule is loaded by a small systemd service, so it comes back after a restart and the executor can
# see that it is in place without needing root. The executor refuses to arm unless the service that
# matches its network_mode is active.
#
# The rule can only close the port further. If another firewall on this computer (ufw, firewalld)
# already blocks it, lan mode also needs that firewall to allow the port.
#
# Usage:
#   sudo bash scripts/harden-firewall.sh [--port 8766] [--mode loopback]
#   sudo bash scripts/harden-firewall.sh  --port 8766 --mode lan --subnet 192.168.1.0/24
#   sudo bash scripts/harden-firewall.sh  --port 8766 --remove
set -euo pipefail
export PATH=/usr/sbin:/usr/bin:/sbin:/bin

port=8766 mode=loopback subnet="" remove=0
die() { echo "harden-firewall: $*" >&2; exit 1; }
need() { [ "$#" -ge 2 ] || die "$1 needs a value"; }

while [ "$#" -gt 0 ]; do
  case "$1" in
    --port)    need "$@"; port=$2; shift 2 ;;
    --mode)    need "$@"; mode=$2; shift 2 ;;
    --subnet)  need "$@"; subnet=$2; shift 2 ;;
    --remove)  remove=1; shift ;;
    -h|--help) sed -n '2,/^set -euo/{/^set -euo/d;s/^# \{0,1\}//;p}' "$0"; exit 0 ;;
    *)         die "unknown option: $1 (try --help)" ;;
  esac
done

[[ $port =~ ^[1-9][0-9]{0,4}$ ]] && [ "$port" -le 65535 ] || die "--port must be 1 to 65535"
case "$mode" in
  loopback) [ -z "$subnet" ] || die "--subnet only applies to --mode lan" ;;
  lan)      [ "$remove" = 1 ] || [[ $subnet =~ ^[0-9]{1,3}(\.[0-9]{1,3}){3}/[0-9]{1,2}$ ]] ||
              die "--mode lan needs --subnet with your studio network, for example 192.168.1.0/24" ;;
  *)        die "--mode must be loopback or lan" ;;
esac
[ "$(id -u)" = 0 ] || die "root is needed to change the firewall. Run: sudo bash $0 ..."
command -v systemctl >/dev/null || die "systemd is needed, and this system does not have it"
nft=$(command -v nft) || die "nftables is needed. Install the 'nftables' package and run this again"

# These names must match firewall_rule_name() in houdini_executor/server.py.
deny=houdini-bridge-mcp-deny-inbound-$port.service
allow=houdini-bridge-mcp-allow-lan-$port.service
table=houdini_bridge_mcp_$port
conf_dir=/etc/houdini-bridge-mcp
rules=$conf_dir/firewall-$port.nft
follow=/etc/systemd/system/nftables.service.d/houdini-bridge-mcp-$port.conf

if [ "$remove" = 1 ]; then
  for unit in "$deny" "$allow"; do
    systemctl disable --now "$unit" >/dev/null 2>&1 || true
    rm -f "/etc/systemd/system/$unit"
  done
  rm -f "$rules" "$follow"
  rmdir "$conf_dir" "${follow%/*}" 2>/dev/null || true
  systemctl daemon-reload
  echo "Removed the firewall rule for port $port. The executor will refuse to arm until you run"
  echo "this script again, or set allow_insecure_bind in arm.json."
  exit 0
fi

if [ "$mode" = loopback ]; then
  unit=$deny other=$allow
  match='iifname != "lo" tcp dport '$port' drop'
else
  unit=$allow other=$deny
  match='iifname != "lo" ip saddr != '$subnet' tcp dport '$port' drop
    iifname != "lo" meta nfproto ipv6 tcp dport '$port' drop'
fi

mkdir -p "$conf_dir"
tmp=$(mktemp "$conf_dir/.firewall.XXXXXX")
trap 'rm -f "$tmp"' EXIT
# The first two lines make loading it again replace the old table in one step.
cat > "$tmp" <<RULES
table inet $table
delete table inet $table
table inet $table {
  chain input {
    type filter hook input priority -10; policy accept;
    $match
  }
}
RULES
"$nft" -c -f "$tmp" || die "nftables did not accept the rule (see the message above)"
chmod 644 "$tmp"
mv -f "$tmp" "$rules"

# Starting, reloading or stopping the system's own nftables service wipes every table, this one too.
# These lines make it load this rule again right after, so the service below never claims a rule that is
# gone.
mkdir -p "${follow%/*}"
cat > "$follow" <<FOLLOW
[Service]
ExecStartPost=-$nft -f $rules
ExecReload=-$nft -f $rules
ExecStopPost=-$nft -f $rules
FOLLOW

# Loaded before the network comes up.
cat > "/etc/systemd/system/$unit" <<UNIT
[Unit]
Description=Firewall rule for the houdini-bridge-mcp executor port $port ($mode)
DefaultDependencies=no
After=local-fs.target nftables.service
Before=network-pre.target shutdown.target
Wants=network-pre.target
Conflicts=shutdown.target

[Service]
Type=oneshot
RemainAfterExit=yes
ExecStart=$nft -f $rules
ExecReload=$nft -f $rules
ExecStop=-$nft delete table inet $table

[Install]
WantedBy=multi-user.target
UNIT

systemctl daemon-reload
# Stop the other mode first: both modes share one table, and stopping a service deletes it.
if [ -e "/etc/systemd/system/$other" ]; then
  systemctl disable --now "$other" >/dev/null 2>&1 || true
  rm -f "/etc/systemd/system/$other"
  systemctl daemon-reload
fi
systemctl enable "$unit" >/dev/null 2>&1 || die "could not enable $unit"
systemctl restart "$unit" || die "could not start $unit. Details: systemctl status $unit"

if [ "$mode" = loopback ]; then
  echo "Mode: loopback. Only this computer can reach port $port."
else
  echo "Mode: lan. This computer and $subnet can reach port $port. Token auth still applies."
  echo "Set \"network_mode\": \"lan\" in ~/.houdini-bridge-mcp/arm.json so the executor expects this rule."
fi
echo "Service: $unit. Run again with --remove to undo, or with another --mode to switch."
