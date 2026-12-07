#!/usr/bin/env bash
# 📡 Signals → https://194-242-56-10.sslip.io/m/gh
# Print the parameter/soundness report (Plonky3 p3-security) for every named set.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
bin="${BIN:-$here/../target/release/plonky3-tx}"
for s in U2 U3 U4 J4 J5; do
  echo "################ set $s: $("$here/sets.sh" "$s")"
  # shellcheck disable=SC2046
  "$bin" info $("$here/sets.sh" "$s")
done
