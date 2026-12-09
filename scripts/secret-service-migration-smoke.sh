#!/usr/bin/env bash
# Only synthetic values on ephemeral GitHub-hosted runners, never a real user keyring.
set -euo pipefail
[[ "${GITHUB_ACTIONS:-}" == true && -n "${RUNNER_TEMP:-}" && -d "$RUNNER_TEMP" ]] || { echo 'CI-only fixture'; exit 1; }
if [[ "${1:-}" == --session ]]; then
  [[ "${ABT_ISOLATED_KEYRING_TEST:-}" == 1 && "${HOME:-}" == "$RUNNER_TEMP"/abt-secret-service-* ]] || exit 1
  [[ "$XDG_DATA_HOME" == "$HOME/data" && "$XDG_RUNTIME_DIR" == "$HOME/runtime" && -n "${DBUS_SESSION_BUS_ADDRESS:-}" ]] || exit 1
  old="$2"
  new="$3"
  unset OPENAI_API_KEY
  # The test password is synthetic; stdin only, never an actual account credential.
  printf '%s' 'synthetic-ci-unlock' | gnome-keyring-daemon --unlock --components=secrets >/dev/null
  printf '%s' 'synthetic-warmup' | timeout 15s secret-tool store --label='ABT isolated fixture warmup' abt-ci warmup
  timeout 15s secret-tool clear abt-ci warmup
  timeout 15s "$old" write-v1
  timeout 15s "$new" read-v1
  timeout 15s "$new" write-v2
  timeout 15s "$old" read-v2
  timeout 15s "$old" delete
  timeout 15s "$new" absent
  timeout 15s "$new" write-v2
  timeout 15s "$old" read-v2
  timeout 15s "$new" delete
  timeout 15s "$old" absent
  timeout 15s "$new" delete
  timeout 15s "$old" write-v1
  timeout 15s "$new" read-v1
  timeout 15s "$new" delete
  # The candidate must not silently succeed with a missing Secret Service.
  set +e
  DBUS_SESSION_BUS_ADDRESS="unix:path=$HOME/missing-bus" timeout 10s "$new" write-v1 >/dev/null 2>&1
  result=$?
  set -e
  [[ "$result" -ne 0 && "$result" -ne 124 && "$result" -ne 137 ]] || { echo 'Missing service did not fail promptly'; exit 1; }
  echo 'ABT-SECRET-SERVICE-MIGRATION-PASS: old/new read, overwrite, deletion and fail-closed behavior'
  exit 0
fi
[[ "$#" == 2 && -x "$1" && -x "$2" ]] || exit 1
old="$(realpath "$1")"
new="$(realpath "$2")"
self="$(realpath "$0")"
root="$(mktemp -d "$RUNNER_TEMP/abt-secret-service-XXXXXXXX")"
trap 'rm -rf -- "$root"' EXIT
chmod 700 "$root"
mkdir -m 700 "$root/data" "$root/config" "$root/cache" "$root/runtime"
env -u OPENAI_API_KEY -u DBUS_SESSION_BUS_ADDRESS -u GNOME_KEYRING_CONTROL -u SSH_AUTH_SOCK -u DBUS_STARTER_ADDRESS -u DBUS_STARTER_BUS_TYPE \
  HOME="$root" XDG_DATA_HOME="$root/data" XDG_CONFIG_HOME="$root/config" XDG_CACHE_HOME="$root/cache" XDG_RUNTIME_DIR="$root/runtime" \
  ABT_ISOLATED_KEYRING_TEST=1 timeout --kill-after=5s 150s dbus-run-session -- bash "$self" --session "$old" "$new"
