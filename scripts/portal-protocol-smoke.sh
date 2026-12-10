#!/usr/bin/env bash
# Real D-Bus transport with a synthetic portal service; never the user's bus.
set -euo pipefail
[[ "${GITHUB_ACTIONS:-}" == true && -d "${RUNNER_TEMP:-}" ]] || exit 1
if [[ "${1:-}" == --session ]]; then
  [[ "${ABT_ISOLATED_PORTAL_TEST:-}" == 1 && "$ABT_PORTAL_ROOT" == "$RUNNER_TEMP"/abt-portal-* ]] || exit 1
  [[ "$HOME" == "$ABT_PORTAL_ROOT/home" && "$XDG_RUNTIME_DIR" == "$ABT_PORTAL_ROOT/runtime" && -n "${DBUS_SESSION_BUS_ADDRESS:-}" ]] || exit 1
  /usr/bin/python3 "$2" > "$ABT_PORTAL_ROOT/server.log" 2>&1 &
  pid=$!
  trap 'kill "$pid" 2>/dev/null || true; wait "$pid" 2>/dev/null || true; cat "$ABT_PORTAL_ROOT/server.log"' EXIT
  for _ in $(seq 1 100); do
    [[ -f "$ABT_PORTAL_ROOT/ready" ]] && break
    kill -0 "$pid"
    sleep 0.1
  done
  [[ -f "$ABT_PORTAL_ROOT/ready" ]]
  timeout --kill-after=3s 45s "$3"
  [[ ! -f "$ABT_PORTAL_ROOT/fallback-used" ]]
  [[ "$(grep -c '^ABT-PORTAL-RESPONSE ' "$ABT_PORTAL_ROOT/server.log")" == 5 ]]
  grep -q '^ABT-PORTAL-RESPONSE ABT cancel 1$' "$ABT_PORTAL_ROOT/server.log"
  grep -q '^ABT-PORTAL-THEME-READ nested-variant$' "$ABT_PORTAL_ROOT/server.log"
  grep -q '^ABT-PORTAL-THEME-SIGNAL light$' "$ABT_PORTAL_ROOT/server.log"
  echo 'ABT-PORTAL-PROTOCOL-PASS'
  exit 0
fi
[[ "$#" == 1 && -x "$1" ]] || exit 1
client="$(realpath "$1")"
server="$(realpath scripts/fixtures/portal_protocol_service.py)"
self="$(realpath "$0")"
root="$(mktemp -d "$RUNNER_TEMP/abt-portal-XXXXXXXX")"
trap 'rm -rf -- "$root"' EXIT
mkdir -m 700 "$root/home" "$root/runtime" "$root/config" "$root/cache" "$root/data" "$root/files" "$root/bin"
mkdir "$root/files/selected folder"
touch "$root/files/first book.pdf" "$root/files/sách thử.pdf"
# Reject fallback instead of letting Zenity open an invisible real dialog.
cat > "$root/bin/zenity" <<'SH'
#!/bin/sh
touch "$ABT_PORTAL_ROOT/fallback-used"
exit 99
SH
chmod 700 "$root/bin/zenity"
env -i PATH="$root/bin:/usr/bin:/bin" HOME="$root/home" XDG_RUNTIME_DIR="$root/runtime" \
  XDG_CONFIG_HOME="$root/config" XDG_CACHE_HOME="$root/cache" XDG_DATA_HOME="$root/data" \
  LANG=C.UTF-8 RUNNER_TEMP="$RUNNER_TEMP" GITHUB_ACTIONS=true \
  ABT_ISOLATED_PORTAL_TEST=1 ABT_PORTAL_ROOT="$root" \
  timeout --kill-after=5s 70s dbus-run-session -- bash "$self" --session "$server" "$client"
