# Issue #28 review: transparent-only monitor smoke at `62edebc`

Code review of [postfiatorg/postfiatl1v2#28](https://github.com/postfiatorg/postfiatl1v2/issues/28) at pinned commit [`62edebc6ab09079d5439d32a345b192fac3844c1`](https://github.com/postfiatorg/postfiatl1v2/tree/62edebc6ab09079d5439d32a345b192fac3844c1) (merge of #290, 2026-11-27). Written 2026-11-28. AI-assisted (Claude Code).

## Verdict

- **Chosen fix: option 2.** The monitor should treat "privacy path never exercised" as informational and keep warning on real degradation. Options 1 and 3 are weaker. Option 1 adds a shielded action to an operator drill to hide a classifier gap. Option 3 makes a gate looser that should stay strict.
- **Most of option 2 is already on main.** The issue was filed at `2ee110b6`. Since then [`7e5c9f62`](https://github.com/postfiatorg/postfiatl1v2/commit/7e5c9f6206d719627fce020e8be698f9ae620e22) (2026-09-23, "skip absent proof history") and [`47858131`](https://github.com/postfiatorg/postfiatl1v2/commit/478581314836301046c76aa136baf25fada1f9d0) (2026-11-12) landed. At the pin, a 0/0 proof pair no longer warns. From source, a fresh transparent-only host should now pass the smoke. I could not run the smoke here (see the last section).
- **The gap that remains, and the line to change:** a 0/0 pair is not proof that the privacy path was never exercised. The exemption should also require the public Orchard pool counters to be zero.

## How an empty sample set reaches the smoke gate (at the pin)

1. The writer only runs when a block verified a proof: [`crates/node/src/block_finality.rs#L4334-L4339`](https://github.com/postfiatorg/postfiatl1v2/blob/62edebc6ab09079d5439d32a345b192fac3844c1/crates/node/src/block_finality.rs#L4334-L4339) calls `record_local_proof_verify_latency`, which writes `proof_latency_metrics.json`.
2. On a transparent-only host that file never exists. The reader maps `NotFound` to `ProofMetrics::default()`, which is `{last_verify_micros: 0, last_observed_unix_ms: 0}`: [`crates/node/src/lifecycle_queries.rs#L272-L278`](https://github.com/postfiatorg/postfiatl1v2/blob/62edebc6ab09079d5439d32a345b192fac3844c1/crates/node/src/lifecycle_queries.rs#L272-L278).
3. The monitor copies that pair into `monitor.proofs` ([`scripts/testnet-monitor-snapshot#L425-L428`](https://github.com/postfiatorg/postfiatl1v2/blob/62edebc6ab09079d5439d32a345b192fac3844c1/scripts/testnet-monitor-snapshot#L425-L428)). `proof_samples` is empty, so the warn and critical latency checks are skipped ([`#L626-L631`](https://github.com/postfiatorg/postfiatl1v2/blob/62edebc6ab09079d5439d32a345b192fac3844c1/scripts/testnet-monitor-snapshot#L626-L631)).
4. Before `7e5c9f62`, an empty sample set always added `proof_latency_unavailable`. That set `status` to `"warning"` ([`#L743`](https://github.com/postfiatorg/postfiatl1v2/blob/62edebc6ab09079d5439d32a345b192fac3844c1/scripts/testnet-monitor-snapshot#L743)) and failed both smoke gates: [`scripts/testnet-monitor-snapshot-smoke#L146-L148`](https://github.com/postfiatorg/postfiatl1v2/blob/62edebc6ab09079d5439d32a345b192fac3844c1/scripts/testnet-monitor-snapshot-smoke#L146-L148) and [`#L272`](https://github.com/postfiatorg/postfiatl1v2/blob/62edebc6ab09079d5439d32a345b192fac3844c1/scripts/testnet-monitor-snapshot-smoke#L272). The harness ([`scripts/testnet-local-harness`](https://github.com/postfiatorg/postfiatl1v2/blob/62edebc6ab09079d5439d32a345b192fac3844c1/scripts/testnet-local-harness)) and the smoke only send transparent transfers (smoke [`#L76-L86`](https://github.com/postfiatorg/postfiatl1v2/blob/62edebc6ab09079d5439d32a345b192fac3844c1/scripts/testnet-monitor-snapshot-smoke#L76-L86)).
5. At the pin, the exemption in [`scripts/testnet-monitor-snapshot#L637-L640`](https://github.com/postfiatorg/postfiatl1v2/blob/62edebc6ab09079d5439d32a345b192fac3844c1/scripts/testnet-monitor-snapshot#L637-L640) skips the warning when every endpoint reports exactly 0/0.

## The remaining defect

`proof_latency_metrics.json` is node-local. It is **not** in `SNAPSHOT_FILES` ([`crates/node/src/lifecycle_queries.rs#L123-L144`](https://github.com/postfiatorg/postfiatl1v2/blob/62edebc6ab09079d5439d32a345b192fac3844c1/crates/node/src/lifecycle_queries.rs#L123-L144)). So a node restored from a snapshot of a chain with Orchard activity also reads 0/0, and so does a node whose file was lost. Today the monitor reports that host as `ok` with no proof warning. That is the "exercised but unmeasured" case the check exists to catch. The monitor already collects the public pool counters per endpoint (`orchard_pool.output_count` / `nullifier_count`, [`#L516-L524`](https://github.com/postfiatorg/postfiatl1v2/blob/62edebc6ab09079d5439d32a345b192fac3844c1/scripts/testnet-monitor-snapshot#L516-L524)) but never uses them in this decision.

Minor: `== 0` also accepts `False` and `0.0`. Exact `int` checks match the producer's `u64` contract.

## Exact change

File: `scripts/testnet-monitor-snapshot`. Replace the clause at [**L637-L640**](https://github.com/postfiatorg/postfiatl1v2/blob/62edebc6ab09079d5439d32a345b192fac3844c1/scripts/testnet-monitor-snapshot#L637-L640):

```python
        and not (
            monitor.get("proofs", {}).get("last_verify_micros") == 0
            and monitor.get("proofs", {}).get("last_observed_unix_ms") == 0
        )
```

with `and not proof_history_absent(monitor)`, and add this function above `monitor_checks` ([L526](https://github.com/postfiatorg/postfiatl1v2/blob/62edebc6ab09079d5439d32a345b192fac3844c1/scripts/testnet-monitor-snapshot#L526)):

```python
def proof_history_absent(monitor: dict[str, Any]) -> bool:
    """True only for a host whose privacy path was never exercised."""
    proofs = monitor.get("proofs", {})
    pool = monitor.get("orchard_pool", {})
    return all(
        type(value) is int and value == 0
        for value in (
            proofs.get("last_verify_micros"),
            proofs.get("last_observed_unix_ms"),
            pool.get("output_count"),
            pool.get("nullifier_count"),
        )
    )
```

What changes: a 0/0 pair with an empty pool stays `ok`, as on a fresh transparent-only host. A 0/0 pair with pool outputs or nullifiers present, or with missing pool counters, warns `proof_latency_unavailable`. The latency warn/critical, stale-metric and other critical paths are untouched. The smoke gates at smoke `#L146-L148` and `#L272` stay strict (`status == "ok"`). No smoke change is needed.

## Regression-test plan

Unit cases go in `python/tests/test_monitor_snapshot.py` as a new class `Issue28TransparentOnlyRegressionTest`. The base `monitor()` fixture gets `"orchard_pool": {"ok": True, "output_count": 0, "nullifier_count": 0}` so that existing "no history" tests keep describing a fresh host.

| # | Case | Test / command | Expected |
|---|---|---|---|
| 1 | Fresh transparent-only host passes | `test_case1_fresh_transparent_only_host_is_ok` (0/0 proofs, empty pool); end-to-end: `scripts/testnet-monitor-snapshot-smoke` on a fresh clone | `status == "ok"`, `monitor_ok`, no `proof_latency_unavailable`; smoke prints `testnet_monitor_snapshot_smoke=ok`, exit 0 |
| 2 | Degraded real proof latency still warns | `test_case2_degraded_real_proof_latency_still_warns` (5,000,001 µs, then 15,000,001 µs) | `warning` + `proof_verify_latency_warn`, then `critical` + `proof_verify_latency_critical` |
| 3 | Genuine critical failure still fails | `test_case3_genuine_critical_still_fails_on_transparent_host` (missing height, p95 > 5000 ms, mempool > 1000, each on a 0/0 host) | `status == "critical"`, `monitor_ok == False`; the smoke gate at `#L146-L148` rejects it |
| R | Residual: zeroed proofs on a chain with shielded history | `test_residual_zeroed_proofs_with_shielded_pool_history_still_warns` (pool outputs 2, nullifiers 0/1, null counters, missing pool) | `warning` + `proof_latency_unavailable` |

Command: `cd python && python3 -m unittest tests.test_monitor_snapshot -v`.

## What I ran, and what I did not

These are **local prototype results, not an upstream PR**. The patch and tests above exist only in my evidence packet: this packet (`patch/`, `logs/`, `replay.sh`).

- Pinned tests unchanged: `tests.test_monitor_snapshot`, 11 tests, OK.
- Plan tests against pinned code (red): cases 1, 2 and 3 pass. Case R fails in 4 of 4 subtests. That is the gap described above.
- With the patch (green): 26 tests OK. That covers the 11 existing tests and the new ones, with subtests run separately.
- Mutation check: removing the two pool conditions makes case R fail again (4 failures).
- Source trace only, not executed: `orchard_pool_report` is in the doctor's default method list ([`scripts/testnet-rpc-doctor#L34`](https://github.com/postfiatorg/postfiatl1v2/blob/62edebc6ab09079d5439d32a345b192fac3844c1/scripts/testnet-rpc-doctor#L34)). Its counters are `u64` read from verified shielded state ([`crates/node/src/orchard_policy_actions.rs#L373-L378`](https://github.com/postfiatorg/postfiatl1v2/blob/62edebc6ab09079d5439d32a345b192fac3844c1/crates/node/src/orchard_policy_actions.rs#L373-L378)). So the smoke's fresh host should see integer zeros and stay `ok` under the patch. If the `orchard_pool_report` call itself fails, the patch warns, which is the fail-closed behavior.
- End-to-end smoke attempted, **not run**: on macOS aarch64 (rustc 1.95.0, with a perl `timeout` shim), `postfiat-node` does not compile at the pin. `libc::prctl(libc::PR_SET_DUMPABLE, 0)` at [`crates/node/src/main_parts/cli_dispatch_parts/group_05.rs#L3615`](https://github.com/postfiatorg/postfiatl1v2/blob/62edebc6ab09079d5439d32a345b192fac3844c1/crates/node/src/main_parts/cli_dispatch_parts/group_05.rs#L3615) is Linux-only and not `cfg`-gated, and there are two E0282 errors. Case 1 end-to-end needs a Linux host like the reporter's Ubuntu 24.04.
- Not run: case 3 end-to-end against a real node, a snapshot-restore drill for case R on a real chain, and the full Python and Rust suites.

Earlier, related: this account's draft [#46](https://github.com/postfiatorg/postfiatl1v2/pull/46) took option 3 and was closed unmerged on 2026-10-15 in favor of the producer-side fix. This review is new work against the current pin and does not reuse that patch.
