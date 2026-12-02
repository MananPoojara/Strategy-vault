#!/bin/bash
# Build a pack, run the G0-G8 gates, and prove reproducibility with a second independent build.
# Bounded: memory-capped scope, low CPU/IO priority, 4 cores. No engine calls, no LLM calls, no writes outside OUT.
# usage: check.sh OUT_DIR [--author ID ...] [--previous PACK_DIR]
#   env RUN_DIR (default: the int-1202f snapshot run), STAMP (default: live-captures/current/STAMP.json)
set -euo pipefail
HERE=$(cd "$(dirname "$0")" && pwd); REPO=$(cd "$HERE/../../../.." && pwd)
OUT=$1; shift
ARGS=(); PREV=()
while [ $# -gt 0 ]; do case "$1" in --author) ARGS+=(--author "$2"); shift 2;; --previous) PREV=(--previous "$2"); shift 2;; *) echo "unknown $1"; exit 2;; esac; done
RUN_DIR=${RUN_DIR:-/home/server/.cache/strategy-vault-webapp/claude-continuation-20261020/snapshot-refresh/runs/int-1202f}
STAMP=${STAMP:-/home/server/.cache/strategy-vault-webapp/live-captures/current/STAMP.json}
cap(){ systemd-run --user --scope -q -p MemoryHigh=${KG_MEM_HIGH:-2G} -p MemoryMax=${KG_MEM_MAX:-3G} nice -n 19 ionice -c3 taskset -c 0-3 "$@"; }
build(){ cap python3 -I "$HERE/build_layer_a.py" --run-dir "$RUN_DIR" --authors-dir "$REPO/Context/guru/frontend/react/src/catalogue/authors" \
  --ontology "$REPO/docs/kg/ONTOLOGY.json" --stamp "$STAMP" --out "$1" "${ARGS[@]}"; }
mkdir -p "$OUT/a" "$OUT/b"
A=$(build "$OUT/a"); B=$(build "$OUT/b")
echo "build 1: $A"; echo "build 2: $B"
h(){ (cd "$1" && find . -type f ! -name MANIFEST.json ! -name GATES.json | LC_ALL=C sort | xargs sha256sum); }
if diff <(h "$A") <(h "$B") >/dev/null; then echo "G8 proof: two builds byte-identical ($(h "$A" | wc -l) files, outputs digest $(h "$A" | sha256sum | cut -c1-16))"; else echo "G8 proof FAILED: builds differ"; diff <(h "$A") <(h "$B") | head; exit 1; fi
cap python3 -I "$HERE/verify_graph.py" "$A" "${PREV[@]}"
