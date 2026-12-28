#!/usr/bin/env bash
# Prove that scripts/harden-firewall.sh really closes the executor port on Linux. Needs root, because it
# changes the firewall and sets up a pretend second computer (a network namespace). It undoes both at
# the end. Meant for CI: it also restarts this machine's nftables service, which clears other rules.
#
#   sudo bash tests/linux/test_firewall.sh
set -uo pipefail
cd "$(dirname "$0")/../.."
port=8766 ns=hmcp-test fails=0 work=$(mktemp -d)
harden() { bash scripts/harden-firewall.sh --port "$port" "$@" >"$work/out" 2>&1; }

cleanup() {
  harden --remove
  [ -n "${server:-}" ] && kill "$server" 2>/dev/null
  ip netns del "$ns" 2>/dev/null
  rm -rf "$work"
}
trap cleanup EXIT

check() { # name, expected, actual
  if [ "$2" = "$3" ]; then echo "  OK  $1"; else echo "  FAIL  $1 (expected $2, got $3)"; fails=$((fails + 1)); fi
}
reach() { "$@" -s -o /dev/null --max-time 3 && echo open || echo closed; }
from_other4() { reach ip netns exec "$ns" curl "http://10.99.0.1:$port/"; }
from_other6() { reach ip netns exec "$ns" curl -g "http://[fd99::1]:$port/"; }
from_here()   { reach curl "http://127.0.0.1:$port/"; }
# The executor's own check, run as a normal user, with Houdini's modules stubbed out.
gate() {
  setpriv --reuid="${SUDO_UID:-65534}" --regid="${SUDO_GID:-65534}" --clear-groups env HOME=/tmp PYTHONDONTWRITEBYTECODE=1 python3 -c '
import sys, types
for m in ("hou", "hwebserver"):
    sys.modules[m] = types.ModuleType(m)
from houdini_executor import server
print("arms" if server.firewall_gate_satisfied(int(sys.argv[1]), sys.argv[2]) else "refuses")' "$port" "$1"
}

# A second computer on 10.99.0.0/24, plugged into this one.
ip netns add "$ns"
ip link add hmcp0 type veth peer name eth0 netns "$ns"
ip addr add 10.99.0.1/24 dev hmcp0
ip addr add fd99::1/64 dev hmcp0 nodad
ip link set hmcp0 up
ip -n "$ns" addr add 10.99.0.2/24 dev eth0
ip -n "$ns" addr add fd99::2/64 dev eth0 nodad
ip -n "$ns" link set eth0 up

# Listen on every interface, as hwebserver does.
python3 -m http.server "$port" --bind :: --directory "$work" >/dev/null 2>&1 &
server=$!
for _ in $(seq 20); do [ "$(from_here)" = open ] && break; sleep 0.5; done

echo "before the script"
check "other computer, IPv4" open "$(from_other4)"
check "other computer, IPv6" open "$(from_other6)"
check "executor" refuses "$(gate loopback)"

closed_to_network() {
  check "other computer, IPv4" closed "$(from_other4)"
  check "other computer, IPv6" closed "$(from_other6)"
  check "this computer" open "$(from_here)"
}

echo "loopback mode"
harden --mode loopback || { cat "$work/out"; fails=$((fails + 1)); }
closed_to_network
check "executor, network_mode loopback" arms "$(gate loopback)"
check "executor, network_mode lan" refuses "$(gate lan)"

echo "loopback mode, run a second time"
harden --mode loopback || { cat "$work/out"; fails=$((fails + 1)); }
closed_to_network

if systemctl cat nftables.service >/dev/null 2>&1; then
  for action in start restart reload stop; do
    echo "after the system's nftables service does a $action"
    systemctl "$action" nftables.service
    sleep 1
    closed_to_network
  done
fi

echo "lan mode, other computer on the allowed network"
harden --mode lan --subnet 10.99.0.0/24 || { cat "$work/out"; fails=$((fails + 1)); }
check "other computer, IPv4" open "$(from_other4)"
check "other computer, IPv6" closed "$(from_other6)"
check "this computer" open "$(from_here)"
check "executor, network_mode lan" arms "$(gate lan)"
check "executor, network_mode loopback" refuses "$(gate loopback)"

echo "lan mode, other computer outside the allowed network"
harden --mode lan --subnet 192.168.250.0/24 || { cat "$work/out"; fails=$((fails + 1)); }
closed_to_network

echo "bad input is refused"
for bad in "--port 0" "--port 70000" "--port x" "--mode wan" "--mode lan" "--mode lan --subnet 999.1.1.1/24" "--subnet 10.0.0.0/8"; do
  # shellcheck disable=SC2086
  if harden $bad; then r=accepted; else r=refused; fi
  check "$bad" refused "$r"
done
check "the rule in place is untouched, executor" arms "$(gate lan)"

echo "after --remove"
harden --remove || { cat "$work/out"; fails=$((fails + 1)); }
check "other computer, IPv4" open "$(from_other4)"
check "executor, network_mode lan" refuses "$(gate lan)"
check "leftover files" 0 "$(ls -d /etc/houdini-bridge-mcp /etc/systemd/system/houdini-bridge-mcp-* \
  /etc/systemd/system/nftables.service.d/houdini-bridge-mcp-* 2>/dev/null | wc -l)"

if [ "$fails" = 0 ]; then echo "linux firewall: ALL GREEN"; else echo "linux firewall: $fails FAILED"; exit 1; fi
