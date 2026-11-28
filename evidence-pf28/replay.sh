#!/usr/bin/env bash
# Replays the red/green unit evidence offline from the pinned commit. Needs git + python3.
set -euo pipefail
PIN=62edebc6ab09079d5439d32a345b192fac3844c1
HERE="$(cd "$(dirname "$0")" && pwd)"
W="$(mktemp -d)"; trap 'rm -rf "$W"' EXIT
git clone -q https://github.com/postfiatorg/postfiatl1v2.git "$W/repo"
cd "$W/repo"; git checkout -q "$PIN"
echo "== pinned tests (expect OK, 11 tests)"; (cd python && python3 -m unittest tests.test_monitor_snapshot) 2>&1 | tail -3
patch -s -p0 python/tests/test_monitor_snapshot.py < <(sed -e '1,2d' "$HERE/patch/proto-tests.diff")
echo "== plan tests vs pinned code (expect FAILED failures=4, residual case only)"; (cd python && python3 -m unittest tests.test_monitor_snapshot) 2>&1 | grep -E '^FAIL:|^Ran|^OK|^FAILED' | sed 's/ (tests.*//' || true
patch -s -p0 scripts/testnet-monitor-snapshot < <(sed -e '1,2d' "$HERE/patch/proto-monitor.diff")
echo "== plan tests vs patched code (expect OK, 26 tests)"; (cd python && python3 -m unittest tests.test_monitor_snapshot) 2>&1 | tail -3
