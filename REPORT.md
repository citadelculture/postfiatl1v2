# PR559 independent keyed-ledger review evidence

Pinned head `93a757c008c1712fe235a2dbeed64487760f49ea`; review base `f69d2a8cb161c64bf6fe7f90843e00a5f68e9d20`. Review: https://github.com/postfiatorg/postfiatl1v2/pull/559#pullrequestreview-6211162442.

Independent review of PR #559 at head **93a757c008c1712fe235a2dbeed64487760f49ea**, against base **f69d2a8cb161c64bf6fe7f90843e00a5f68e9d20**.

**Conclusion: no blocking defect found in the bounded projection/journal and synthetic engine checks below. This is a COMMENT review, not approval for deployment or a merge.**

I inspected the 54-file diff. The semantic additions are the keyed projection, tracking wrappers, certificate split, feature gates, replay probe, and measurement helpers. The remaining execution/node adaptations principally convert assignments through `ledger_vec`/`ledger_option`, borrow slices, or materialize ordinary vectors for local sorting. The exhaustive schema maps all 53 `LedgerState` fields to 55 namespaces; I checked the field declarations, schema, and populated fixture agree.

1. **Representation and decoding:** tags 1–53 cover every field; 54/55 separate recovery/fence certificates. Keys preserve vector positions and duplicates, exact UTF-8 map keys (including empty keys), and option presence. Zero is a value, not absence. My controls include composed versus decomposed Unicode, NUL keys, duplicate account addresses, maximum balances, noncanonical JSON, missing positions, invalid UTF-8, required reveal certificates, and orphan certificates. The decoder rejected the malformed controls.
2. **Mutation journal:** the shared epoch plus field tag selects the journal fast path; old speculative branches, deserialized/reassigned collections, and cross-field swaps fall back to namespace comparison. Nine original Rust tests covered 512 deterministic mutation epochs, 720 stable-sort permutations, discarded/old branches, nested option/map mutations, certificate-only versus metadata-only writes, and clearing/restoring all 55 namespaces. A deliberately dropped write was detected by the independent full-projection oracle.
3. **Position semantics have a real write cost:** removing index 1 from six distinct accounts emits five net changes, including the old tail deletion. Reverse and swap-removal preserve the resulting vector order. The README correctly avoids treating a collection count as a row bound. Consumers must not interpret these keys as address/object identifiers or assume middle deletion is constant-write work.
4. **Engine boundary:** an isolated Ubuntu 24.04 run compiled the actual pinned `postfiat-types` and `postfiat-state-engine`, importing the unchanged node `keyed_ledger.rs` helper. Sixteen synthetic journal commits matched every row, row count, and independently full-folded SBK1 root; reopening the durable store with an independent full-diff replay callback reproduced the final state. A wrong expected genesis root was rejected, and the unchanged fixed-root helper test passed. [Linux run](https://github.com/citadelculture/postfiatl1v2/actions/runs/47659601470); [immutable original controls](https://github.com/citadelculture/postfiatl1v2/tree/1dec035f21ed295f660b5f26104b6619cfa6ce73).
5. **Integration caution:** `Mirror::advance` updates its in-memory parent before durable submission. Its returned delta must be retained until commit succeeds; blindly advancing again after a failed commit can lose the outstanding write set. The probe propagates failure, and the README explicitly describes uninterrupted measurement rather than crash replay. This test does not establish a production retry/recovery protocol.
6. **Default compatibility and measurement limits:** the populated 53-field fixture and empty ledger produced identical JSON/CBOR lengths and SHA-256 digests on the base, default head, and keyed head. I parsed all three CSVs and checked 2,259 consecutive block rows, the 2,090 isolated-block total, the reported maximum delta of 99, and namespace membership. Those are consistency checks on author-supplied data, not a rerun of its archive or timing claims. `prepare-main.py` intentionally pins a separate measurement baseline; it is not the review base above.

Fresh local results: seven unchanged keyed-ledger integration tests, one unchanged journal unit test, and nine original tests passed. Linux independently passed the seven integration tests, nine original controls, and three helper/engine tests. Local full-node compilation first lacked a cached dependency; after fetching it, macOS failed in the Linux-only `io-uring` dependency. That failure is retained, not counted as a pass. The Linux harness validates the actual storage engine and helper, not the complete node executable.

Limits: synthetic storage-valid values are not consensus-valid transactions. I did not run the 2,259-block archive, live validators, production timings, crash/fault campaigns, a full workspace suite, or a complete Linux node build. Historical certificates are not treated as signatures over SBK1. No protocol activation or merge is inferred.

AI assistance disclosure: Codex performed this independent review and authored the additional controls. The implementation and supplied benchmarks are goodalexander’s work; no implementation credit is claimed. A self-contained immutable report with the full source map, test source, commands, raw output, hashes, and replay instructions accompanies the paid review delivery.


## Evidence and replay

The JSON bundle below embeds the complete review, its anonymously checked body, all 54 changed-file hashes, all 55 namespace mappings, original Rust/Python sources, exact commands, local stdout/stderr and exit codes, and raw Linux test-step output. Source implementation remains in the pinned public upstream repository; added controls do not alter it. Local cached build objects are not evidence of previous runs.

Native local results: unchanged integration7 + journal1 + original9 passed. Linux: unchanged integration7 + original9 + helper/engine3 passed. The two original engine checks exercised16 synthetic durable commits/reopen and wrong-genesis rejection. Linux CI used actual pinned engine/helper code, without building the complete node. Local full-node check failed in Linux-only io-uring; both the initial offline dependency miss and subsequent compiler failure are included.

Local populated/empty serialization controls match base/default-head/keyed-head lengths and digests; this does not prove equality for every possible state. All author benchmark CSV data was parsed for consistency, never counted as independently measured performance. The archive, live network, crash campaigns, and full node/workspace builds remain outside the executed coverage.

The isolated Linux harness initially resolved its own manifest. The enclosed subsequently generated lock matches all83 package/version pairs observed as compiled in CI, but is not a copy recovered from that runner. Pinned upstream package tests used the upstream Cargo.lock with --locked. The standalone harness has harmless unused-item warnings because Cargo builds its non-test library as well.

Download this exact immutable report as `REPORT.md`. Extract its own script without executing other contents:

```python
import json, pathlib
s=pathlib.Path("REPORT.md").read_text()
b=json.loads(s.split("<!-- BEGIN REPLAY_BUNDLE -->\n```json\n",1)[1].split("\n```\n<!-- END REPLAY_BUNDLE -->",1)[0])
p=pathlib.Path("replay.py"); p.write_text(b["files"]["replay.py"]["content"])
```

With Rust1.95.0 and dependencies fetched, use a disposable checkout at the pinned head:

```sh
git clone https://github.com/postfiatorg/postfiatl1v2.git source
git -C source checkout --detach 93a757c008c1712fe235a2dbeed64487760f49ea
(cd source && cargo fetch --locked)
python3 replay.py --report REPORT.md --source source --full
```

The replay verifies every source/file hash, installs only the embedded review test, and runs real native Rust tests. Default mode executes the nine original controls; `--full` also repeats the unchanged integration and unit tests. To repeat Linux engine durability checks, extract `engine_controls.rs`, `harness/Cargo.toml`, and `harness/Cargo.lock` from the same bundle next to `source`, then run `cargo test --locked --manifest-path harness/Cargo.toml -- --nocapture` on Linux. The embedded workflow gives the initial independently hosted run. No archive or production performance claims are made by either replay.

## Field and namespace map

|Tag|Field|Representation|Pinned schema line|Declaration line|
|---:|---|---|---|---|
|1|accounts|vector|crates/types/src/keyed_ledger/mod.rs#L270|crates/types/src/market_nav_asset_types.rs#L3768|
|2|asset_definitions|vector|crates/types/src/keyed_ledger/mod.rs#L271|crates/types/src/market_nav_asset_types.rs#L3770|
|3|trustlines|vector|crates/types/src/keyed_ledger/mod.rs#L272|crates/types/src/market_nav_asset_types.rs#L3772|
|4|escrows|vector|crates/types/src/keyed_ledger/mod.rs#L273|crates/types/src/market_nav_asset_types.rs#L3774|
|5|nfts|vector|crates/types/src/keyed_ledger/mod.rs#L274|crates/types/src/market_nav_asset_types.rs#L3776|
|6|offers|vector|crates/types/src/keyed_ledger/mod.rs#L275|crates/types/src/market_nav_asset_types.rs#L3778|
|7|nav_assets|vector|crates/types/src/keyed_ledger/mod.rs#L276|crates/types/src/market_nav_asset_types.rs#L3780|
|8|nav_reserve_packets|vector|crates/types/src/keyed_ledger/mod.rs#L277|crates/types/src/market_nav_asset_types.rs#L3782|
|9|nav_redemptions|vector|crates/types/src/keyed_ledger/mod.rs#L278|crates/types/src/market_nav_asset_types.rs#L3784|
|10|nav_proof_profiles|vector|crates/types/src/keyed_ledger/mod.rs#L279|crates/types/src/market_nav_asset_types.rs#L3786|
|11|yolo_target_registrations|vector|crates/types/src/keyed_ledger/mod.rs#L280|crates/types/src/market_nav_asset_types.rs#L3788|
|12|yolo_target_receipts|vector|crates/types/src/keyed_ledger/mod.rs#L281|crates/types/src/market_nav_asset_types.rs#L3790|
|13|nav_attestors|vector|crates/types/src/keyed_ledger/mod.rs#L282|crates/types/src/market_nav_asset_types.rs#L3792|
|14|market_ops_policies|vector|crates/types/src/keyed_ledger/mod.rs#L283|crates/types/src/market_nav_asset_types.rs#L3794|
|15|market_ops_envelopes|vector|crates/types/src/keyed_ledger/mod.rs#L284|crates/types/src/market_nav_asset_types.rs#L3796|
|16|fx_fix_states|vector|crates/types/src/keyed_ledger/mod.rs#L285|crates/types/src/market_nav_asset_types.rs#L3798|
|17|fx_fix_reservations|vector|crates/types/src/keyed_ledger/mod.rs#L286|crates/types/src/market_nav_asset_types.rs#L3800|
|18|vault_bridge_receipts|vector|crates/types/src/keyed_ledger/mod.rs#L287|crates/types/src/market_nav_asset_types.rs#L3802|
|19|vault_bridge_bucket_states|vector|crates/types/src/keyed_ledger/mod.rs#L288|crates/types/src/market_nav_asset_types.rs#L3804|
|20|vault_bridge_allocations|vector|crates/types/src/keyed_ledger/mod.rs#L289|crates/types/src/market_nav_asset_types.rs#L3806|
|21|vault_bridge_redemptions|vector|crates/types/src/keyed_ledger/mod.rs#L290|crates/types/src/market_nav_asset_types.rs#L3808|
|22|vault_bridge_deposits|vector|crates/types/src/keyed_ledger/mod.rs#L291|crates/types/src/market_nav_asset_types.rs#L3810|
|23|pftl_uniswap_routes|vector|crates/types/src/keyed_ledger/mod.rs#L292|crates/types/src/market_nav_asset_types.rs#L3812|
|24|pftl_uniswap_source_custody|vector|crates/types/src/keyed_ledger/mod.rs#L293|crates/types/src/market_nav_asset_types.rs#L3814|
|25|collected_private_fees|map|crates/types/src/keyed_ledger/mod.rs#L313|crates/types/src/market_nav_asset_types.rs#L3817|
|26|pftl_uniswap_receipts|vector|crates/types/src/keyed_ledger/mod.rs#L294|crates/types/src/market_nav_asset_types.rs#L3819|
|27|owned_objects|vector|crates/types/src/keyed_ledger/mod.rs#L295|crates/types/src/market_nav_asset_types.rs#L3821|
|28|fastpay_recovery_policy|scalar|crates/types/src/keyed_ledger/mod.rs#L325|crates/types/src/market_nav_asset_types.rs#L3823|
|29|fastpay_recovery_committees|vector|crates/types/src/keyed_ledger/mod.rs#L296|crates/types/src/market_nav_asset_types.rs#L3825|
|30|fastpay_recovery_reveals|certificates|crates/types/src/keyed_ledger/mod.rs#L266|crates/types/src/market_nav_asset_types.rs#L3827|
|31|fastpay_version_fences|certificates|crates/types/src/keyed_ledger/mod.rs#L267|crates/types/src/market_nav_asset_types.rs#L3829|
|32|fast_lane_reserves|vector|crates/types/src/keyed_ledger/mod.rs#L297|crates/types/src/market_nav_asset_types.rs#L3831|
|33|fast_lane_deposit_receipts|vector|crates/types/src/keyed_ledger/mod.rs#L298|crates/types/src/market_nav_asset_types.rs#L3833|
|34|redeemed_fast_lane_exit_claims|vector|crates/types/src/keyed_ledger/mod.rs#L299|crates/types/src/market_nav_asset_types.rs#L3835|
|35|fast_lane_asset_rules|vector|crates/types/src/keyed_ledger/mod.rs#L300|crates/types/src/market_nav_asset_types.rs#L3837|
|36|fast_lane_holder_permits|vector|crates/types/src/keyed_ledger/mod.rs#L301|crates/types/src/market_nav_asset_types.rs#L3839|
|37|fastswap_policy_snapshots|vector|crates/types/src/keyed_ledger/mod.rs#L302|crates/types/src/market_nav_asset_types.rs#L3841|
|38|fastswap_committees|vector|crates/types/src/keyed_ledger/mod.rs#L303|crates/types/src/market_nav_asset_types.rs#L3843|
|39|fast_lane_prepare_fences|vector|crates/types/src/keyed_ledger/mod.rs#L304|crates/types/src/market_nav_asset_types.rs#L3845|
|40|fast_lane_checkpoint_anchors|vector|crates/types/src/keyed_ledger/mod.rs#L305|crates/types/src/market_nav_asset_types.rs#L3847|
|41|fastswap_activation_height|scalar|crates/types/src/keyed_ledger/mod.rs#L326|crates/types/src/market_nav_asset_types.rs#L3849|
|42|ethereum_arbitrum_finality_states|vector|crates/types/src/keyed_ledger/mod.rs#L306|crates/types/src/market_nav_asset_types.rs#L3851|
|43|arc_finality_states|vector|crates/types/src/keyed_ledger/mod.rs#L307|crates/types/src/market_nav_asset_types.rs#L3853|
|44|beacon_finality_states|vector|crates/types/src/keyed_ledger/mod.rs#L308|crates/types/src/market_nav_asset_types.rs#L3858|
|45|solana_route|tracked_option|crates/types/src/keyed_ledger/mod.rs#L322|crates/types/src/market_nav_asset_types.rs#L3860|
|46|additional_solana_routes|map|crates/types/src/keyed_ledger/mod.rs#L314|crates/types/src/market_nav_asset_types.rs#L3863|
|47|fast_ingress_campaigns|vector|crates/types/src/keyed_ledger/mod.rs#L309|crates/types/src/market_nav_asset_types.rs#L3865|
|48|external_lanes|vector|crates/types/src/keyed_ledger/mod.rs#L310|crates/types/src/market_nav_asset_types.rs#L3868|
|49|nfts_by_id|map|crates/types/src/keyed_ledger/mod.rs#L315|crates/types/src/market_nav_asset_types.rs#L3872|
|50|used_nft_serials|map|crates/types/src/keyed_ledger/mod.rs#L316|crates/types/src/market_nav_asset_types.rs#L3876|
|51|nft_collection_policies|map|crates/types/src/keyed_ledger/mod.rs#L317|crates/types/src/market_nav_asset_types.rs#L3880|
|52|asset_bridge_holds|map|crates/types/src/keyed_ledger/mod.rs#L318|crates/types/src/market_nav_asset_types.rs#L3883|
|53|revoked_fast_lane_holder_permits|map|crates/types/src/keyed_ledger/mod.rs#L319|crates/types/src/market_nav_asset_types.rs#L3886|
|54|fastpay_recovery_reveals.certificate|certificate|crates/types/src/keyed_ledger/mod.rs#L266|crates/types/src/market_nav_asset_types.rs#L3827|
|55|fastpay_version_fences.certificate|certificate|crates/types/src/keyed_ledger/mod.rs#L267|crates/types/src/market_nav_asset_types.rs#L3829|

## Full changed-file inventory

|File|Bytes|Lines|SHA-256|
|---|---:|---:|---|
|.github/workflows/rust-ci.yml|19043|404|05c51ec92c936e722c37c6c5e1571a970b075c93cafc9e6214ce126d1ba06532|
|Cargo.lock|146327|6204|c3813915f5dac5092471a3f036713f09ee8c365229f925566e8f61a81247e5b5|
|benchmarks/ledger-engine/README.md|7227|61|f03542c4ed357ebcc101e24fa05d3f821b6ff3556a92f46bcd04e4a2b7ef5f10|
|benchmarks/ledger-engine/blocks.csv|453920|2260|9f5d0c91161e6d8dec2486c8e52232d0aa04a6bc432ec31e7eb2f02241397bc4|
|benchmarks/ledger-engine/isolated-transactions.csv|6928|117|c88aa6ab5c6c0c90e7446425ebfcc25e98d7e1432e02dae31e7c14ef5726da0c|
|benchmarks/ledger-engine/join-replay.py|5770|119|09a6d2ac36069b48099cc7652bb245a634207ce50e5c6c93b3e9cb81d5d01f9d|
|benchmarks/ledger-engine/prepare-main.py|2792|68|8a5e0feed20d79787ca4d084990a6f76fc961df57dbbb6496344b670dd046be1|
|benchmarks/ledger-engine/transaction-fields.csv|16740|117|c204d1e90f5a13a0aa014caa65c03ebe914102e10fd8f9d8c4fd2b9bb49145cb|
|benchmarks/ledger-engine/transaction-fields.py|8296|163|db2a3f969870cadbd1cd2c7117f981b0176690b03416d49015eb302226db82b1|
|crates/execution/src/atomic_swap_execution_tests.rs|42693|1138|c2f1122a20fb2c20b5ae145afe20dee1649a25b265dd38a3e53861c914238fe0|
|crates/execution/src/b23_facility_atomic_tests.rs|17185|466|3af52de426c76fffd7fb7ad45886c3fd41bd3f5f5f9a6d17bdbac0b017dc812d|
|crates/execution/src/bridge_governance_execution_tests.rs|82563|1984|d0964ed09d24d4ce94d84f31fe489cee51d302eaf5a7346dae3f3d9066f4c0de|
|crates/execution/src/core_asset_execution_tests.rs|137580|3421|b3ec8db61e5cf91307c540371b63c72155bfd13961664051d3add8737b2997ea|
|crates/execution/src/external_lane_release.rs|69751|1844|480e8d42eeb80dd66ab4d71556b084e58fc335dbb34f143cbf8a55cd39ebcc91|
|crates/execution/src/fastlane_primary.rs|38319|918|3b5c3ce1cc324aec65070f078590a6ab5565c2c76fd63e56442f1538536aa10a|
|crates/execution/src/fastswap_bridge.rs|45891|1211|3bb3485d8f8ec69e7e5f30989f6614e04109cc1599a2d0e0400d24712fb33144|
|crates/execution/src/fastswap_checkpoint.rs|20341|528|ff4231561e05f818d5597845b208bf11e5ad87a35d40c93496c27b0efc8cdbd7|
|crates/execution/src/fee_replay_execution_tests.rs|119866|2913|fc0dc68869d56e3bba60dad46b1830b1553b281e787589e3d205d970248a383d|
|crates/execution/src/solana_bridge.rs|72411|1853|9b6a9c635bdb429000a33e770b2da4dece02f1f37e2d07649cbf03258967215d|
|crates/execution/src/solana_exit_first_release_cases.rs|6273|135|7eeff52dc3ef4355d8f22e39226a50e0f855b28c11b65d8b59484d7a9d2bdd66|
|crates/execution/src/yolo_target_execution_tests.rs|12783|340|d7b5ef9096a63f632f5004a353cefb96c77b12b5ee3c4933d7e95b84ce281a81|
|crates/node/Cargo.toml|3288|101|f62c0fc3f768d667ee196a58253fdf6370950ebd90dd93d3324be9a98d3e9f35|
|crates/node/src/block_replay_wallet.rs|171428|4304|8dab51b32d0adfbef09039cdc0929e5e59203626efd4cba00bdc2c70009c6ae7|
|crates/node/src/ethereum_checkpoint_signing.rs|105840|2595|85d168a4f9cb0bc9ad1f7cf919ce789b7e747cf53db06fbaaa3e897ab0b6bdc9|
|crates/node/src/execution_actions.rs|243992|6103|5980538642e51d13e61d3c7fbfdfb968aa3492cd20f7018ac52495b6f738b46b|
|crates/node/src/fastpay_committee_prepare.rs|36794|932|a4122ef372821bf9c572bfd34485b2a0ca3770d6611a6c17e1eea5662f405d95|
|crates/node/src/fastpay_recovery_node.rs|138419|3585|515273a517168b748623901351c3e71d8220d0dc21bfb495ae340e6f1231ba2a|
|crates/node/src/fastswap_control_signing.rs|47866|1190|5dd038c8188f0295e36a4fafc3f3f1126638d1394a78af040e04dc15efa7b210|
|crates/node/src/fastswap_service.rs|218975|5361|032c443dbe80137a50fbcf1867af009426833a94405e3ee3e3510cc28164b02b|
|crates/node/src/keyed_ledger.rs|1601|47|1150c6a57f28746fcda3f9e98a6711f5bcdf615104cb10e80058288699b0a53e|
|crates/node/src/keyed_ledger_replay.rs|6196|184|0d183726700ffcc5021bba14cf69c2e8c7ae19d06d960f45072b6b19ec0c8273|
|crates/node/src/lib.rs|46189|725|ab896c5b50e21a4fd44e840573a859f0ddb0e22dce3f7d293ba3e4d380bf12ff|
|crates/node/src/lifecycle_queries.rs|222842|5708|8f71e3d4eb2a7f9e484f4a3df92482ca0f348a8c125c694a67e8a820da20e2fa|
|crates/node/src/rpc_read_summary.rs|18331|434|956397b75298fcbbe85e918640f69c3b477cf544922ad6cff252f586d98c04e5|
|crates/node/src/solana_exit_release_height_fastlane_cases.rs|3055|71|d7078f41e973fde23be2c65ec5d9ab734f671795b5ef6e029f18d2863dc02b97|
|crates/node/src/state_commitment.rs|179599|5269|24adceb123a30fc716df70793e58e27d7dbec6ac28773d10f0340e92b623d734|
|crates/node/src/tests/atomic_swap_consensus.rs|85054|2212|137fe990dd59a4b21a4411e38d64b2df63d9f4142d49c39f5bd9edb766fb57fb|
|crates/node/src/tests/external_lane_export_tests.rs|101423|2003|3e24a3745b595cf63b2e3120a1e7e6809534545d28bcc6cea021ab5b48359a3a|
|crates/node/src/tests/fastpay_recovery_committee_read_tests.rs|13083|318|b227f1162694d75d4db68a0403b2177c2705ee214d6cc29330be46a5625f942d|
|crates/node/src/tests/genesis_external_lane_tests.rs|151321|3236|1013ae8a5a54087aa75f5fe2d86f9b3bfc1ccf32e3f5e78df3b465c8b5b82e86|
|crates/node/src/tests/helpers_orchard_transfer_escrow.rs|231919|5571|ca3d5ac6f62d609255a603de7b87bad29a940e7814ba78fc725f27b59d9ffc0f|
|crates/node/src/vault_bridge_workflows.rs|175840|4289|75fb69f42a12c568f05df7e473287a7a8fbebbfd0268001927996b3e08ee1b42|
|crates/storage/src/transactional.rs|290489|7389|3c9ac116881d561e7fb9f5287789cca7474425e79436300d246f5b5f330c2e15|
|crates/storage/src/transactional/block_reads.rs|5813|141|92809a2158eee9e025d27d5b7e73b4294b83f66f88b353dc870b2b65920716b7|
|crates/storage/src/transactional/block_work_counts.rs|2207|73|d4bc9898ac0371b90bc049852aa064d2d2336c496c854751855727db747d607a|
|crates/types/Cargo.toml|695|30|b1467eb7ec40f205b3a93005f154ba10165c6a452202dab9f5b9b9cf9324ed20|
|crates/types/src/keyed_ledger/certificates.rs|4742|161|4e228c67a1b873a95cc5e2e240b25c017495c1bb8af47e398f1b0596554b87a2|
|crates/types/src/keyed_ledger/mod.rs|11367|328|9a76a236b2abb5c146d184b84c329666b272066befadbedc1be6891013f463e6|
|crates/types/src/keyed_ledger/tracked.rs|9900|354|775dc2deb196c6bcfcd62fa4bc9ddbb6d54f317ec3e0324069aeac39c8f941b6|
|crates/types/src/lib.rs|1879|66|7a8b38a960ff659f38f51da5a9a7b452a54cc2f467fed76eea56f136ae89f9d1|
|crates/types/src/market_nav_asset_types.rs|203074|5057|6731bc2f1616730653d33be51b6a5cb0766599ededaf0b7a1d4b3ad13160f8ff|
|crates/types/tests/fixtures/all_ledger_fields.json|19818|55|510d42251c6b22393ac694518a225828b32ecb0b78c8a7cb0018c92e141632ac|
|crates/types/tests/keyed_ledger.rs|6913|158|e2c634ed3998d7fb798577465528169c87ab14f3c9baa627cf010ecdceeb769c|
|docs/status/OPEN-SOURCE-PROOF-PUBLIC-INPUT-INVENTORY-20260716.json|86471|1704|0326356c1faaa63c6695d9ed93df0a2ff5e71c4a63eacbbba8cdb971cf1a49f8|

## Self-contained replay bundle

<!-- BEGIN REPLAY_BUNDLE -->
```json
{
  "head": "93a757c008c1712fe235a2dbeed64487760f49ea",
  "base": "f69d2a8cb161c64bf6fe7f90843e00a5f68e9d20",
  "createdAt": "2026-12-06T14:20:15.892952+00:00",
  "review": "Independent review of PR #559 at head **93a757c008c1712fe235a2dbeed64487760f49ea**, against base **f69d2a8cb161c64bf6fe7f90843e00a5f68e9d20**.\n\n**Conclusion: no blocking defect found in the bounded projection/journal and synthetic engine checks below. This is a COMMENT review, not approval for deployment or a merge.**\n\nI inspected the 54-file diff. The semantic additions are the keyed projection, tracking wrappers, certificate split, feature gates, replay probe, and measurement helpers. The remaining execution/node adaptations principally convert assignments through `ledger_vec`/`ledger_option`, borrow slices, or materialize ordinary vectors for local sorting. The exhaustive schema maps all 53 `LedgerState` fields to 55 namespaces; I checked the field declarations, schema, and populated fixture agree.\n\n1. **Representation and decoding:** tags 1–53 cover every field; 54/55 separate recovery/fence certificates. Keys preserve vector positions and duplicates, exact UTF-8 map keys (including empty keys), and option presence. Zero is a value, not absence. My controls include composed versus decomposed Unicode, NUL keys, duplicate account addresses, maximum balances, noncanonical JSON, missing positions, invalid UTF-8, required reveal certificates, and orphan certificates. The decoder rejected the malformed controls.\n2. **Mutation journal:** the shared epoch plus field tag selects the journal fast path; old speculative branches, deserialized/reassigned collections, and cross-field swaps fall back to namespace comparison. Nine original Rust tests covered 512 deterministic mutation epochs, 720 stable-sort permutations, discarded/old branches, nested option/map mutations, certificate-only versus metadata-only writes, and clearing/restoring all 55 namespaces. A deliberately dropped write was detected by the independent full-projection oracle.\n3. **Position semantics have a real write cost:** removing index 1 from six distinct accounts emits five net changes, including the old tail deletion. Reverse and swap-removal preserve the resulting vector order. The README correctly avoids treating a collection count as a row bound. Consumers must not interpret these keys as address/object identifiers or assume middle deletion is constant-write work.\n4. **Engine boundary:** an isolated Ubuntu 24.04 run compiled the actual pinned `postfiat-types` and `postfiat-state-engine`, importing the unchanged node `keyed_ledger.rs` helper. Sixteen synthetic journal commits matched every row, row count, and independently full-folded SBK1 root; reopening the durable store with an independent full-diff replay callback reproduced the final state. A wrong expected genesis root was rejected, and the unchanged fixed-root helper test passed. [Linux run](https://github.com/citadelculture/postfiatl1v2/actions/runs/47659601470); [immutable original controls](https://github.com/citadelculture/postfiatl1v2/tree/1dec035f21ed295f660b5f26104b6619cfa6ce73).\n5. **Integration caution:** `Mirror::advance` updates its in-memory parent before durable submission. Its returned delta must be retained until commit succeeds; blindly advancing again after a failed commit can lose the outstanding write set. The probe propagates failure, and the README explicitly describes uninterrupted measurement rather than crash replay. This test does not establish a production retry/recovery protocol.\n6. **Default compatibility and measurement limits:** the populated 53-field fixture and empty ledger produced identical JSON/CBOR lengths and SHA-256 digests on the base, default head, and keyed head. I parsed all three CSVs and checked 2,259 consecutive block rows, the 2,090 isolated-block total, the reported maximum delta of 99, and namespace membership. Those are consistency checks on author-supplied data, not a rerun of its archive or timing claims. `prepare-main.py` intentionally pins a separate measurement baseline; it is not the review base above.\n\nFresh local results: seven unchanged keyed-ledger integration tests, one unchanged journal unit test, and nine original tests passed. Linux independently passed the seven integration tests, nine original controls, and three helper/engine tests. Local full-node compilation first lacked a cached dependency; after fetching it, macOS failed in the Linux-only `io-uring` dependency. That failure is retained, not counted as a pass. The Linux harness validates the actual storage engine and helper, not the complete node executable.\n\nLimits: synthetic storage-valid values are not consensus-valid transactions. I did not run the 2,259-block archive, live validators, production timings, crash/fault campaigns, a full workspace suite, or a complete Linux node build. Historical certificates are not treated as signatures over SBK1. No protocol activation or merge is inferred.\n\nAI assistance disclosure: Codex performed this independent review and authored the additional controls. The implementation and supplied benchmarks are goodalexander’s work; no implementation credit is claimed. A self-contained immutable report with the full source map, test source, commands, raw output, hashes, and replay instructions accompanies the paid review delivery.\n",
  "reviewProof": {
    "anonymous": true,
    "url": "https://github.com/postfiatorg/postfiatl1v2/pull/559#pullrequestreview-6211162442",
    "apiUrl": "https://api.github.com/repos/postfiatorg/postfiatl1v2/pulls/559/reviews/6211162442",
    "reviewId": 6211162442,
    "state": "COMMENTED",
    "commitId": "93a757c008c1712fe235a2dbeed64487760f49ea",
    "bodySha256": "c5b72b8b6f5aa5ad4f651c0e1b74a39e17f8e773e1a858e34a4618193473adb9",
    "verifiedAt": "2026-12-06T14:18:25.145383+00:00",
    "body": "Independent review of PR #559 at head **93a757c008c1712fe235a2dbeed64487760f49ea**, against base **f69d2a8cb161c64bf6fe7f90843e00a5f68e9d20**.\n\n**Conclusion: no blocking defect found in the bounded projection/journal and synthetic engine checks below. This is a COMMENT review, not approval for deployment or a merge.**\n\nI inspected the 54-file diff. The semantic additions are the keyed projection, tracking wrappers, certificate split, feature gates, replay probe, and measurement helpers. The remaining execution/node adaptations principally convert assignments through `ledger_vec`/`ledger_option`, borrow slices, or materialize ordinary vectors for local sorting. The exhaustive schema maps all 53 `LedgerState` fields to 55 namespaces; I checked the field declarations, schema, and populated fixture agree.\n\n1. **Representation and decoding:** tags 1–53 cover every field; 54/55 separate recovery/fence certificates. Keys preserve vector positions and duplicates, exact UTF-8 map keys (including empty keys), and option presence. Zero is a value, not absence. My controls include composed versus decomposed Unicode, NUL keys, duplicate account addresses, maximum balances, noncanonical JSON, missing positions, invalid UTF-8, required reveal certificates, and orphan certificates. The decoder rejected the malformed controls.\n2. **Mutation journal:** the shared epoch plus field tag selects the journal fast path; old speculative branches, deserialized/reassigned collections, and cross-field swaps fall back to namespace comparison. Nine original Rust tests covered 512 deterministic mutation epochs, 720 stable-sort permutations, discarded/old branches, nested option/map mutations, certificate-only versus metadata-only writes, and clearing/restoring all 55 namespaces. A deliberately dropped write was detected by the independent full-projection oracle.\n3. **Position semantics have a real write cost:** removing index 1 from six distinct accounts emits five net changes, including the old tail deletion. Reverse and swap-removal preserve the resulting vector order. The README correctly avoids treating a collection count as a row bound. Consumers must not interpret these keys as address/object identifiers or assume middle deletion is constant-write work.\n4. **Engine boundary:** an isolated Ubuntu 24.04 run compiled the actual pinned `postfiat-types` and `postfiat-state-engine`, importing the unchanged node `keyed_ledger.rs` helper. Sixteen synthetic journal commits matched every row, row count, and independently full-folded SBK1 root; reopening the durable store with an independent full-diff replay callback reproduced the final state. A wrong expected genesis root was rejected, and the unchanged fixed-root helper test passed. [Linux run](https://github.com/citadelculture/postfiatl1v2/actions/runs/47659601470); [immutable original controls](https://github.com/citadelculture/postfiatl1v2/tree/1dec035f21ed295f660b5f26104b6619cfa6ce73).\n5. **Integration caution:** `Mirror::advance` updates its in-memory parent before durable submission. Its returned delta must be retained until commit succeeds; blindly advancing again after a failed commit can lose the outstanding write set. The probe propagates failure, and the README explicitly describes uninterrupted measurement rather than crash replay. This test does not establish a production retry/recovery protocol.\n6. **Default compatibility and measurement limits:** the populated 53-field fixture and empty ledger produced identical JSON/CBOR lengths and SHA-256 digests on the base, default head, and keyed head. I parsed all three CSVs and checked 2,259 consecutive block rows, the 2,090 isolated-block total, the reported maximum delta of 99, and namespace membership. Those are consistency checks on author-supplied data, not a rerun of its archive or timing claims. `prepare-main.py` intentionally pins a separate measurement baseline; it is not the review base above.\n\nFresh local results: seven unchanged keyed-ledger integration tests, one unchanged journal unit test, and nine original tests passed. Linux independently passed the seven integration tests, nine original controls, and three helper/engine tests. Local full-node compilation first lacked a cached dependency; after fetching it, macOS failed in the Linux-only `io-uring` dependency. That failure is retained, not counted as a pass. The Linux harness validates the actual storage engine and helper, not the complete node executable.\n\nLimits: synthetic storage-valid values are not consensus-valid transactions. I did not run the 2,259-block archive, live validators, production timings, crash/fault campaigns, a full workspace suite, or a complete Linux node build. Historical certificates are not treated as signatures over SBK1. No protocol activation or merge is inferred.\n\nAI assistance disclosure: Codex performed this independent review and authored the additional controls. The implementation and supplied benchmarks are goodalexander’s work; no implementation credit is claimed. A self-contained immutable report with the full source map, test source, commands, raw output, hashes, and replay instructions accompanies the paid review delivery.\n"
  },
  "sourceAudit": {
    "head": "93a757c008c1712fe235a2dbeed64487760f49ea",
    "base": "f69d2a8cb161c64bf6fe7f90843e00a5f68e9d20",
    "files": [
      {
        "path": ".github/workflows/rust-ci.yml",
        "sha256": "05c51ec92c936e722c37c6c5e1571a970b075c93cafc9e6214ce126d1ba06532",
        "bytes": 19043,
        "lines": 404
      },
      {
        "path": "Cargo.lock",
        "sha256": "c3813915f5dac5092471a3f036713f09ee8c365229f925566e8f61a81247e5b5",
        "bytes": 146327,
        "lines": 6204
      },
      {
        "path": "benchmarks/ledger-engine/README.md",
        "sha256": "f03542c4ed357ebcc101e24fa05d3f821b6ff3556a92f46bcd04e4a2b7ef5f10",
        "bytes": 7227,
        "lines": 61
      },
      {
        "path": "benchmarks/ledger-engine/blocks.csv",
        "sha256": "9f5d0c91161e6d8dec2486c8e52232d0aa04a6bc432ec31e7eb2f02241397bc4",
        "bytes": 453920,
        "lines": 2260,
        "csvRows": 2259,
        "columns": [
          "height",
          "block_id",
          "changed",
          "keyed_us",
          "paired_storage_us",
          "paired_primary_root_us",
          "main_storage_us",
          "main_primary_root_us",
          "fastpay_pre_effects",
          "kinds",
          "changed_fields"
        ]
      },
      {
        "path": "benchmarks/ledger-engine/isolated-transactions.csv",
        "sha256": "c88aa6ab5c6c0c90e7446425ebfcc25e98d7e1432e02dae31e7c14ef5726da0c",
        "bytes": 6928,
        "lines": 117,
        "csvRows": 116,
        "columns": [
          "kind",
          "isolated_blocks",
          "max_changed",
          "first_height_at_max",
          "observed_changed_fields"
        ]
      },
      {
        "path": "benchmarks/ledger-engine/join-replay.py",
        "sha256": "09a6d2ac36069b48099cc7652bb245a634207ce50e5c6c93b3e9cb81d5d01f9d",
        "bytes": 5770,
        "lines": 119,
        "syntax": "Python AST parsed; benchmark not executed"
      },
      {
        "path": "benchmarks/ledger-engine/prepare-main.py",
        "sha256": "8a5e0feed20d79787ca4d084990a6f76fc961df57dbbb6496344b670dd046be1",
        "bytes": 2792,
        "lines": 68,
        "syntax": "Python AST parsed; benchmark not executed"
      },
      {
        "path": "benchmarks/ledger-engine/transaction-fields.csv",
        "sha256": "c204d1e90f5a13a0aa014caa65c03ebe914102e10fd8f9d8c4fd2b9bb49145cb",
        "bytes": 16740,
        "lines": 117,
        "csvRows": 116,
        "columns": [
          "kind",
          "possible_write_fields",
          "dispatch"
        ]
      },
      {
        "path": "benchmarks/ledger-engine/transaction-fields.py",
        "sha256": "db2a3f969870cadbd1cd2c7117f981b0176690b03416d49015eb302226db82b1",
        "bytes": 8296,
        "lines": 163,
        "syntax": "Python AST parsed; benchmark not executed"
      },
      {
        "path": "crates/execution/src/atomic_swap_execution_tests.rs",
        "sha256": "c2f1122a20fb2c20b5ae145afe20dee1649a25b265dd38a3e53861c914238fe0",
        "bytes": 42693,
        "lines": 1138
      },
      {
        "path": "crates/execution/src/b23_facility_atomic_tests.rs",
        "sha256": "3af52de426c76fffd7fb7ad45886c3fd41bd3f5f5f9a6d17bdbac0b017dc812d",
        "bytes": 17185,
        "lines": 466
      },
      {
        "path": "crates/execution/src/bridge_governance_execution_tests.rs",
        "sha256": "d0964ed09d24d4ce94d84f31fe489cee51d302eaf5a7346dae3f3d9066f4c0de",
        "bytes": 82563,
        "lines": 1984
      },
      {
        "path": "crates/execution/src/core_asset_execution_tests.rs",
        "sha256": "b3ec8db61e5cf91307c540371b63c72155bfd13961664051d3add8737b2997ea",
        "bytes": 137580,
        "lines": 3421
      },
      {
        "path": "crates/execution/src/external_lane_release.rs",
        "sha256": "480e8d42eeb80dd66ab4d71556b084e58fc335dbb34f143cbf8a55cd39ebcc91",
        "bytes": 69751,
        "lines": 1844
      },
      {
        "path": "crates/execution/src/fastlane_primary.rs",
        "sha256": "3b5c3ce1cc324aec65070f078590a6ab5565c2c76fd63e56442f1538536aa10a",
        "bytes": 38319,
        "lines": 918
      },
      {
        "path": "crates/execution/src/fastswap_bridge.rs",
        "sha256": "3bb3485d8f8ec69e7e5f30989f6614e04109cc1599a2d0e0400d24712fb33144",
        "bytes": 45891,
        "lines": 1211
      },
      {
        "path": "crates/execution/src/fastswap_checkpoint.rs",
        "sha256": "ff4231561e05f818d5597845b208bf11e5ad87a35d40c93496c27b0efc8cdbd7",
        "bytes": 20341,
        "lines": 528
      },
      {
        "path": "crates/execution/src/fee_replay_execution_tests.rs",
        "sha256": "fc0dc68869d56e3bba60dad46b1830b1553b281e787589e3d205d970248a383d",
        "bytes": 119866,
        "lines": 2913
      },
      {
        "path": "crates/execution/src/solana_bridge.rs",
        "sha256": "9b6a9c635bdb429000a33e770b2da4dece02f1f37e2d07649cbf03258967215d",
        "bytes": 72411,
        "lines": 1853
      },
      {
        "path": "crates/execution/src/solana_exit_first_release_cases.rs",
        "sha256": "7eeff52dc3ef4355d8f22e39226a50e0f855b28c11b65d8b59484d7a9d2bdd66",
        "bytes": 6273,
        "lines": 135
      },
      {
        "path": "crates/execution/src/yolo_target_execution_tests.rs",
        "sha256": "d7b5ef9096a63f632f5004a353cefb96c77b12b5ee3c4933d7e95b84ce281a81",
        "bytes": 12783,
        "lines": 340
      },
      {
        "path": "crates/node/Cargo.toml",
        "sha256": "f62c0fc3f768d667ee196a58253fdf6370950ebd90dd93d3324be9a98d3e9f35",
        "bytes": 3288,
        "lines": 101
      },
      {
        "path": "crates/node/src/block_replay_wallet.rs",
        "sha256": "8dab51b32d0adfbef09039cdc0929e5e59203626efd4cba00bdc2c70009c6ae7",
        "bytes": 171428,
        "lines": 4304
      },
      {
        "path": "crates/node/src/ethereum_checkpoint_signing.rs",
        "sha256": "85d168a4f9cb0bc9ad1f7cf919ce789b7e747cf53db06fbaaa3e897ab0b6bdc9",
        "bytes": 105840,
        "lines": 2595
      },
      {
        "path": "crates/node/src/execution_actions.rs",
        "sha256": "5980538642e51d13e61d3c7fbfdfb968aa3492cd20f7018ac52495b6f738b46b",
        "bytes": 243992,
        "lines": 6103
      },
      {
        "path": "crates/node/src/fastpay_committee_prepare.rs",
        "sha256": "a4122ef372821bf9c572bfd34485b2a0ca3770d6611a6c17e1eea5662f405d95",
        "bytes": 36794,
        "lines": 932
      },
      {
        "path": "crates/node/src/fastpay_recovery_node.rs",
        "sha256": "515273a517168b748623901351c3e71d8220d0dc21bfb495ae340e6f1231ba2a",
        "bytes": 138419,
        "lines": 3585
      },
      {
        "path": "crates/node/src/fastswap_control_signing.rs",
        "sha256": "5dd038c8188f0295e36a4fafc3f3f1126638d1394a78af040e04dc15efa7b210",
        "bytes": 47866,
        "lines": 1190
      },
      {
        "path": "crates/node/src/fastswap_service.rs",
        "sha256": "032c443dbe80137a50fbcf1867af009426833a94405e3ee3e3510cc28164b02b",
        "bytes": 218975,
        "lines": 5361
      },
      {
        "path": "crates/node/src/keyed_ledger.rs",
        "sha256": "1150c6a57f28746fcda3f9e98a6711f5bcdf615104cb10e80058288699b0a53e",
        "bytes": 1601,
        "lines": 47
      },
      {
        "path": "crates/node/src/keyed_ledger_replay.rs",
        "sha256": "0d183726700ffcc5021bba14cf69c2e8c7ae19d06d960f45072b6b19ec0c8273",
        "bytes": 6196,
        "lines": 184
      },
      {
        "path": "crates/node/src/lib.rs",
        "sha256": "ab896c5b50e21a4fd44e840573a859f0ddb0e22dce3f7d293ba3e4d380bf12ff",
        "bytes": 46189,
        "lines": 725
      },
      {
        "path": "crates/node/src/lifecycle_queries.rs",
        "sha256": "8f71e3d4eb2a7f9e484f4a3df92482ca0f348a8c125c694a67e8a820da20e2fa",
        "bytes": 222842,
        "lines": 5708
      },
      {
        "path": "crates/node/src/rpc_read_summary.rs",
        "sha256": "956397b75298fcbbe85e918640f69c3b477cf544922ad6cff252f586d98c04e5",
        "bytes": 18331,
        "lines": 434
      },
      {
        "path": "crates/node/src/solana_exit_release_height_fastlane_cases.rs",
        "sha256": "d7078f41e973fde23be2c65ec5d9ab734f671795b5ef6e029f18d2863dc02b97",
        "bytes": 3055,
        "lines": 71
      },
      {
        "path": "crates/node/src/state_commitment.rs",
        "sha256": "24adceb123a30fc716df70793e58e27d7dbec6ac28773d10f0340e92b623d734",
        "bytes": 179599,
        "lines": 5269
      },
      {
        "path": "crates/node/src/tests/atomic_swap_consensus.rs",
        "sha256": "137fe990dd59a4b21a4411e38d64b2df63d9f4142d49c39f5bd9edb766fb57fb",
        "bytes": 85054,
        "lines": 2212
      },
      {
        "path": "crates/node/src/tests/external_lane_export_tests.rs",
        "sha256": "3e24a3745b595cf63b2e3120a1e7e6809534545d28bcc6cea021ab5b48359a3a",
        "bytes": 101423,
        "lines": 2003
      },
      {
        "path": "crates/node/src/tests/fastpay_recovery_committee_read_tests.rs",
        "sha256": "b227f1162694d75d4db68a0403b2177c2705ee214d6cc29330be46a5625f942d",
        "bytes": 13083,
        "lines": 318
      },
      {
        "path": "crates/node/src/tests/genesis_external_lane_tests.rs",
        "sha256": "1013ae8a5a54087aa75f5fe2d86f9b3bfc1ccf32e3f5e78df3b465c8b5b82e86",
        "bytes": 151321,
        "lines": 3236
      },
      {
        "path": "crates/node/src/tests/helpers_orchard_transfer_escrow.rs",
        "sha256": "ca3d5ac6f62d609255a603de7b87bad29a940e7814ba78fc725f27b59d9ffc0f",
        "bytes": 231919,
        "lines": 5571
      },
      {
        "path": "crates/node/src/vault_bridge_workflows.rs",
        "sha256": "75fb69f42a12c568f05df7e473287a7a8fbebbfd0268001927996b3e08ee1b42",
        "bytes": 175840,
        "lines": 4289
      },
      {
        "path": "crates/storage/src/transactional.rs",
        "sha256": "3c9ac116881d561e7fb9f5287789cca7474425e79436300d246f5b5f330c2e15",
        "bytes": 290489,
        "lines": 7389
      },
      {
        "path": "crates/storage/src/transactional/block_reads.rs",
        "sha256": "92809a2158eee9e025d27d5b7e73b4294b83f66f88b353dc870b2b65920716b7",
        "bytes": 5813,
        "lines": 141
      },
      {
        "path": "crates/storage/src/transactional/block_work_counts.rs",
        "sha256": "d4bc9898ac0371b90bc049852aa064d2d2336c496c854751855727db747d607a",
        "bytes": 2207,
        "lines": 73
      },
      {
        "path": "crates/types/Cargo.toml",
        "sha256": "b1467eb7ec40f205b3a93005f154ba10165c6a452202dab9f5b9b9cf9324ed20",
        "bytes": 695,
        "lines": 30
      },
      {
        "path": "crates/types/src/keyed_ledger/certificates.rs",
        "sha256": "4e228c67a1b873a95cc5e2e240b25c017495c1bb8af47e398f1b0596554b87a2",
        "bytes": 4742,
        "lines": 161
      },
      {
        "path": "crates/types/src/keyed_ledger/mod.rs",
        "sha256": "9a76a236b2abb5c146d184b84c329666b272066befadbedc1be6891013f463e6",
        "bytes": 11367,
        "lines": 328
      },
      {
        "path": "crates/types/src/keyed_ledger/tracked.rs",
        "sha256": "775dc2deb196c6bcfcd62fa4bc9ddbb6d54f317ec3e0324069aeac39c8f941b6",
        "bytes": 9900,
        "lines": 354
      },
      {
        "path": "crates/types/src/lib.rs",
        "sha256": "7a8b38a960ff659f38f51da5a9a7b452a54cc2f467fed76eea56f136ae89f9d1",
        "bytes": 1879,
        "lines": 66
      },
      {
        "path": "crates/types/src/market_nav_asset_types.rs",
        "sha256": "6731bc2f1616730653d33be51b6a5cb0766599ededaf0b7a1d4b3ad13160f8ff",
        "bytes": 203074,
        "lines": 5057
      },
      {
        "path": "crates/types/tests/fixtures/all_ledger_fields.json",
        "sha256": "510d42251c6b22393ac694518a225828b32ecb0b78c8a7cb0018c92e141632ac",
        "bytes": 19818,
        "lines": 55,
        "syntax": "JSON parsed"
      },
      {
        "path": "crates/types/tests/keyed_ledger.rs",
        "sha256": "e2c634ed3998d7fb798577465528169c87ab14f3c9baa627cf010ecdceeb769c",
        "bytes": 6913,
        "lines": 158
      },
      {
        "path": "docs/status/OPEN-SOURCE-PROOF-PUBLIC-INPUT-INVENTORY-20260716.json",
        "sha256": "0326356c1faaa63c6695d9ed93df0a2ff5e71c4a63eacbbba8cdb971cf1a49f8",
        "bytes": 86471,
        "lines": 1704,
        "syntax": "JSON parsed"
      }
    ],
    "namespaces": [
      {
        "tag": 30,
        "field": "fastpay_recovery_reveals",
        "kind": "certificates",
        "source": "crates/types/src/keyed_ledger/mod.rs#L266",
        "declaration": "crates/types/src/market_nav_asset_types.rs#L3827",
        "type": "LedgerVec<FastPayRecoveryRevealV1>,"
      },
      {
        "tag": 54,
        "field": "fastpay_recovery_reveals.certificate",
        "kind": "certificate",
        "source": "crates/types/src/keyed_ledger/mod.rs#L266",
        "declaration": "crates/types/src/market_nav_asset_types.rs#L3827",
        "type": "LedgerVec<FastPayRecoveryRevealV1>,"
      },
      {
        "tag": 31,
        "field": "fastpay_version_fences",
        "kind": "certificates",
        "source": "crates/types/src/keyed_ledger/mod.rs#L267",
        "declaration": "crates/types/src/market_nav_asset_types.rs#L3829",
        "type": "LedgerVec<FastPayVersionFenceV1>,"
      },
      {
        "tag": 55,
        "field": "fastpay_version_fences.certificate",
        "kind": "certificate",
        "source": "crates/types/src/keyed_ledger/mod.rs#L267",
        "declaration": "crates/types/src/market_nav_asset_types.rs#L3829",
        "type": "LedgerVec<FastPayVersionFenceV1>,"
      },
      {
        "tag": 1,
        "field": "accounts",
        "kind": "vector",
        "source": "crates/types/src/keyed_ledger/mod.rs#L270",
        "declaration": "crates/types/src/market_nav_asset_types.rs#L3768",
        "type": "LedgerVec<Account>,"
      },
      {
        "tag": 2,
        "field": "asset_definitions",
        "kind": "vector",
        "source": "crates/types/src/keyed_ledger/mod.rs#L271",
        "declaration": "crates/types/src/market_nav_asset_types.rs#L3770",
        "type": "LedgerVec<AssetDefinition>,"
      },
      {
        "tag": 3,
        "field": "trustlines",
        "kind": "vector",
        "source": "crates/types/src/keyed_ledger/mod.rs#L272",
        "declaration": "crates/types/src/market_nav_asset_types.rs#L3772",
        "type": "LedgerVec<TrustLine>,"
      },
      {
        "tag": 4,
        "field": "escrows",
        "kind": "vector",
        "source": "crates/types/src/keyed_ledger/mod.rs#L273",
        "declaration": "crates/types/src/market_nav_asset_types.rs#L3774",
        "type": "LedgerVec<Escrow>,"
      },
      {
        "tag": 5,
        "field": "nfts",
        "kind": "vector",
        "source": "crates/types/src/keyed_ledger/mod.rs#L274",
        "declaration": "crates/types/src/market_nav_asset_types.rs#L3776",
        "type": "LedgerVec<NftDefinition>,"
      },
      {
        "tag": 6,
        "field": "offers",
        "kind": "vector",
        "source": "crates/types/src/keyed_ledger/mod.rs#L275",
        "declaration": "crates/types/src/market_nav_asset_types.rs#L3778",
        "type": "LedgerVec<Offer>,"
      },
      {
        "tag": 7,
        "field": "nav_assets",
        "kind": "vector",
        "source": "crates/types/src/keyed_ledger/mod.rs#L276",
        "declaration": "crates/types/src/market_nav_asset_types.rs#L3780",
        "type": "LedgerVec<NavTrackedAsset>,"
      },
      {
        "tag": 8,
        "field": "nav_reserve_packets",
        "kind": "vector",
        "source": "crates/types/src/keyed_ledger/mod.rs#L277",
        "declaration": "crates/types/src/market_nav_asset_types.rs#L3782",
        "type": "LedgerVec<NavReservePacket>,"
      },
      {
        "tag": 9,
        "field": "nav_redemptions",
        "kind": "vector",
        "source": "crates/types/src/keyed_ledger/mod.rs#L278",
        "declaration": "crates/types/src/market_nav_asset_types.rs#L3784",
        "type": "LedgerVec<NavRedemption>,"
      },
      {
        "tag": 10,
        "field": "nav_proof_profiles",
        "kind": "vector",
        "source": "crates/types/src/keyed_ledger/mod.rs#L279",
        "declaration": "crates/types/src/market_nav_asset_types.rs#L3786",
        "type": "LedgerVec<NavProofProfile>,"
      },
      {
        "tag": 11,
        "field": "yolo_target_registrations",
        "kind": "vector",
        "source": "crates/types/src/keyed_ledger/mod.rs#L280",
        "declaration": "crates/types/src/market_nav_asset_types.rs#L3788",
        "type": "LedgerVec<YoloTargetRegistrationV1>,"
      },
      {
        "tag": 12,
        "field": "yolo_target_receipts",
        "kind": "vector",
        "source": "crates/types/src/keyed_ledger/mod.rs#L281",
        "declaration": "crates/types/src/market_nav_asset_types.rs#L3790",
        "type": "LedgerVec<YoloTargetReceiptV1>,"
      },
      {
        "tag": 13,
        "field": "nav_attestors",
        "kind": "vector",
        "source": "crates/types/src/keyed_ledger/mod.rs#L282",
        "declaration": "crates/types/src/market_nav_asset_types.rs#L3792",
        "type": "LedgerVec<NavAttestor>,"
      },
      {
        "tag": 14,
        "field": "market_ops_policies",
        "kind": "vector",
        "source": "crates/types/src/keyed_ledger/mod.rs#L283",
        "declaration": "crates/types/src/market_nav_asset_types.rs#L3794",
        "type": "LedgerVec<MarketOpsPolicyRegistration>,"
      },
      {
        "tag": 15,
        "field": "market_ops_envelopes",
        "kind": "vector",
        "source": "crates/types/src/keyed_ledger/mod.rs#L284",
        "declaration": "crates/types/src/market_nav_asset_types.rs#L3796",
        "type": "LedgerVec<FinalizedMarketOpsEnvelope>,"
      },
      {
        "tag": 16,
        "field": "fx_fix_states",
        "kind": "vector",
        "source": "crates/types/src/keyed_ledger/mod.rs#L285",
        "declaration": "crates/types/src/market_nav_asset_types.rs#L3798",
        "type": "LedgerVec<FxFixStateV1>,"
      },
      {
        "tag": 17,
        "field": "fx_fix_reservations",
        "kind": "vector",
        "source": "crates/types/src/keyed_ledger/mod.rs#L286",
        "declaration": "crates/types/src/market_nav_asset_types.rs#L3800",
        "type": "LedgerVec<FxFixReservationV1>,"
      },
      {
        "tag": 18,
        "field": "vault_bridge_receipts",
        "kind": "vector",
        "source": "crates/types/src/keyed_ledger/mod.rs#L287",
        "declaration": "crates/types/src/market_nav_asset_types.rs#L3802",
        "type": "LedgerVec<VaultBridgeReceipt>,"
      },
      {
        "tag": 19,
        "field": "vault_bridge_bucket_states",
        "kind": "vector",
        "source": "crates/types/src/keyed_ledger/mod.rs#L288",
        "declaration": "crates/types/src/market_nav_asset_types.rs#L3804",
        "type": "LedgerVec<VaultBridgeBucketState>,"
      },
      {
        "tag": 20,
        "field": "vault_bridge_allocations",
        "kind": "vector",
        "source": "crates/types/src/keyed_ledger/mod.rs#L289",
        "declaration": "crates/types/src/market_nav_asset_types.rs#L3806",
        "type": "LedgerVec<VaultBridgeAllocation>,"
      },
      {
        "tag": 21,
        "field": "vault_bridge_redemptions",
        "kind": "vector",
        "source": "crates/types/src/keyed_ledger/mod.rs#L290",
        "declaration": "crates/types/src/market_nav_asset_types.rs#L3808",
        "type": "LedgerVec<VaultBridgeRedemption>,"
      },
      {
        "tag": 22,
        "field": "vault_bridge_deposits",
        "kind": "vector",
        "source": "crates/types/src/keyed_ledger/mod.rs#L291",
        "declaration": "crates/types/src/market_nav_asset_types.rs#L3810",
        "type": "LedgerVec<VaultBridgeDepositRecord>,"
      },
      {
        "tag": 23,
        "field": "pftl_uniswap_routes",
        "kind": "vector",
        "source": "crates/types/src/keyed_ledger/mod.rs#L292",
        "declaration": "crates/types/src/market_nav_asset_types.rs#L3812",
        "type": "LedgerVec<PftlUniswapConsensusRouteState>,"
      },
      {
        "tag": 24,
        "field": "pftl_uniswap_source_custody",
        "kind": "vector",
        "source": "crates/types/src/keyed_ledger/mod.rs#L293",
        "declaration": "crates/types/src/market_nav_asset_types.rs#L3814",
        "type": "LedgerVec<PftlUniswapSourceCustody>,"
      },
      {
        "tag": 26,
        "field": "pftl_uniswap_receipts",
        "kind": "vector",
        "source": "crates/types/src/keyed_ledger/mod.rs#L294",
        "declaration": "crates/types/src/market_nav_asset_types.rs#L3819",
        "type": "LedgerVec<PftlUniswapConsensusReceipt>,"
      },
      {
        "tag": 27,
        "field": "owned_objects",
        "kind": "vector",
        "source": "crates/types/src/keyed_ledger/mod.rs#L295",
        "declaration": "crates/types/src/market_nav_asset_types.rs#L3821",
        "type": "LedgerVec<OwnedObject>,"
      },
      {
        "tag": 29,
        "field": "fastpay_recovery_committees",
        "kind": "vector",
        "source": "crates/types/src/keyed_ledger/mod.rs#L296",
        "declaration": "crates/types/src/market_nav_asset_types.rs#L3825",
        "type": "LedgerVec<FastPayRecoveryCommitteeV1>,"
      },
      {
        "tag": 32,
        "field": "fast_lane_reserves",
        "kind": "vector",
        "source": "crates/types/src/keyed_ledger/mod.rs#L297",
        "declaration": "crates/types/src/market_nav_asset_types.rs#L3831",
        "type": "LedgerVec<FastLaneReserveBalanceV1>,"
      },
      {
        "tag": 33,
        "field": "fast_lane_deposit_receipts",
        "kind": "vector",
        "source": "crates/types/src/keyed_ledger/mod.rs#L298",
        "declaration": "crates/types/src/market_nav_asset_types.rs#L3833",
        "type": "LedgerVec<FastLaneDepositReceiptV1>,"
      },
      {
        "tag": 34,
        "field": "redeemed_fast_lane_exit_claims",
        "kind": "vector",
        "source": "crates/types/src/keyed_ledger/mod.rs#L299",
        "declaration": "crates/types/src/market_nav_asset_types.rs#L3835",
        "type": "LedgerVec<FastSwapExitClaimIdV1>,"
      },
      {
        "tag": 35,
        "field": "fast_lane_asset_rules",
        "kind": "vector",
        "source": "crates/types/src/keyed_ledger/mod.rs#L300",
        "declaration": "crates/types/src/market_nav_asset_types.rs#L3837",
        "type": "LedgerVec<FastAssetRuleV1>,"
      },
      {
        "tag": 36,
        "field": "fast_lane_holder_permits",
        "kind": "vector",
        "source": "crates/types/src/keyed_ledger/mod.rs#L301",
        "declaration": "crates/types/src/market_nav_asset_types.rs#L3839",
        "type": "LedgerVec<FastHolderPermitV1>,"
      },
      {
        "tag": 37,
        "field": "fastswap_policy_snapshots",
        "kind": "vector",
        "source": "crates/types/src/keyed_ledger/mod.rs#L302",
        "declaration": "crates/types/src/market_nav_asset_types.rs#L3841",
        "type": "LedgerVec<FastSwapPolicySnapshotV1>,"
      },
      {
        "tag": 38,
        "field": "fastswap_committees",
        "kind": "vector",
        "source": "crates/types/src/keyed_ledger/mod.rs#L303",
        "declaration": "crates/types/src/market_nav_asset_types.rs#L3843",
        "type": "LedgerVec<FastSwapCommitteeV1>,"
      },
      {
        "tag": 39,
        "field": "fast_lane_prepare_fences",
        "kind": "vector",
        "source": "crates/types/src/keyed_ledger/mod.rs#L304",
        "declaration": "crates/types/src/market_nav_asset_types.rs#L3845",
        "type": "LedgerVec<FastLanePrepareFenceV1>,"
      },
      {
        "tag": 40,
        "field": "fast_lane_checkpoint_anchors",
        "kind": "vector",
        "source": "crates/types/src/keyed_ledger/mod.rs#L305",
        "declaration": "crates/types/src/market_nav_asset_types.rs#L3847",
        "type": "LedgerVec<FastLaneCheckpointCertificateV1>,"
      },
      {
        "tag": 42,
        "field": "ethereum_arbitrum_finality_states",
        "kind": "vector",
        "source": "crates/types/src/keyed_ledger/mod.rs#L306",
        "declaration": "crates/types/src/market_nav_asset_types.rs#L3851",
        "type": "LedgerVec<EthereumArbitrumFinalityStateV2>,"
      },
      {
        "tag": 43,
        "field": "arc_finality_states",
        "kind": "vector",
        "source": "crates/types/src/keyed_ledger/mod.rs#L307",
        "declaration": "crates/types/src/market_nav_asset_types.rs#L3853",
        "type": "LedgerVec<PfUsdcArcFinalityStateV1>,"
      },
      {
        "tag": 44,
        "field": "beacon_finality_states",
        "kind": "vector",
        "source": "crates/types/src/keyed_ledger/mod.rs#L308",
        "declaration": "crates/types/src/market_nav_asset_types.rs#L3858",
        "type": "LedgerVec<PfUsdcBeaconFinalityStateV1>,"
      },
      {
        "tag": 47,
        "field": "fast_ingress_campaigns",
        "kind": "vector",
        "source": "crates/types/src/keyed_ledger/mod.rs#L309",
        "declaration": "crates/types/src/market_nav_asset_types.rs#L3865",
        "type": "LedgerVec<FastIngressCampaignStateV1>,"
      },
      {
        "tag": 48,
        "field": "external_lanes",
        "kind": "vector",
        "source": "crates/types/src/keyed_ledger/mod.rs#L310",
        "declaration": "crates/types/src/market_nav_asset_types.rs#L3868",
        "type": "LedgerVec<ExternalLaneState>,"
      },
      {
        "tag": 25,
        "field": "collected_private_fees",
        "kind": "map",
        "source": "crates/types/src/keyed_ledger/mod.rs#L313",
        "declaration": "crates/types/src/market_nav_asset_types.rs#L3817",
        "type": "LedgerMap<u64>,"
      },
      {
        "tag": 46,
        "field": "additional_solana_routes",
        "kind": "map",
        "source": "crates/types/src/keyed_ledger/mod.rs#L314",
        "declaration": "crates/types/src/market_nav_asset_types.rs#L3863",
        "type": "LedgerMap<SolanaRouteState>,"
      },
      {
        "tag": 49,
        "field": "nfts_by_id",
        "kind": "map",
        "source": "crates/types/src/keyed_ledger/mod.rs#L315",
        "declaration": "crates/types/src/market_nav_asset_types.rs#L3872",
        "type": "LedgerMap<NftDefinition>,"
      },
      {
        "tag": 50,
        "field": "used_nft_serials",
        "kind": "map",
        "source": "crates/types/src/keyed_ledger/mod.rs#L316",
        "declaration": "crates/types/src/market_nav_asset_types.rs#L3876",
        "type": "LedgerMap<u64>,"
      },
      {
        "tag": 51,
        "field": "nft_collection_policies",
        "kind": "map",
        "source": "crates/types/src/keyed_ledger/mod.rs#L317",
        "declaration": "crates/types/src/market_nav_asset_types.rs#L3880",
        "type": "LedgerMap<NftCollectionPolicyV1>,"
      },
      {
        "tag": 52,
        "field": "asset_bridge_holds",
        "kind": "map",
        "source": "crates/types/src/keyed_ledger/mod.rs#L318",
        "declaration": "crates/types/src/market_nav_asset_types.rs#L3883",
        "type": "LedgerMap<AssetBridgeHoldV1>,"
      },
      {
        "tag": 53,
        "field": "revoked_fast_lane_holder_permits",
        "kind": "map",
        "source": "crates/types/src/keyed_ledger/mod.rs#L319",
        "declaration": "crates/types/src/market_nav_asset_types.rs#L3886",
        "type": "LedgerMap<u64>,"
      },
      {
        "tag": 45,
        "field": "solana_route",
        "kind": "tracked_option",
        "source": "crates/types/src/keyed_ledger/mod.rs#L322",
        "declaration": "crates/types/src/market_nav_asset_types.rs#L3860",
        "type": "LedgerOption<SolanaRouteState>,"
      },
      {
        "tag": 28,
        "field": "fastpay_recovery_policy",
        "kind": "scalar",
        "source": "crates/types/src/keyed_ledger/mod.rs#L325",
        "declaration": "crates/types/src/market_nav_asset_types.rs#L3823",
        "type": "Option<FastPayRecoveryPolicyV1>,"
      },
      {
        "tag": 41,
        "field": "fastswap_activation_height",
        "kind": "scalar",
        "source": "crates/types/src/keyed_ledger/mod.rs#L326",
        "declaration": "crates/types/src/market_nav_asset_types.rs#L3849",
        "type": "Option<u64>,"
      }
    ],
    "checks": {
      "changedFiles": 54,
      "ledgerFields": 53,
      "namespaces": 55,
      "fixtureFieldCoverage": 53,
      "authorCsvBlockRows": 2259,
      "authorCsvIsolatedTotal": 2090,
      "authorCsvMaxDelta": 99,
      "benchmarkRerun": false,
      "archiveRerun": false
    },
    "limits": "CSV consistency and source parsing do not independently reproduce author measurements or prove transaction inventory soundness."
  },
  "files": {
    "original_controls.rs": {
      "content": "#![cfg(feature = \"keyed-ledger\")]\n// Independent review controls. Synthetic state tests storage, not consensus validity.\nuse postfiat_types::{Account, LedgerState};\nuse postfiat_types::keyed_ledger::{decode, entries, Changes, Mirror, Rows};\n\nfn seed() -> LedgerState {\n    serde_json::from_str(include_str!(\"fixtures/all_ledger_fields.json\")).unwrap()\n}\nfn slot(tag: u8, n: u64) -> Vec<u8> {\n    [&[tag][..], &n.to_be_bytes()].concat()\n}\nfn apply(rows: &mut Rows, delta: &Changes) {\n    for (k,v) in delta {\n        if let Some(v) = v { rows.insert(k.clone(),v.clone()); } else { rows.remove(k); }\n    }\n}\nfn checkpoint(ledger: &mut LedgerState, mirror: &mut Mirror) -> Changes {\n    let mut independently_applied = mirror.rows().clone();\n    let delta = mirror.advance(ledger).unwrap();\n    apply(&mut independently_applied,&delta);\n    assert_eq!(independently_applied,entries(ledger).unwrap());\n    assert_eq!(mirror.rows(),&independently_applied);\n    assert_eq!(decode(&independently_applied).unwrap(),*ledger);\n    delta\n}\n\n#[test]\nfn golden_keys_preserve_empty_unicode_duplicate_and_zero_identity() {\n    let mut l=LedgerState::empty();\n    for k in [\"\", \"é\", \"e\\u{301}\", \"\\0\", \"a/b\"] { l.collected_private_fees.insert(k.into(),0); }\n    l.accounts.push(Account::new(\"duplicate\",0,None));\n    l.accounts.push(Account::new(\"duplicate\",u64::MAX,None));\n    l.fastswap_activation_height=Some(0);\n    let rows=entries(&l).unwrap();\n    assert_eq!(rows.len(),8);\n    for k in [vec![25],vec![25,0xc3,0xa9],vec![25,b'e',0xcc,0x81],vec![25,0],vec![25,b'a',b'/',b'b']] {\n        assert_eq!(rows.get(&k).unwrap(),b\"0\");\n    }\n    assert_ne!(rows[&slot(1,0)],rows[&slot(1,1)]);\n    assert_eq!(rows[&vec![41]],b\"0\");\n    assert_eq!(decode(&rows).unwrap(),l);\n    let mut bad=rows.clone();bad.insert(vec![41],b\"0\\n\".to_vec());assert!(decode(&bad).is_err());\n    let mut bad=rows.clone();bad.remove(&slot(1,0));assert!(decode(&bad).is_err());\n    let mut bad=rows;bad.insert(vec![25,0xff],b\"0\".to_vec());assert!(decode(&bad).is_err());\n}\n\n#[test]\nfn positional_middle_deletion_and_reorder_are_not_identity_keyed() {\n    let mut l=LedgerState::new((0..6).map(|i|Account::new(format!(\"a{i}\"),i,None)).collect());\n    let mut m=Mirror::new(&mut l).unwrap();\n    l.accounts.remove(1);\n    let d=checkpoint(&mut l,&mut m);\n    assert_eq!(d.len(),5);assert_eq!(d[&slot(1,5)],None);\n    assert!(!d.contains_key(&slot(1,0)));\n    l.accounts.reverse();assert_eq!(checkpoint(&mut l,&mut m).len(),4);\n    l.accounts.swap_remove(1);assert_eq!(checkpoint(&mut l,&mut m).len(),2);\n    l.accounts.truncate(1);assert_eq!(checkpoint(&mut l,&mut m).len(),3);\n    l.accounts.clear();assert_eq!(checkpoint(&mut l,&mut m).len(),1);\n    assert!(checkpoint(&mut l,&mut m).is_empty());\n}\n\n#[test]\nfn deterministic_mixed_mutations_match_full_projection_after_each_epoch() {\n    let mut l=LedgerState::empty();let mut m=Mirror::new(&mut l).unwrap();let mut x=559u64;\n    for i in 0..512 {\n        x=x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);\n        match (x>>32)%12 {\n            0=>l.accounts.push(Account::new(format!(\"{i}\"),x,None)),\n            1=>{l.accounts.pop();},\n            2=>l.accounts.reverse(),\n            3=>l.accounts.retain(|a|a.balance%3!=0),\n            4=>l.accounts.sort_by_key(|a|a.balance%7),\n            5=>{if let Some(a)=l.accounts.iter_mut().find(|a|a.balance%2==0){a.sequence+=1;}},\n            6=>{for a in l.accounts.iter_mut().filter(|a|a.balance%2==1){a.sequence+=1;}},\n            7=>{l.collected_private_fees.insert(format!(\"k{}\",x%9),x);},\n            8=>{l.collected_private_fees.remove(&format!(\"k{}\",x%9));},\n            9=>{*l.collected_private_fees.entry(\"entry\".into()).or_insert(0)+=1;},\n            10=>{if let Some(a)=l.accounts.first_mut(){a.balance^=x;}},\n            _=>{l.fastswap_activation_height=if i%2==0 {Some(x)}else{None};},\n        }\n        checkpoint(&mut l,&mut m);\n    }\n    println!(\"512 deterministic mixed-operation epochs matched full projection\");\n}\n\n#[test]\nfn discarded_and_old_branches_and_cross_namespace_swaps_are_isolated() {\n    let mut l=seed();let mut m=Mirror::new(&mut l).unwrap();\n    let mut old=l.clone();let mut discard=l.clone();\n    discard.accounts.clear();discard.fastpay_recovery_reveals.clear();\n    assert!(checkpoint(&mut l,&mut m).is_empty());\n    l.collected_private_fees.insert(\"live\".into(),42);\n    checkpoint(&mut l,&mut m);\n    old.accounts[0].balance=77;\n    checkpoint(&mut old,&mut m);\n    assert!(!old.collected_private_fees.contains_key(\"live\"));\n    old.collected_private_fees.insert(\"fee\".into(),3);\n    old.used_nft_serials.insert(\"serial\".into(),8);\n    checkpoint(&mut old,&mut m);\n    std::mem::swap(&mut old.collected_private_fees,&mut old.used_nft_serials);\n    checkpoint(&mut old,&mut m);\n    assert_eq!(old.collected_private_fees[\"serial\"],8);\n    let mut decoded:LedgerState=serde_json::from_slice(&serde_json::to_vec(&old).unwrap()).unwrap();\n    decoded.collected_private_fees.clear();checkpoint(&mut decoded,&mut m);\n}\n\n#[test]\nfn certificate_and_metadata_changes_have_separate_rows_and_required_pairing() {\n    let mut l=seed();let mut m=Mirror::new(&mut l).unwrap();\n    let cert=l.fastpay_version_fences[0].certificate.take().unwrap();\n    let d=checkpoint(&mut l,&mut m);assert_eq!(d,[(slot(55,0),None)].into_iter().collect());\n    l.fastpay_version_fences[0].certificate=Some(cert);\n    assert_eq!(checkpoint(&mut l,&mut m).keys().cloned().collect::<Vec<_>>(),vec![slot(55,0)]);\n    l.fastpay_version_fences[0].decided_at_height=8;\n    assert_eq!(checkpoint(&mut l,&mut m).keys().cloned().collect::<Vec<_>>(),vec![slot(31,0)]);\n    let mut missing=entries(&l).unwrap();missing.remove(&slot(54,0));assert!(decode(&missing).is_err());\n    let mut orphan=entries(&l).unwrap();orphan.remove(&slot(30,0));assert!(decode(&orphan).is_err());\n    let other=l.fastpay_version_fences[0].clone();l.fastpay_version_fences.push(other);\n    l.fastpay_version_fences[1].decided_at_height=9;checkpoint(&mut l,&mut m);\n    l.fastpay_version_fences.remove(0);let d=checkpoint(&mut l,&mut m);\n    assert_eq!(d.len(),3);assert_eq!(d[&slot(31,1)],None);assert_eq!(d[&slot(55,1)],None);\n}\n\n#[test]\nfn nested_mutable_option_and_map_values_are_detected() {\n    let mut l=seed();let mut m=Mirror::new(&mut l).unwrap();\n    l.solana_route.as_mut().unwrap().client.epoch=9;\n    assert_eq!(checkpoint(&mut l,&mut m).keys().cloned().collect::<Vec<_>>(),vec![vec![45]]);\n    for route in l.additional_solana_routes.values_mut(){route.client.epoch=10;}\n    assert_eq!(checkpoint(&mut l,&mut m).keys().cloned().collect::<Vec<_>>(),vec![vec![46,b'k']]);\n    l.solana_route=postfiat_types::ledger_option(None);\n    assert_eq!(checkpoint(&mut l,&mut m),[(vec![45],None)].into_iter().collect());\n    l.additional_solana_routes.get_mut(\"k\").unwrap().profile.route_epoch=7;\n    checkpoint(&mut l,&mut m);\n}\n\n#[test]\nfn replacing_every_field_clears_all_55_namespaces_without_phantom_rows() {\n    let mut l=seed();let before=entries(&l).unwrap();\n    let tags:std::collections::BTreeSet<_>=before.keys().map(|k|k[0]).collect();\n    assert_eq!(tags,(1..=55).collect());\n    let mut m=Mirror::new(&mut l).unwrap();\n    l=LedgerState::empty();let d=checkpoint(&mut l,&mut m);\n    assert_eq!(d.len(),before.len());assert!(d.values().all(Option::is_none));\n    l=seed();checkpoint(&mut l,&mut m);assert_eq!(m.rows(),&before);\n}\n\n#[test]\nfn stable_sort_matches_standard_vec_for_all_720_permutations() {\n    fn permute(a:&mut [usize],i:usize,count:&mut usize){\n        if i==a.len(){\n            let mut l=LedgerState::new(a.iter().map(|i|Account::new(i.to_string(),(*i%3)as u64,None)).collect());\n            let mut expected=l.accounts.to_vec();expected.sort_by_key(|a|a.balance);\n            let mut m=Mirror::new(&mut l).unwrap();l.accounts.sort_by_key(|a|a.balance);\n            assert_eq!(l.accounts.as_slice(),expected);checkpoint(&mut l,&mut m);*count+=1;return;\n        }\n        for j in i..a.len(){a.swap(i,j);permute(a,i+1,count);a.swap(i,j);}\n    }\n    let mut n=0;permute(&mut[0,1,2,3,4,5],0,&mut n);assert_eq!(n,720);\n    println!(\"720 permutations match stable Vec sort and row replay\");\n}\n\n#[test]\nfn negative_control_dropping_one_write_is_detected_by_full_oracle() {\n    let mut l=LedgerState::empty();let mut m=Mirror::new(&mut l).unwrap();let mut faulty=m.rows().clone();\n    l.accounts.push(Account::new(\"new\",7,None));l.collected_private_fees.insert(\"fee\".into(),3);\n    let mut d=m.advance(&mut l).unwrap();d.remove(&slot(1,0));apply(&mut faulty,&d);\n    assert_ne!(faulty,entries(&l).unwrap());assert_ne!(decode(&faulty).unwrap(),l);\n}\n",
      "sha256": "983eff441df96c6b3e405afb13599c0a1ed1a102bfdd839d9ea96d2eddd9e1f3"
    },
    "engine_controls.rs": {
      "content": "use postfiat_state_engine::{bare_root,wrap,Block,Config,Engine,Limits,Origin,View};\nuse postfiat_types::{Account,LedgerState,keyed_ledger::{entries,decode,Mirror,Rows}};\nuse std::{io,sync::{Arc,Mutex}};\n#[path=\"source/crates/node/src/keyed_ledger.rs\"]\nmod reviewed_node_helper;\n\nfn configuration(l:&LedgerState)->Config {\n    Config::new(Origin{chain_id:b\"review559\".to_vec(),genesis_digest:[1;48],version:1,parent_id:[2;48],\n        wrapped_root:wrap(b\"review559\",&[1;48],1,&bare_root(entries(l).unwrap()).unwrap()).unwrap()},\n        Limits{record:1<<20,stage:8<<20,resident:128<<20,leases:8,disk_reserve:0},&[3;32]).unwrap()\n}\nfn read_rows(v:&View)->Rows {\n    let mut rows=Rows::new();v.visit(|k,v|{rows.insert(k.to_vec(),v.to_vec());Ok(())}).unwrap();rows\n}\n// Independent replay oracle reconstructs a full row diff from saved synthetic\n// final ledger states. This is not the author's archive callback or live execution.\nfn replay(parent:&View,evidence:&[u8])->io::Result<Block>{\n    let ledger:LedgerState=serde_json::from_slice(evidence)?;let full=entries(&ledger)?;\n    let before=read_rows(parent);let mut delta=postfiat_types::keyed_ledger::Changes::new();\n    for k in before.keys().chain(full.keys()) {\n        if before.get(k)!=full.get(k){delta.insert(k.clone(),full.get(k).cloned());}\n    }\n    Ok(Block{height:parent.height()+1,parent:parent.id(),id:[(parent.height()+1)as u8;48],\n        version:parent.version(),prior:parent.checkpoint(),due:false,signed_root:None,receipts:vec![],\n        changes:reviewed_node_helper::engine_changes(delta)})\n}\n#[test]\nfn original_journal_commits_equal_full_oracle_and_durable_reopen_replay(){\n    let mut l=LedgerState::new((0..6).map(|i|Account::new(format!(\"account{i}\"),i,None)).collect());\n    let config=configuration(&l);let mut mirror=Mirror::new(&mut l).unwrap();\n    let pending:Arc<Mutex<Option<Block>>>=Arc::default();let receive=pending.clone();\n    let temp=tempfile::tempdir().unwrap();let dir=temp.path().join(\"rows\");\n    let mut engine=Engine::create(&dir,config.clone(),mirror.rows().clone().into_iter(),move|_,e|{\n        let b=receive.lock().unwrap().take().ok_or_else(||io::Error::other(\"missing synthetic block\"))?;\n        let _:LedgerState=serde_json::from_slice(e)?;Ok(b)\n    },None).unwrap();\n    for height in 1..=16u64 {\n        match height%4{\n            0=>{l.accounts.remove(0);},\n            1=>l.accounts.push(Account::new(format!(\"new{height}\"),height,None)),\n            2=>l.accounts.reverse(),\n            _=>{l.accounts[0].balance+=height;},\n        }\n        if height%3==0{l.collected_private_fees.clear();}else{l.collected_private_fees.insert(\"é\".into(),height);}\n        l.fastswap_activation_height=Some(height);\n        let parent=engine.view().unwrap();\n        let delta=mirror.advance(&mut l).unwrap();let id=[height as u8;48];\n        *pending.lock().unwrap()=Some(Block{height,parent:parent.id(),id,version:parent.version(),\n            prior:parent.checkpoint(),due:false,signed_root:None,receipts:vec![],changes:reviewed_node_helper::engine_changes(delta)});\n        drop(parent);engine.submit(height,id,&serde_json::to_vec(&l).unwrap()).unwrap();\n        let v=engine.view().unwrap();let full=entries(&l).unwrap();\n        assert_eq!(read_rows(&v),full);assert_eq!(v.rows(),full.len()as u64);\n        assert_eq!(v.root(),reviewed_node_helper::full_root(&l).unwrap());\n    }\n    drop(engine);\n    let reopened=Engine::open(&dir,config,replay,None).unwrap();let v=reopened.view().unwrap();\n    assert_eq!(v.height(),16);assert_eq!(read_rows(&v),entries(&l).unwrap());\n    assert_eq!(decode(&read_rows(&v)).unwrap(),l);\n    println!(\"16 synthetic journal commits and durable reopen replay matched full rows and SBK1 roots\");\n}\n\n#[test]\nfn negative_control_wrong_expected_genesis_root_is_rejected(){\n    let l=LedgerState::new(vec![Account::new(\"present\",1,None)]);\n    let wrong=configuration(&LedgerState::empty());let temp=tempfile::tempdir().unwrap();\n    assert!(Engine::create(&temp.path().join(\"rows\"),wrong,entries(&l).unwrap().into_iter(),replay,None).is_err());\n}\n",
      "sha256": "3f3eb010a2513ecdb03a23c0f57ad9028a8195450e10037bcfd7623008e9be59"
    },
    "review559_compat.rs": {
      "content": "use postfiat_types::LedgerState;\nuse sha2::{Digest,Sha256};\nfn main(){\n    let raw=std::fs::read(std::env::args().nth(1).expect(\"synthetic fixture path\")).unwrap();\n    let ledger:LedgerState=serde_json::from_slice(&raw).unwrap();\n    for (label,state) in [(\"all-fields\",ledger),(\"empty\",LedgerState::empty())]{\n        let json=serde_json::to_vec(&state).unwrap();let cbor=serde_cbor::to_vec(&state).unwrap();\n        println!(\"{label} json_bytes={} json_sha256={:x} cbor_bytes={} cbor_sha256={:x}\",json.len(),Sha256::digest(&json),cbor.len(),Sha256::digest(&cbor));\n        assert_eq!(serde_json::from_slice::<LedgerState>(&json).unwrap(),state);\n        assert_eq!(serde_cbor::from_slice::<LedgerState>(&cbor).unwrap(),state);\n    }\n}\n",
      "sha256": "036d1225483691d671cae71c8b955c13b0c6ce4a12e56fbe218f734786025e3e"
    },
    "source_audit.py": {
      "content": "import ast,csv,hashlib,json,re,subprocess\nfrom pathlib import Path\nR=Path(__file__).resolve().parent\nS=R/'source'\nHEAD='93a757c008c1712fe235a2dbeed64487760f49ea'\nBASE='f69d2a8cb161c64bf6fe7f90843e00a5f68e9d20'\npaths=subprocess.check_output(['git','diff','--name-only',BASE,HEAD],cwd=S,text=True).splitlines()\nassert len(paths)==54\nsource=(S/'crates/types/src/market_nav_asset_types.rs').read_text()\ndefinition=source.split('pub struct LedgerState {',1)[1].split('\\n}',1)[0]\nfields=re.findall(r'pub (\\w+): ([^\\n]+)',definition)\nassert len(fields)==53\nschema=(S/'crates/types/src/keyed_ledger/mod.rs').read_text()\nsection=schema.split('schema! {',1)[1]\nnamespaces=[]\nfor kind,body in re.findall(r'(certificates|vector|map|tracked_option|scalar)\\s*\\{([^}]+)\\}',section):\n    for raw,field in re.findall(r'([0-9 +]+) => (\\w+),',body):\n        tags=[int(x) for x in raw.split('+')]\n        line=next(i for i,x in enumerate(schema.splitlines(),1) if f'=> {field},' in x)\n        for i,tag in enumerate(tags):\n            namespaces.append(dict(tag=tag,field=field+('.certificate' if i else ''),kind='certificate' if i else kind,source=f'crates/types/src/keyed_ledger/mod.rs#L{line}'))\nassert sorted(x['tag'] for x in namespaces)==list(range(1,56))\nassert {n['field'] for n in namespaces if n['kind']!='certificate'}=={x[0] for x in fields}\nfor x in namespaces:\n    field=x['field'].split('.')[0]\n    x['declaration']=next(f'crates/types/src/market_nav_asset_types.rs#L{i}' for i,line in enumerate(source.splitlines(),1) if f'pub {field}:' in line)\n    x['type']=dict(fields)[field]\nfixture=json.loads((S/'crates/types/tests/fixtures/all_ledger_fields.json').read_text())\nassert set(fixture)=={f for f,_ in fields}\nmanifest=[]\nfor p in paths:\n    raw=(S/p).read_bytes()\n    record=dict(path=p,sha256=hashlib.sha256(raw).hexdigest(),bytes=len(raw),lines=len(raw.splitlines()))\n    if p.endswith('.py'):ast.parse(raw);record['syntax']='Python AST parsed; benchmark not executed'\n    if p.endswith('.json'):json.loads(raw);record['syntax']='JSON parsed'\n    if p.endswith('.csv'):\n        rows=list(csv.DictReader(raw.decode().splitlines()));assert all(None not in r for r in rows)\n        record.update(csvRows=len(rows),columns=list(rows[0]) if rows else [])\n    manifest.append(record)\nblocks=list(csv.DictReader((S/'benchmarks/ledger-engine/blocks.csv').open()))\nisolated=list(csv.DictReader((S/'benchmarks/ledger-engine/isolated-transactions.csv').open()))\ncatalog=list(csv.DictReader((S/'benchmarks/ledger-engine/transaction-fields.csv').open()))\nassert [int(r['height']) for r in blocks]==list(range(1,2260))\nassert sum(int(r['isolated_blocks']) for r in isolated)==2090\nassert max(int(r['changed']) for r in blocks)==99\nknown={x['field'] for x in namespaces}\nassert all(set(filter(None,r['changed_fields'].split('|')))<=known for r in blocks)\nassert all(set(filter(None,r['possible_write_fields'].split('|')))<=known for r in catalog)\nresult=dict(head=HEAD,base=BASE,files=manifest,namespaces=namespaces,\n    checks={'changedFiles':54,'ledgerFields':53,'namespaces':55,'fixtureFieldCoverage':53,\n    'authorCsvBlockRows':len(blocks),'authorCsvIsolatedTotal':2090,'authorCsvMaxDelta':99,\n    'benchmarkRerun':False,'archiveRerun':False},\n    limits='CSV consistency and source parsing do not independently reproduce author measurements or prove transaction inventory soundness.')\n(R/'source-audit.json').write_text(json.dumps(result,indent=2)+'\\n')\nprint(json.dumps(result['checks'],indent=2))\n",
      "sha256": "1e14c80a42b8ae16ad6d8a21a3c8c4f52f158370a9f8828d099c52497bb2657b"
    },
    "replay.py": {
      "content": "#!/usr/bin/env python3\n\"\"\"Replay the self-contained PR559 review packet against its pinned public source.\"\"\"\nimport argparse,hashlib,json,os,pathlib,platform,subprocess,sys\np=argparse.ArgumentParser();p.add_argument('--report',type=pathlib.Path,required=True);p.add_argument('--source',type=pathlib.Path,required=True);p.add_argument('--full',action='store_true');a=p.parse_args()\nreport=a.report.read_text();packet=json.loads(report.split('<!-- BEGIN REPLAY_BUNDLE -->\\n```json\\n',1)[1].split('\\n```\\n<!-- END REPLAY_BUNDLE -->',1)[0]);source=a.source.resolve();out=a.report.resolve().parent/'downloaded-replay';out.mkdir(exist_ok=True)\nassert subprocess.check_output(['git','rev-parse','HEAD'],cwd=source,text=True).strip()==packet['head']\nfor record in packet['sourceAudit']['files']:\n    path=source/record['path'];assert hashlib.sha256(path.read_bytes()).hexdigest()==record['sha256'],record['path']\nfor name,entry in packet['files'].items():\n    assert not pathlib.PurePosixPath(name).is_absolute() and '..' not in pathlib.PurePosixPath(name).parts\n    assert hashlib.sha256(entry['content'].encode()).hexdigest()==entry['sha256'],name\ndef install(name,dest):\n    content=packet['files'][name]['content'];dest.parent.mkdir(parents=True,exist_ok=True)\n    if dest.exists():assert dest.read_text()==content,str(dest)\n    else:dest.write_text(content)\ninstall('original_controls.rs',source/'crates/types/tests/review559_controls.rs')\ncommands=[['cargo','test','--offline','--locked','-p','postfiat-types','--features','keyed-ledger','--test','review559_controls','--','--nocapture']]\nif a.full:\n    commands += [['cargo','test','--offline','--locked','-p','postfiat-types','--features','keyed-ledger','--test','keyed_ledger','--','--nocapture'],['cargo','test','--offline','--locked','-p','postfiat-types','--features','keyed-ledger','--lib','keyed_ledger::tracked::tests','--','--nocapture']]\nenv=os.environ.copy();env['PROPTEST_RNG_SEED']='5592026';results=[]\nfor i,cmd in enumerate(commands):\n    result=subprocess.run(cmd,cwd=source,env=env,capture_output=True)\n    (out/f'{i}.stdout').write_bytes(result.stdout);(out/f'{i}.stderr').write_bytes(result.stderr)\n    rec=dict(argv=cmd,exitCode=result.returncode,stdoutSha256=hashlib.sha256(result.stdout).hexdigest(),stderrSha256=hashlib.sha256(result.stderr).hexdigest());results.append(rec)\n    print(json.dumps(rec));sys.stdout.buffer.write(result.stdout);sys.stdout.flush()\n    if result.returncode:sys.stderr.buffer.write(result.stderr);sys.exit(result.returncode)\n(out/'result.json').write_text(json.dumps({'sourceFilesVerified':54,'head':packet['head'],'results':results,'platform':platform.system(),'linuxEngineReplay':'see embedded workflow and engine_controls.rs; Linux CI result recorded separately'},indent=2)+'\\n')\nprint('PASS: 54 pinned source hashes, embedded file hashes, and downloaded original native controls')\n",
      "sha256": "2b9101b6313ca50f8c6f86328475056ac4eff697beb46426b889944e9cd98e31"
    },
    "linux-review.yml": {
      "content": "name: Paid PR559 isolated storage review\non:\n  push:\n    branches: [review/pr559-evidence-20261206]\npermissions:\n  contents: read\njobs:\n  native-storage-controls:\n    runs-on: ubuntu-24.04\n    timeout-minutes: 20\n    env:\n      CARGO_PROFILE_TEST_DEBUG: 0\n      CARGO_PROFILE_DEV_DEBUG: 0\n      PROPTEST_RNG_SEED: 5592026\n    steps:\n      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683\n        with:\n          persist-credentials: false\n      - name: Pin upstream source and toolchain\n        run: |\n          git init source\n          git -C source remote add origin https://github.com/postfiatorg/postfiatl1v2.git\n          git -C source fetch --depth=1 origin 93a757c008c1712fe235a2dbeed64487760f49ea\n          git -C source checkout --detach FETCH_HEAD\n          test \"$(git -C source rev-parse HEAD)\" = 93a757c008c1712fe235a2dbeed64487760f49ea\n          rustup toolchain install 1.95.0 --profile minimal\n          cp source/rust-toolchain.toml rust-toolchain.toml\n      - name: Unchanged projection tests\n        run: cargo test --locked --manifest-path source/Cargo.toml -p postfiat-types --features keyed-ledger --test keyed_ledger -- --nocapture\n      - name: Independent mutation controls\n        run: |\n          cp original_controls.rs source/crates/types/tests/review559_controls.rs\n          cargo test --locked --manifest-path source/Cargo.toml -p postfiat-types --features keyed-ledger --test review559_controls -- --nocapture\n      - name: Native engine commit and replay controls\n        run: cargo test --manifest-path harness/Cargo.toml -- --nocapture\n",
      "sha256": "17115a457aa4d0d842df7bd5a4743fc0f63ccefa76808df528a873e78526e6d4"
    },
    "harness/Cargo.toml": {
      "content": "[package]\nname = \"review559-engine-controls\"\nversion = \"0.1.0\"\nedition = \"2021\"\n[workspace]\n[lib]\npath = \"../engine_controls.rs\"\n[dependencies]\npostfiat-types = {path = \"../source/crates/types\", features = [\"keyed-ledger\"]}\npostfiat-state-engine = {path = \"../source/crates/state_engine\"}\npostfiat-crypto-provider = {path = \"../source/crates/crypto_provider\"}\nserde_json = \"=1.0.150\"\ntempfile = \"=3.27.0\"\n",
      "sha256": "525ecf5daec2820598d93477b80bcce2dbc5ecd6e0db894f58dac6b76315ea0a"
    },
    "harness/Cargo.lock": {
      "content": "# This file is automatically @generated by Cargo.\n# It is not intended for manual editing.\nversion = 4\n\n[[package]]\nname = \"archery\"\nversion = \"1.2.3\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"33ca55ee147b1926dbea904f50fe4902494e97bc742205abbbf10c709e43815f\"\n\n[[package]]\nname = \"base64\"\nversion = \"0.22.1\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"72b3254f16251a8381aa12e40e3c4d2f0199f8c6508fbecb9d91f575e0fbb8c6\"\n\n[[package]]\nname = \"bitflags\"\nversion = \"1.3.2\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"bef38d45163c2f1dde094a7dfd33ccf595c92905c8f8f4fdc18d06fb1037718a\"\n\n[[package]]\nname = \"bitflags\"\nversion = \"2.13.2\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"3ded4057c258ba199e2d26386d3af3780957ecaee6c4ef4041c6b4b8b97c0b06\"\n\n[[package]]\nname = \"block-buffer\"\nversion = \"0.10.4\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"3078c7629b62d3f0439517fa394996acacc5cbc91c5a20d8c658e77abd503a71\"\ndependencies = [\n \"generic-array\",\n]\n\n[[package]]\nname = \"block-buffer\"\nversion = \"0.12.1\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"d2f6c7dbe95a6ed67ad9f18e57daf93a2f034c524b99fd2b76d18fdfeb6660aa\"\ndependencies = [\n \"hybrid-array\",\n]\n\n[[package]]\nname = \"bs58\"\nversion = \"0.5.1\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"bf88ba1141d185c399bee5288d850d63b8369520c1eafc32a0430b5b6c287bf4\"\ndependencies = [\n \"tinyvec\",\n]\n\n[[package]]\nname = \"bytemuck\"\nversion = \"1.25.2\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"95832e849adfb21180ccb6826a99da14e5d266ae5c2e668e1602cf234f153797\"\n\n[[package]]\nname = \"cfg-if\"\nversion = \"1.0.5\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"4e7648175b45a9a48536d676f68d918270699102aa8dab5496df06904c914600\"\n\n[[package]]\nname = \"const-oid\"\nversion = \"0.10.3\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"be95d4a884358a21a199689323c29e9256b4a1b315e22f183d155422041d3a9a\"\n\n[[package]]\nname = \"cpufeatures\"\nversion = \"0.2.17\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"59ed5838eebb26a2bb2e58f6d5b5316989ae9d08bab10e0e6d103e656d1b0280\"\ndependencies = [\n \"libc\",\n]\n\n[[package]]\nname = \"cpufeatures\"\nversion = \"0.3.1\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"5ca28b0ae3115b884660db4118d803791fd6756b6e88f39c0f3f7859060d7566\"\ndependencies = [\n \"libc\",\n]\n\n[[package]]\nname = \"crossbeam-deque\"\nversion = \"0.8.8\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"622f3fc73690be383c7214310406f28a90e6edeadc3cea882f9d71e495b9711a\"\ndependencies = [\n \"crossbeam-epoch\",\n \"crossbeam-utils\",\n]\n\n[[package]]\nname = \"crossbeam-epoch\"\nversion = \"0.9.21\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"dc74980687109a3b14c72fd458107bf0baa1da1a1a805e178d15501ba9b86d9d\"\ndependencies = [\n \"crossbeam-utils\",\n]\n\n[[package]]\nname = \"crossbeam-utils\"\nversion = \"0.8.23\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"a31eee39dddec8330830986fcd7625edb5a24ec90ea038215273bbc3adb08ac6\"\n\n[[package]]\nname = \"crypto-common\"\nversion = \"0.1.7\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"78c8292055d1c1df0cce5d180393dc8cce0abec0a7102adb6c7b1eef6016d60a\"\ndependencies = [\n \"generic-array\",\n \"typenum\",\n]\n\n[[package]]\nname = \"crypto-common\"\nversion = \"0.2.2\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"ce6e4c961d6cd6c9a86db418387425e8bdeaf05b3c8bc1411e6dca4c252f1453\"\ndependencies = [\n \"hybrid-array\",\n]\n\n[[package]]\nname = \"digest\"\nversion = \"0.10.7\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"9ed9a281f7bc9b7576e61468ba615a66a5c8cfdff42420a70aa82701a3b1e292\"\ndependencies = [\n \"block-buffer 0.10.4\",\n \"crypto-common 0.1.7\",\n \"subtle\",\n]\n\n[[package]]\nname = \"digest\"\nversion = \"0.11.3\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"f1dd6dbb5841937940781866fa1281a1ff7bd3bf827091440879f9994983d5c2\"\ndependencies = [\n \"block-buffer 0.12.1\",\n \"const-oid\",\n \"crypto-common 0.2.2\",\n]\n\n[[package]]\nname = \"either\"\nversion = \"1.19.0\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"0e9c71c2167ca323c882b99918929403426e2373ea17242ff5653e0d5e1058be\"\n\n[[package]]\nname = \"equivalent\"\nversion = \"1.0.3\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"00d174d5400e5e8fd687ad1049e2f578285fa914201b1af7e8b112a4546bd826\"\n\n[[package]]\nname = \"errno\"\nversion = \"0.3.15\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"e35d6e78f4cebb90e51d543db8fe41528851d6deeef6ef21ebd4bfdc1e784776\"\ndependencies = [\n \"libc\",\n \"windows-sys\",\n]\n\n[[package]]\nname = \"fastrand\"\nversion = \"2.5.0\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"da7c62ceae207dd37ea5b845da6a0696c799f85e97da1ab5b7910be3c1c80223\"\n\n[[package]]\nname = \"fips204\"\nversion = \"0.4.6\"\ndependencies = [\n \"rand_core 0.6.4\",\n \"sha2\",\n \"sha3 0.10.9\",\n \"zeroize\",\n]\n\n[[package]]\nname = \"futures-core\"\nversion = \"0.3.34\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"92d699e522242e69e3003b94ecc1f960f3a5e015aa7c5d7486e65ad01dd94f5e\"\n\n[[package]]\nname = \"futures-task\"\nversion = \"0.3.34\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"cd417de3d1d015fc3bfd2b1ea46dfc7bab72ef86f1cc7cc9c78e728b34a6d1fd\"\n\n[[package]]\nname = \"futures-util\"\nversion = \"0.3.34\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"0d50a92467f8ba5dd6e3ee5d4bd04d73ab2e4e1c44474a0674821dfce14b79bc\"\ndependencies = [\n \"futures-core\",\n \"futures-task\",\n \"pin-project-lite\",\n \"slab\",\n]\n\n[[package]]\nname = \"generic-array\"\nversion = \"0.14.7\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"85649ca51fd72272d7821adaf274ad91c288277713d9c18820d8499a7ff69e9a\"\ndependencies = [\n \"typenum\",\n \"version_check\",\n]\n\n[[package]]\nname = \"getrandom\"\nversion = \"0.2.17\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"ff2abc00be7fca6ebc474524697ae276ad847ad0a6b3faa4bcb027e9a4614ad0\"\ndependencies = [\n \"cfg-if\",\n \"libc\",\n \"wasi\",\n]\n\n[[package]]\nname = \"getrandom\"\nversion = \"0.4.3\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"300e883d756b2e4ec94e02791f39b04b522276138852cfc41d9fb7e904106099\"\ndependencies = [\n \"cfg-if\",\n \"libc\",\n \"r-efi\",\n]\n\n[[package]]\nname = \"half\"\nversion = \"1.8.3\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"1b43ede17f21864e81be2fa654110bf1e793774238d86ef8555c37e6519c0403\"\n\n[[package]]\nname = \"hex\"\nversion = \"0.4.3\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"7f24254aa9a54b5c858eaee2f5bccdb46aaf0e486a595ed5fd8f86ba55232a70\"\n\n[[package]]\nname = \"hmac\"\nversion = \"0.12.1\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"6c49c37c09c17a53d937dfbb742eb3a961d65a994e6bcdcf37e7399d0cc8ab5e\"\ndependencies = [\n \"digest 0.10.7\",\n]\n\n[[package]]\nname = \"hybrid-array\"\nversion = \"0.4.15\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"27f864f10dfb56725ce5ce5472bc52252c8f93a4ab86327122cebf62c5f59a17\"\ndependencies = [\n \"typenum\",\n]\n\n[[package]]\nname = \"imbl\"\nversion = \"7.0.2\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"46bad832b9b463ed9398b8506488cc2e3b897a9d44f13af115f382aac71f4fec\"\ndependencies = [\n \"archery\",\n \"equivalent\",\n \"imbl-sized-chunks\",\n \"rand_core 0.9.5\",\n \"rand_xoshiro\",\n \"version_check\",\n \"wide\",\n]\n\n[[package]]\nname = \"imbl-sized-chunks\"\nversion = \"0.2.0\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"2a0813be332553f857953298749fa19549e8b61b80589757c29b4e2a804fa9c6\"\n\n[[package]]\nname = \"io-uring\"\nversion = \"0.6.4\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"595a0399f411a508feb2ec1e970a4a30c249351e30208960d58298de8660b0e5\"\ndependencies = [\n \"bitflags 1.3.2\",\n \"libc\",\n]\n\n[[package]]\nname = \"itoa\"\nversion = \"1.0.19\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"3bd1574e617a9a6c1f8f8181bd7e841e1f20e4277607ef28945765188d6284d4\"\n\n[[package]]\nname = \"keccak\"\nversion = \"0.1.6\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"cb26cec98cce3a3d96cbb7bced3c4b16e3d13f27ec56dbd62cbc8f39cfb9d653\"\ndependencies = [\n \"cpufeatures 0.2.17\",\n]\n\n[[package]]\nname = \"keccak\"\nversion = \"0.2.2\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"d8f198d1db720e4940b5a493201d199d9f24f568f8f746bd13706243a2f71598\"\ndependencies = [\n \"cfg-if\",\n \"cpufeatures 0.3.1\",\n]\n\n[[package]]\nname = \"libc\"\nversion = \"0.2.191\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"65cd87c9a6d60536580b316ad985726104730a5151c99845f2490428ef91240a\"\n\n[[package]]\nname = \"linux-raw-sys\"\nversion = \"0.12.1\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"32a66949e030da00e8c7d4434b251670a91556f4144941d37452769c25d58a53\"\n\n[[package]]\nname = \"memchr\"\nversion = \"2.8.4\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"4566d79b1fa17cb1520b5ec00f8d8865b2121b8e2e27a6ebbac504f45d86eb36\"\n\n[[package]]\nname = \"mio\"\nversion = \"1.2.5\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"20521a903f02b0a573cd6840e9d0a5a0cc043d361fe924092cd70f8556cc9c4a\"\ndependencies = [\n \"libc\",\n \"wasi\",\n \"windows-sys\",\n]\n\n[[package]]\nname = \"once_cell\"\nversion = \"1.21.4\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"9f7c3e4beb33f85d45ae3e3a1792185706c8e16d043238c593331cc7cd313b50\"\n\n[[package]]\nname = \"pin-project-lite\"\nversion = \"0.2.19\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"f120c8d5021b34abd2f2ffd7ee96687cbcd6c54a3e68d86b6169f4a5cd480ffe\"\n\n[[package]]\nname = \"postfiat-crypto-provider\"\nversion = \"0.1.0\"\ndependencies = [\n \"fips204\",\n \"sha3 0.11.0\",\n \"zeroize\",\n]\n\n[[package]]\nname = \"postfiat-state-engine\"\nversion = \"0.1.0\"\ndependencies = [\n \"futures-util\",\n \"hex\",\n \"hmac\",\n \"libc\",\n \"rayon\",\n \"rustix\",\n \"sha2\",\n \"sha3 0.10.9\",\n \"tempfile\",\n \"tokio-uring\",\n]\n\n[[package]]\nname = \"postfiat-types\"\nversion = \"0.1.0\"\ndependencies = [\n \"base64\",\n \"imbl\",\n \"postfiat-crypto-provider\",\n \"serde\",\n \"serde_cbor\",\n \"serde_json\",\n \"sha2\",\n \"sha3 0.11.0\",\n \"solana-epoch-schedule\",\n]\n\n[[package]]\nname = \"proc-macro2\"\nversion = \"1.0.107\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"985e7ec9bb745e6ce6535b544d84d6cd6f7ad8bd711c398938ae983b91a766d9\"\ndependencies = [\n \"unicode-ident\",\n]\n\n[[package]]\nname = \"quote\"\nversion = \"1.0.47\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"1fbf4db142a473a8d80c26bbf18454ed458bf8d26c8219c331daecfdbd079001\"\ndependencies = [\n \"proc-macro2\",\n]\n\n[[package]]\nname = \"r-efi\"\nversion = \"6.0.0\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"f8dcc9c7d52a811697d2151c701e0d08956f92b0e24136cf4cf27b57a6a0d9bf\"\n\n[[package]]\nname = \"rand_core\"\nversion = \"0.6.4\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"ec0be4795e2f6a28069bec0b5ff3e2ac9bafc99e6a9a7dc3547996c5c816922c\"\ndependencies = [\n \"getrandom 0.2.17\",\n]\n\n[[package]]\nname = \"rand_core\"\nversion = \"0.9.5\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"76afc826de14238e6e8c374ddcc1fa19e374fd8dd986b0d2af0d02377261d83c\"\n\n[[package]]\nname = \"rand_xoshiro\"\nversion = \"0.7.0\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"f703f4665700daf5512dcca5f43afa6af89f09db47fb56be587f80636bda2d41\"\ndependencies = [\n \"rand_core 0.9.5\",\n]\n\n[[package]]\nname = \"rayon\"\nversion = \"1.12.0\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"fb39b166781f92d482534ef4b4b1b2568f42613b53e5b6c160e24cfbfa30926d\"\ndependencies = [\n \"either\",\n \"rayon-core\",\n]\n\n[[package]]\nname = \"rayon-core\"\nversion = \"1.13.0\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"22e18b0f0062d30d4230b2e85ff77fdfe4326feb054b9783a3460d8435c8ab91\"\ndependencies = [\n \"crossbeam-deque\",\n \"crossbeam-utils\",\n]\n\n[[package]]\nname = \"review559-engine-controls\"\nversion = \"0.1.0\"\ndependencies = [\n \"postfiat-crypto-provider\",\n \"postfiat-state-engine\",\n \"postfiat-types\",\n \"serde_json\",\n \"tempfile\",\n]\n\n[[package]]\nname = \"rustix\"\nversion = \"1.1.6\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"e5e76742e5294153d4dde1207dbec5bdd81eef6fabdc0d2118babadabfd858aa\"\ndependencies = [\n \"bitflags 2.13.2\",\n \"errno\",\n \"libc\",\n \"linux-raw-sys\",\n \"windows-sys\",\n]\n\n[[package]]\nname = \"safe_arch\"\nversion = \"0.7.4\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"96b02de82ddbe1b636e6170c21be622223aea188ef2e139be0a5b219ec215323\"\ndependencies = [\n \"bytemuck\",\n]\n\n[[package]]\nname = \"serde\"\nversion = \"1.0.229\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"4148590afebada386688f18773da617792bf2ef03ffc1e4cbd2b1d45b023e0ba\"\ndependencies = [\n \"serde_core\",\n \"serde_derive\",\n]\n\n[[package]]\nname = \"serde_cbor\"\nversion = \"0.11.2\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"2bef2ebfde456fb76bbcf9f59315333decc4fda0b2b44b420243c11e0f5ec1f5\"\ndependencies = [\n \"half\",\n \"serde\",\n]\n\n[[package]]\nname = \"serde_core\"\nversion = \"1.0.229\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"67dca2c9c51e58a4791a4b1ed58308b39c64224d349a935ab5039aa360942a48\"\ndependencies = [\n \"serde_derive\",\n]\n\n[[package]]\nname = \"serde_derive\"\nversion = \"1.0.229\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"e7a5d71263a5a7d47b41f6b3f06ba276f10cc18b0931f1799f710578e2309348\"\ndependencies = [\n \"proc-macro2\",\n \"quote\",\n \"syn 3.0.10\",\n]\n\n[[package]]\nname = \"serde_json\"\nversion = \"1.0.150\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"e8014e44b4736ed0538adeecded0fce2a272f22dc9578a7eb6b2d9993c74cfb9\"\ndependencies = [\n \"itoa\",\n \"memchr\",\n \"serde\",\n \"serde_core\",\n \"zmij\",\n]\n\n[[package]]\nname = \"sha2\"\nversion = \"0.10.9\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"a7507d819769d01a365ab707794a4084392c824f54a7a6a7862f8c3d0892b283\"\ndependencies = [\n \"cfg-if\",\n \"cpufeatures 0.2.17\",\n \"digest 0.10.7\",\n]\n\n[[package]]\nname = \"sha3\"\nversion = \"0.10.9\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"77fd7028345d415a4034cf8777cd4f8ab1851274233b45f84e3d955502d93874\"\ndependencies = [\n \"digest 0.10.7\",\n \"keccak 0.1.6\",\n]\n\n[[package]]\nname = \"sha3\"\nversion = \"0.11.0\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"be176f1a57ce4e3d31c1a166222d9768de5954f811601fb7ca06fc8203905ce1\"\ndependencies = [\n \"digest 0.11.3\",\n \"keccak 0.2.2\",\n]\n\n[[package]]\nname = \"slab\"\nversion = \"0.4.12\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"0c790de23124f9ab44544d7ac05d60440adc586479ce501c1d6d7da3cd8c9cf5\"\n\n[[package]]\nname = \"socket2\"\nversion = \"0.4.10\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"9f7916fc008ca5542385b89a3d3ce689953c143e9304a9bf8beec1de48994c0d\"\ndependencies = [\n \"libc\",\n \"winapi\",\n]\n\n[[package]]\nname = \"socket2\"\nversion = \"0.6.5\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"c3d1e2c7f27f8d4cb10542a02c49005dbd6e93095799d6f3be745fae9f8fedd4\"\ndependencies = [\n \"libc\",\n \"windows-sys\",\n]\n\n[[package]]\nname = \"solana-epoch-schedule\"\nversion = \"3.4.0\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"43ae73018043cff5d3990b3998d846fab2e823c07e3b2f49be602ea584be3d4f\"\ndependencies = [\n \"solana-sdk-macro\",\n]\n\n[[package]]\nname = \"solana-sdk-macro\"\nversion = \"3.0.1\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"8765316242300c48242d84a41614cb3388229ec353ba464f6fe62a733e41806f\"\ndependencies = [\n \"bs58\",\n \"proc-macro2\",\n \"quote\",\n \"syn 2.0.119\",\n]\n\n[[package]]\nname = \"subtle\"\nversion = \"2.6.1\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"13c2bddecc57b384dee18652358fb23172facb8a2c51ccc10d74c157bdea3292\"\n\n[[package]]\nname = \"syn\"\nversion = \"2.0.119\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"872831b642d1a07999a962a351ed35b955ea2cfc8f3862091e2a240a84f17297\"\ndependencies = [\n \"proc-macro2\",\n \"quote\",\n \"unicode-ident\",\n]\n\n[[package]]\nname = \"syn\"\nversion = \"3.0.10\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"4ae9ccbea3a7b0b09443036490c8f34a8b1b760fd345e5c0dae0aac718faea79\"\ndependencies = [\n \"proc-macro2\",\n \"quote\",\n \"unicode-ident\",\n]\n\n[[package]]\nname = \"tempfile\"\nversion = \"3.27.0\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"32497e9a4c7b38532efcdebeef879707aa9f794296a4f0244f6f69e9bc8574bd\"\ndependencies = [\n \"fastrand\",\n \"getrandom 0.4.3\",\n \"once_cell\",\n \"rustix\",\n \"windows-sys\",\n]\n\n[[package]]\nname = \"tinyvec\"\nversion = \"1.13.3\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"fd3ca314f692efd6c868f8408f53fe444634a845f96c028b97d35f6a1f79f0ee\"\n\n[[package]]\nname = \"tokio\"\nversion = \"1.54.1\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"b52fd3255258d26fac7264ab5a76b53c13367136dc011d3d6ad4f8ed070396a3\"\ndependencies = [\n \"libc\",\n \"mio\",\n \"pin-project-lite\",\n \"socket2 0.6.5\",\n \"windows-sys\",\n]\n\n[[package]]\nname = \"tokio-uring\"\nversion = \"0.5.0\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"748482e3e13584a34664a710168ad5068e8cb1d968aa4ffa887e83ca6dd27967\"\ndependencies = [\n \"futures-util\",\n \"io-uring\",\n \"libc\",\n \"slab\",\n \"socket2 0.4.10\",\n \"tokio\",\n]\n\n[[package]]\nname = \"typenum\"\nversion = \"1.20.1\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"b6f5e870be6c3b371b77fe0ee0bafb859fa4964b4404c27de1d380043c4dda20\"\n\n[[package]]\nname = \"unicode-ident\"\nversion = \"1.0.27\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"a2c754d6c33795a1c324727428e5a7dedb5b06195f9890bdbcba760d3e246563\"\n\n[[package]]\nname = \"version_check\"\nversion = \"0.9.5\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"0b928f33d975fc6ad9f86c8f283853ad26bdd5b10b7f1542aa2fa15e2289105a\"\n\n[[package]]\nname = \"wasi\"\nversion = \"0.11.1+wasi-snapshot-preview1\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"ccf3ec651a847eb01de73ccad15eb7d99f80485de043efb2f370cd654f4ea44b\"\n\n[[package]]\nname = \"wide\"\nversion = \"0.7.33\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"0ce5da8ecb62bcd8ec8b7ea19f69a51275e91299be594ea5cc6ef7819e16cd03\"\ndependencies = [\n \"bytemuck\",\n \"safe_arch\",\n]\n\n[[package]]\nname = \"winapi\"\nversion = \"0.3.9\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"5c839a674fcd7a98952e593242ea400abe93992746761e38641405d28b00f419\"\ndependencies = [\n \"winapi-i686-pc-windows-gnu\",\n \"winapi-x86_64-pc-windows-gnu\",\n]\n\n[[package]]\nname = \"winapi-i686-pc-windows-gnu\"\nversion = \"0.4.0\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"ac3b87c63620426dd9b991e5ce0329eff545bccbbb34f3be09ff6fb6ab51b7b6\"\n\n[[package]]\nname = \"winapi-x86_64-pc-windows-gnu\"\nversion = \"0.4.0\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"712e227841d057c1ee1cd2fb22fa7e5a5461ae8e48fa2ca79ec42cfc1931183f\"\n\n[[package]]\nname = \"windows-link\"\nversion = \"0.2.1\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"f0805222e57f7521d6a62e36fa9163bc891acd422f971defe97d64e70d0a4fe5\"\n\n[[package]]\nname = \"windows-sys\"\nversion = \"0.61.2\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"ae137229bcbd6cdf0f7b80a31df61766145077ddf49416a728b02cb3921ff3fc\"\ndependencies = [\n \"windows-link\",\n]\n\n[[package]]\nname = \"zeroize\"\nversion = \"1.9.2\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"85ccff8a4805aba1eaa4cd4afcd49f7557dd2cf5fd79ffc37f8959466effc5aa\"\ndependencies = [\n \"zeroize_derive\",\n]\n\n[[package]]\nname = \"zeroize_derive\"\nversion = \"1.5.0\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"3c50655cbb0fe3fc43170059e702f1ce5e19b84cec58dc87b037a09935c2f328\"\ndependencies = [\n \"proc-macro2\",\n \"quote\",\n \"syn 2.0.119\",\n]\n\n[[package]]\nname = \"zmij\"\nversion = \"1.0.23\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"29666d0abbfad1e3dc4dcf6144730dd3a3ab225bbbdac83319345b1b44ccfc1b\"\n",
      "sha256": "e2cdbd86964fa6fcb596df59b9574284973512143790330235bf6db5f6b15194"
    }
  },
  "localRuns": {
    "compat-base-default": {
      "record": {
        "name": "compat-base-default",
        "argv": [
          "cargo",
          "run",
          "--offline",
          "--locked",
          "-q",
          "-p",
          "postfiat-types",
          "--example",
          "review559_compat",
          "--",
          "<REVIEW_ROOT>/source/crates/types/tests/fixtures/all_ledger_fields.json"
        ],
        "cwd": "base-source",
        "startedAt": "2026-12-06T14:15:17.393021+00:00",
        "finishedAt": "2026-12-06T14:15:43.174246+00:00",
        "exitCode": 0,
        "stdoutSha256": "e7cab3a3f33d5d78478d9d7ab282c6ef41171b4a7fe8bba33eed566fe8e7a995",
        "stderrSha256": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        "environment": {
          "CARGO_TARGET_DIR": "shared build cache; compilation uses pinned source",
          "PROPTEST_RNG_SEED": "5592026"
        }
      },
      "stdout": {
        "content": "all-fields json_bytes=18479 json_sha256=de591c7f3eba5d2c81f1e2273a4e30062e9514799d1229729fe70ef068aec268 cbor_bytes=14281 cbor_sha256=c1e7684d9f11e1faaa8ead49d6e1333947c83b01a09f6a5582e90fca1e984ce2\nempty json_bytes=15 json_sha256=f80c7a28c7780081af8b273543b91fc9a1f29fbe2891e5f67218e4952bd2154a cbor_bytes=11 cbor_sha256=c634b1aafa3e94295246d9d829a277ca870d6a4e392cde71a3defb7ae431d682\n",
        "sha256": "e7cab3a3f33d5d78478d9d7ab282c6ef41171b4a7fe8bba33eed566fe8e7a995",
        "originalRawSha256": "e7cab3a3f33d5d78478d9d7ab282c6ef41171b4a7fe8bba33eed566fe8e7a995",
        "onlyPathRedactions": false
      },
      "stderr": {
        "content": "",
        "sha256": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        "originalRawSha256": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        "onlyPathRedactions": false
      }
    },
    "compat-head-default": {
      "record": {
        "name": "compat-head-default",
        "argv": [
          "cargo",
          "run",
          "--offline",
          "--locked",
          "-q",
          "-p",
          "postfiat-types",
          "--example",
          "review559_compat",
          "--",
          "<REVIEW_ROOT>/source/crates/types/tests/fixtures/all_ledger_fields.json"
        ],
        "cwd": "source",
        "startedAt": "2026-12-06T14:14:41.895389+00:00",
        "finishedAt": "2026-12-06T14:15:09.419540+00:00",
        "exitCode": 0,
        "stdoutSha256": "e7cab3a3f33d5d78478d9d7ab282c6ef41171b4a7fe8bba33eed566fe8e7a995",
        "stderrSha256": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        "environment": {
          "CARGO_TARGET_DIR": "shared build cache; compilation uses pinned source",
          "PROPTEST_RNG_SEED": "5592026"
        }
      },
      "stdout": {
        "content": "all-fields json_bytes=18479 json_sha256=de591c7f3eba5d2c81f1e2273a4e30062e9514799d1229729fe70ef068aec268 cbor_bytes=14281 cbor_sha256=c1e7684d9f11e1faaa8ead49d6e1333947c83b01a09f6a5582e90fca1e984ce2\nempty json_bytes=15 json_sha256=f80c7a28c7780081af8b273543b91fc9a1f29fbe2891e5f67218e4952bd2154a cbor_bytes=11 cbor_sha256=c634b1aafa3e94295246d9d829a277ca870d6a4e392cde71a3defb7ae431d682\n",
        "sha256": "e7cab3a3f33d5d78478d9d7ab282c6ef41171b4a7fe8bba33eed566fe8e7a995",
        "originalRawSha256": "e7cab3a3f33d5d78478d9d7ab282c6ef41171b4a7fe8bba33eed566fe8e7a995",
        "onlyPathRedactions": false
      },
      "stderr": {
        "content": "",
        "sha256": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        "originalRawSha256": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        "onlyPathRedactions": false
      }
    },
    "compat-head-keyed": {
      "record": {
        "name": "compat-head-keyed",
        "argv": [
          "cargo",
          "run",
          "--offline",
          "--locked",
          "-q",
          "-p",
          "postfiat-types",
          "--example",
          "review559_compat",
          "--features",
          "keyed-ledger",
          "--",
          "<REVIEW_ROOT>/source/crates/types/tests/fixtures/all_ledger_fields.json"
        ],
        "cwd": "source",
        "startedAt": "2026-12-06T14:15:09.420509+00:00",
        "finishedAt": "2026-12-06T14:15:17.391971+00:00",
        "exitCode": 0,
        "stdoutSha256": "e7cab3a3f33d5d78478d9d7ab282c6ef41171b4a7fe8bba33eed566fe8e7a995",
        "stderrSha256": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        "environment": {
          "CARGO_TARGET_DIR": "shared build cache; compilation uses pinned source",
          "PROPTEST_RNG_SEED": "5592026"
        }
      },
      "stdout": {
        "content": "all-fields json_bytes=18479 json_sha256=de591c7f3eba5d2c81f1e2273a4e30062e9514799d1229729fe70ef068aec268 cbor_bytes=14281 cbor_sha256=c1e7684d9f11e1faaa8ead49d6e1333947c83b01a09f6a5582e90fca1e984ce2\nempty json_bytes=15 json_sha256=f80c7a28c7780081af8b273543b91fc9a1f29fbe2891e5f67218e4952bd2154a cbor_bytes=11 cbor_sha256=c634b1aafa3e94295246d9d829a277ca870d6a4e392cde71a3defb7ae431d682\n",
        "sha256": "e7cab3a3f33d5d78478d9d7ab282c6ef41171b4a7fe8bba33eed566fe8e7a995",
        "originalRawSha256": "e7cab3a3f33d5d78478d9d7ab282c6ef41171b4a7fe8bba33eed566fe8e7a995",
        "onlyPathRedactions": false
      },
      "stderr": {
        "content": "",
        "sha256": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        "originalRawSha256": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        "onlyPathRedactions": false
      }
    },
    "harness-lock": {
      "record": {
        "name": "harness-lock",
        "argv": [
          "cargo",
          "generate-lockfile",
          "--manifest-path",
          "../harness/Cargo.toml"
        ],
        "cwd": "source",
        "startedAt": "2026-12-06T14:19:02.588329+00:00",
        "finishedAt": "2026-12-06T14:19:04.935515+00:00",
        "exitCode": 0,
        "stdoutSha256": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        "stderrSha256": "892c55af74a0b3336e7cdd7d3ba840808108bdb30c6e52011a7cafb3fa2439b6",
        "environment": {
          "CARGO_TARGET_DIR": "shared build cache; compilation uses pinned source",
          "PROPTEST_RNG_SEED": "5592026"
        }
      },
      "stdout": {
        "content": "",
        "sha256": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        "originalRawSha256": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        "onlyPathRedactions": false
      },
      "stderr": {
        "content": "    Updating crates.io index\n     Locking 92 packages to latest compatible versions\n      Adding generic-array v0.14.7 (available: v0.14.9)\n      Adding serde_json v1.0.150 (available: v1.0.154)\n",
        "sha256": "892c55af74a0b3336e7cdd7d3ba840808108bdb30c6e52011a7cafb3fa2439b6",
        "originalRawSha256": "892c55af74a0b3336e7cdd7d3ba840808108bdb30c6e52011a7cafb3fa2439b6",
        "onlyPathRedactions": false
      }
    },
    "keyed-node-compile-network": {
      "record": {
        "name": "keyed-node-compile-network",
        "argv": [
          "cargo",
          "check",
          "--locked",
          "-p",
          "postfiat-node",
          "--features",
          "keyed-ledger",
          "--lib"
        ],
        "cwd": "source",
        "startedAt": "2026-12-06T14:10:06.224144+00:00",
        "finishedAt": "2026-12-06T14:10:31.504841+00:00",
        "exitCode": 101,
        "stdoutSha256": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        "stderrSha256": "06fe54560387bceb45a4824d53c1b1113effabc41ee457d97f2ba7325fe1b7f6",
        "environment": {
          "CARGO_TARGET_DIR": "shared build cache; compilation uses pinned source",
          "PROPTEST_RNG_SEED": "5592026"
        }
      },
      "stdout": {
        "content": "",
        "sha256": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        "originalRawSha256": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        "onlyPathRedactions": false
      },
      "stderr": {
        "content": " Downloading crates ...\n  Downloaded io-uring v0.6.4\n  Downloaded socket2 v0.4.10\n  Downloaded tokio-uring v0.5.0\n    Blocking waiting for file lock on build directory\n    Checking cfg-if v1.0.5\n    Checking subtle v2.6.1\n    Checking typenum v1.20.1\n    Checking libc v0.2.191\n    Checking serde_core v1.0.229\n    Checking either v1.19.0\n   Compiling generic-array v0.14.7\n    Checking zerocopy v0.8.65\n    Checking zeroize v1.9.2\n    Checking crossbeam-utils v0.8.23\n    Checking once_cell v1.21.4\n    Checking pin-project-lite v0.2.18\n    Checking num-traits v0.2.19\n    Checking tracing-core v0.1.36\n    Checking itertools v0.12.1\n    Checking const-oid v0.9.6\n    Checking memchr v2.8.3\n    Checking crossbeam-epoch v0.9.21\n    Checking tracing v0.1.44\n    Checking getrandom v0.2.17\n    Checking crossbeam-deque v0.8.8\n    Checking cpufeatures v0.2.17\n    Checking rand_core v0.6.4\n    Checking byteorder v1.5.0\n    Checking tap v1.0.1\n    Checking num-integer v0.1.47\n    Checking rayon-core v1.13.0\n    Checking wyz v0.5.1\n    Checking radium v0.7.0\n    Checking funty v2.0.0\n    Checking num-bigint v0.4.8\n    Checking spin v0.9.9\n    Checking arrayvec v0.7.8\n    Checking lazy_static v1.5.1\n    Checking rayon v1.12.0\n    Checking thiserror v1.0.69\n    Checking keccak v0.1.6\n    Checking crypto-common v0.1.7\n    Checking block-buffer v0.10.4\n    Checking itertools v0.14.0\n    Checking bitvec v1.1.1\n    Checking hybrid-array v0.4.15\n    Checking gcd v2.3.0\n    Checking digest v0.10.7\n    Checking cpufeatures v0.3.1\n    Checking serde v1.0.229\n   Compiling num-bigint v0.3.3\n    Checking sha2 v0.10.9\n    Checking sha3 v0.10.9\n    Checking const-oid v0.10.3\n   Compiling serde_json v1.0.154\n    Checking crypto-common v0.2.2\n    Checking block-buffer v0.12.1\n    Checking bytemuck v1.25.2\n    Checking keccak v0.2.2\n    Checking p3-util v0.4.3-succinct\n    Checking zmij v1.0.23\n    Checking constant_time_eq v0.4.2\n    Checking itoa v1.0.19\n    Checking futures-sink v0.3.34\n    Checking futures-core v0.3.34\n    Checking fips204 v0.4.6 (<REVIEW_ROOT>/source/third_party/fips204)\n    Checking futures-channel v0.3.34\n    Checking digest v0.11.3\n    Checking futures-io v0.3.34\n    Checking futures-task v0.3.34\n    Checking slab v0.4.12\n    Checking arrayref v0.3.9\n   Compiling addchain v0.2.2\n    Checking sha3 v0.11.0\n    Checking regex-syntax v0.8.12\n    Checking futures-util v0.3.34\n    Checking p3-maybe-rayon v0.4.3-succinct\n    Checking strength_reduce v0.2.4\n    Checking safe_arch v0.7.4\n    Checking socket2 v0.6.5\n    Checking mio v1.2.5\n    Checking transpose v0.2.3\n    Checking ppv-lite86 v0.2.21\n    Checking postfiat-crypto-provider v0.1.0 (<REVIEW_ROOT>/source/crates/crypto_provider)\n    Checking log v0.4.35\n    Checking rand_core v0.9.5\n    Checking rand_chacha v0.3.1\n   Compiling ff_derive v0.13.1\n    Checking wide v0.7.33\n    Checking rand_xoshiro v0.7.0\n    Checking tokio v1.54.1\n    Checking tracing-log v0.2.0\n    Checking smallvec v1.16.6\n    Checking rand v0.8.8\n    Checking sharded-slab v0.1.7\n    Checking thread_local v1.1.10\n    Checking hex v0.4.3\n    Checking regex-automata v0.4.19\n    Checking equivalent v1.0.3\n    Checking nu-ansi-term v0.50.3\n    Checking half v1.8.3\n    Checking archery v1.2.3\n    Checking imbl-sized-chunks v0.2.0\n    Checking p3-field v0.4.3-succinct\n    Checking serde_cbor v0.11.2\n    Checking solana-epoch-schedule v3.4.0\n    Checking crossbeam-channel v0.5.17\n    Checking crossbeam-queue v0.3.14\n    Checking base64 v0.22.1\n    Checking p3-matrix v0.4.3-succinct\n    Checking p3-symmetric v0.4.3-succinct\n    Checking slop-algebra v6.10.0\n    Checking p3-challenger v0.4.3-succinct\n    Checking ff v0.13.1\n    Checking slop-symmetric v6.10.0\n    Checking ansi_term v0.12.1\n    Checking imbl v7.0.2\n    Checking p3-dft v0.4.3-succinct\n    Checking slop-alloc v6.10.0\n    Checking slop-matrix v6.10.0\n    Checking memuse v0.2.2\n    Checking static_assertions v1.1.0\n    Checking p3-mds v0.4.3-succinct\n    Checking p3-commit v0.4.3-succinct\n    Checking slop-challenger v6.10.0\n    Checking crossbeam v0.8.5\n    Checking slop-tensor v6.10.0\n    Checking pin-project v1.1.13\n    Checking inout v0.1.4\n    Checking slop-commit v6.10.0\n    Checking p3-poseidon2 v0.4.3-succinct\n    Checking num_cpus v1.17.0\n    Checking group v0.13.0\n    Checking cipher v0.4.4\n    Checking matchers v0.2.0\n    Checking p3-merkle-tree v0.4.3-succinct\n    Checking p3-interpolation v0.4.3-succinct\n    Checking slop-multilinear v6.10.0\n    Checking slop-poseidon2 v6.10.0\n    Checking futures-executor v0.3.34\n    Checking p3-bn254-fr v0.4.3-succinct\n    Checking tracing-subscriber v0.3.23\n    Checking p3-koala-bear v0.4.3-succinct\n    Checking p3-baby-bear v0.4.3-succinct\n    Checking slop-primitives v6.10.0\n    Checking futures v0.3.34\n    Checking p3-fri v0.4.3-succinct\n    Checking slop-dft v6.10.0\n    Checking blake2b_simd v1.0.4\n    Checking slop-koala-bear v6.10.0\n    Checking slop-baby-bear v6.10.0\n    Checking universal-hash v0.5.1\n    Checking postfiat-types v0.1.0 (<REVIEW_ROOT>/source/crates/types)\n    Checking opaque-debug v0.3.1\n   Compiling crunchy v0.2.4\n    Checking p3-air v0.4.3-succinct\n    Checking ahash v0.8.12\n    Checking slop-sumcheck v6.10.0\n    Checking slop-futures v6.10.0\n    Checking adler2 v2.0.1\n    Checking slop-fri v6.10.0\n    Checking simd-adler32 v0.3.10\n    Checking allocator-api2 v0.2.21\n    Checking p3-uni-stark v0.4.3-succinct\n    Checking blake3 v1.8.7\n    Checking pasta_curves v0.5.1\n    Checking miniz_oxide v0.9.1\n    Checking bincode v1.3.3\n    Checking aead v0.5.2\n    Checking hashbrown v0.14.5\n    Checking gimli v0.34.0\n    Checking elf v0.7.4\n    Checking tracing-forest v0.1.6\n    Checking struct-reflection v0.1.0\n    Checking slop-uni-stark v6.10.0\n    Checking strum v0.27.2\n    Checking slop-air v6.10.0\n    Checking rayon-scan v0.1.1\n    Checking slop-utils v6.10.0\n    Checking hmac v0.12.1\n    Checking object v0.40.0\n   Compiling indexmap v1.9.3\n    Checking thousands v0.2.0\n    Checking deepsize2 v0.1.0\n    Checking rustc-demangle v0.1.28\n    Checking gen_ops v0.4.0\n    Checking aes v0.8.4\n   Compiling ring v0.17.14\n    Checking range-set-blaze v0.1.16\n    Checking slop-maybe-rayon v6.10.0\n   Compiling curve25519-dalek v4.1.3\n    Checking der v0.7.10\n   Compiling libm v0.2.16\n    Checking hashbrown v0.12.3\n    Checking polyval v0.6.2\n    Checking poly1305 v0.8.0\n    Checking chacha20 v0.9.1\n    Checking slop-bn254 v6.10.0\n    Checking bls12_381 v0.8.0\n    Checking maybe-rayon v0.1.1\n    Checking slop-merkle-tree v6.10.0\n    Checking sp1-primitives v6.10.0\n    Checking signature v2.2.0\n    Checking base16ct v0.2.0\n   Compiling io-uring v0.6.4\n   Compiling crc32fast v1.5.5\n    Checking halo2_legacy_pdqsort v0.1.0\n    Checking rustc-hex v2.1.0\n    Checking substrate-bn-succinct-rs v0.6.1\n    Checking slop-basefold v6.10.0\n    Checking halo2_proofs v0.3.2 (<REVIEW_ROOT>/source/third_party/halo2_proofs)\n    Checking addr2line v0.27.1\n    Checking slop-basefold-prover v6.10.0\n    Checking sec1 v0.7.3\n    Checking thiserror v2.0.21\n    Checking jubjub v0.10.0\n    Checking slop-stacked v6.10.0\n    Checking chacha20poly1305 v0.10.1\n    Checking ghash v0.5.1\n    Checking halo2_poseidon v0.1.0\n    Checking sinsemilla v0.1.0\n    Checking slop-jagged v6.10.0\n    Checking uint v0.9.5\n    Checking zcash_spec v0.2.1\n    Checking cbc v0.1.2\n    Checking ctr v0.9.2\n    Checking crypto-bigint v0.5.5\n    Checking errno v0.3.15\n    Checking bitflags v1.3.2\n    Checking untrusted v0.9.0\n    Checking bitflags v2.13.2\n    Checking bech32 v0.11.1\n   Compiling redb v4.2.0\n    Checking rustix v1.1.6\n    Checking slop-whir v6.10.0\n    Checking zip32 v0.2.1\n    Checking aes-gcm v0.10.3\n    Checking fpe v0.6.1\nerror[E0425]: cannot find value `MAP_POPULATE` in crate `libc`\n    --> <CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/io-uring-0.6.4/src/util.rs:26:42\n     |\n  26 |                 libc::MAP_SHARED | libc::MAP_POPULATE,\n     |                                          ^^^^^^^^^^^^\n     |\n    ::: <CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/libc-0.2.191/src/unix/bsd/apple/mod.rs:2384:1\n     |\n2384 | pub const MAP_PRIVATE: c_int = 0x0002;\n     | ---------------------------- similarly named constant `MAP_PRIVATE` defined here\n     |\nhelp: a constant with a similar name exists\n     |\n  26 -                 libc::MAP_SHARED | libc::MAP_POPULATE,\n  26 +                 libc::MAP_SHARED | libc::MAP_PRIVATE,\n     |\n\nerror[E0425]: cannot find value `MADV_DONTFORK` in crate `libc`\n    --> <CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/io-uring-0.6.4/src/util.rs:42:74\n     |\n  42 |         match unsafe { libc::madvise(self.addr.as_ptr(), self.len, libc::MADV_DONTFORK) } {\n     |                                                                          ^^^^^^^^^^^^^\n     |\n    ::: <CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/libc-0.2.191/src/unix/bsd/apple/mod.rs:2790:1\n     |\n2790 | pub const MADV_DONTNEED: c_int = 4;\n     | ------------------------------ similarly named constant `MADV_DONTNEED` defined here\n     |\nhelp: a constant with a similar name exists\n     |\n  42 -         match unsafe { libc::madvise(self.addr.as_ptr(), self.len, libc::MADV_DONTFORK) } {\n  42 +         match unsafe { libc::madvise(self.addr.as_ptr(), self.len, libc::MADV_DONTNEED) } {\n     |\n\nerror[E0425]: cannot find type `cpu_set_t` in crate `libc`\n   --> <CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/io-uring-0.6.4/src/submit.rs:402:53\n    |\n402 |     pub fn register_iowq_aff(&self, cpu_set: &libc::cpu_set_t) -> io::Result<()> {\n    |                                                     ^^^^^^^^^ not found in `libc`\n\nerror[E0425]: cannot find type `cpu_set_t` in crate `libc`\n   --> <CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/io-uring-0.6.4/src/submit.rs:407:34\n    |\n407 |             mem::size_of::<libc::cpu_set_t>() as u32,\n    |                                  ^^^^^^^^^ not found in `libc`\n\nerror[E0425]: cannot find value `SYS_io_uring_register` in crate `libc`\n  --> <CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/io-uring-0.6.4/src/sys/mod.rs:49:40\n   |\n49 | const SYSCALL_REGISTER: c_long = libc::SYS_io_uring_register;\n   |                                        ^^^^^^^^^^^^^^^^^^^^^ not found in `libc`\n\nerror[E0425]: cannot find value `SYS_io_uring_setup` in crate `libc`\n  --> <CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/io-uring-0.6.4/src/sys/mod.rs:55:37\n   |\n55 | const SYSCALL_SETUP: c_long = libc::SYS_io_uring_setup;\n   |                                     ^^^^^^^^^^^^^^^^^^ not found in `libc`\n\nerror[E0425]: cannot find value `SYS_io_uring_enter` in crate `libc`\n  --> <CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/io-uring-0.6.4/src/sys/mod.rs:61:37\n   |\n61 | const SYSCALL_ENTER: c_long = libc::SYS_io_uring_enter;\n   |                                     ^^^^^^^^^^^^^^^^^^ not found in `libc`\n\n    Checking sp1-hypercube v6.10.0\n    Checking elliptic-curve v0.13.8\n    Checking reddsa v0.5.1\nerror[E0308]: mismatched types\n   --> <CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/io-uring-0.6.4/src/opcode.rs:763:19\n    |\n763 |         sqe.len = mode;\n    |         -------   ^^^^ expected `u32`, found `u16`\n    |         |\n    |         expected due to the type of this binding\n\nerror[E0308]: mismatched types\n    --> <CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/io-uring-0.6.4/src/opcode.rs:1376:19\n     |\n1376 |         sqe.len = mode;\n     |         -------   ^^^^ expected `u32`, found `u16`\n     |         |\n     |         expected due to the type of this binding\n\nerror[E0308]: mismatched types\n   --> <CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/io-uring-0.6.4/src/sys/mod.rs:71:9\n    |\n 70 |     to_result(syscall(\n    |               ------- arguments to this function are incorrect\n 71 |         SYSCALL_REGISTER,\n    |         ^^^^^^^^^^^^^^^^ expected `i32`, found `i64`\n    |\nnote: function defined here\n   --> <CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/libc-0.2.191/src/unix/bsd/mod.rs:917:20\n    |\n917 |             pub fn syscall(num: c_int, ...) -> c_int;\n    |                    ^^^^^^^\nhelp: you can convert an `i64` to an `i32` and panic if the converted value doesn't fit\n    |\n 71 |         SYSCALL_REGISTER.try_into().unwrap(),\n    |                         ++++++++++++++++++++\n\nerror[E0308]: mismatched types\n   --> <CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/io-uring-0.6.4/src/sys/mod.rs:97:23\n    |\n 97 |     to_result(syscall(SYSCALL_SETUP, entries as c_long, p as c_long) as _)\n    |               ------- ^^^^^^^^^^^^^ expected `i32`, found `i64`\n    |               |\n    |               arguments to this function are incorrect\n    |\nnote: function defined here\n   --> <CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/libc-0.2.191/src/unix/bsd/mod.rs:917:20\n    |\n917 |             pub fn syscall(num: c_int, ...) -> c_int;\n    |                    ^^^^^^^\nhelp: you can convert an `i64` to an `i32` and panic if the converted value doesn't fit\n    |\n 97 |     to_result(syscall(SYSCALL_SETUP.try_into().unwrap(), entries as c_long, p as c_long) as _)\n    |                                    ++++++++++++++++++++\n\nerror[E0308]: mismatched types\n   --> <CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/io-uring-0.6.4/src/sys/mod.rs:115:9\n    |\n114 |     to_result(syscall(\n    |               ------- arguments to this function are incorrect\n115 |         SYSCALL_ENTER,\n    |         ^^^^^^^^^^^^^ expected `i32`, found `i64`\n    |\nnote: function defined here\n   --> <CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/libc-0.2.191/src/unix/bsd/mod.rs:917:20\n    |\n917 |             pub fn syscall(num: c_int, ...) -> c_int;\n    |                    ^^^^^^^\nhelp: you can convert an `i64` to an `i32` and panic if the converted value doesn't fit\n    |\n115 |         SYSCALL_ENTER.try_into().unwrap(),\n    |                      ++++++++++++++++++++\n\nSome errors have detailed explanations: E0308, E0425.\nFor more information about an error, try `rustc --explain E0308`.\nerror: could not compile `io-uring` (lib) due to 12 previous errors\nwarning: build failed, waiting for other jobs to finish...\n",
        "sha256": "e8930fc114ddd9da5345855f19162f067cfbf689aee584d9bad4bfa71796cd51",
        "originalRawSha256": "06fe54560387bceb45a4824d53c1b1113effabc41ee457d97f2ba7325fe1b7f6",
        "onlyPathRedactions": true
      }
    },
    "keyed-node-compile": {
      "record": {
        "name": "keyed-node-compile",
        "argv": [
          "cargo",
          "check",
          "--offline",
          "--locked",
          "-p",
          "postfiat-node",
          "--features",
          "keyed-ledger",
          "--lib"
        ],
        "cwd": "source",
        "startedAt": "2026-12-06T14:09:54.395610+00:00",
        "finishedAt": "2026-12-06T14:09:54.748290+00:00",
        "exitCode": 101,
        "stdoutSha256": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        "stderrSha256": "7a6e84f07d5d9934d96879cf4639ff68877bd1f41b37b84e7310bf208f683017",
        "environment": {
          "CARGO_TARGET_DIR": "shared build cache; compilation uses pinned source",
          "PROPTEST_RNG_SEED": "5592026"
        }
      },
      "stdout": {
        "content": "",
        "sha256": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        "originalRawSha256": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        "onlyPathRedactions": false
      },
      "stderr": {
        "content": "error: failed to download `io-uring v0.6.4`\n\nCaused by:\n  attempting to make an HTTP request, but --offline was specified\n",
        "sha256": "7a6e84f07d5d9934d96879cf4639ff68877bd1f41b37b84e7310bf208f683017",
        "originalRawSha256": "7a6e84f07d5d9934d96879cf4639ff68877bd1f41b37b84e7310bf208f683017",
        "onlyPathRedactions": false
      }
    },
    "original-controls": {
      "record": {
        "name": "original-controls",
        "argv": [
          "cargo",
          "test",
          "--offline",
          "--locked",
          "-p",
          "postfiat-types",
          "--features",
          "keyed-ledger",
          "--test",
          "review559_controls",
          "--",
          "--nocapture"
        ],
        "cwd": "source",
        "startedAt": "2026-12-06T14:11:17.060255+00:00",
        "finishedAt": "2026-12-06T14:11:21.027035+00:00",
        "exitCode": 0,
        "stdoutSha256": "400fb834b99cf4f0392fe632f5ecef33725db1788d5c03a24db1adc4f8e10c85",
        "stderrSha256": "a357fc02cbc0ed24808f8faacfe2e20136b61d021c2e062c814cff3490c21622",
        "environment": {
          "CARGO_TARGET_DIR": "shared build cache; compilation uses pinned source",
          "PROPTEST_RNG_SEED": "5592026"
        }
      },
      "stdout": {
        "content": "\nrunning 9 tests\ntest negative_control_dropping_one_write_is_detected_by_full_oracle ... ok\ntest golden_keys_preserve_empty_unicode_duplicate_and_zero_identity ... ok\ntest positional_middle_deletion_and_reorder_are_not_identity_keyed ... ok\ntest replacing_every_field_clears_all_55_namespaces_without_phantom_rows ... ok\ntest nested_mutable_option_and_map_values_are_detected ... ok\ntest certificate_and_metadata_changes_have_separate_rows_and_required_pairing ... ok\ntest discarded_and_old_branches_and_cross_namespace_swaps_are_isolated ... ok\n512 deterministic mixed-operation epochs matched full projection\ntest deterministic_mixed_mutations_match_full_projection_after_each_epoch ... ok\n720 permutations match stable Vec sort and row replay\ntest stable_sort_matches_standard_vec_for_all_720_permutations ... ok\n\ntest result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.08s\n\n",
        "sha256": "400fb834b99cf4f0392fe632f5ecef33725db1788d5c03a24db1adc4f8e10c85",
        "originalRawSha256": "400fb834b99cf4f0392fe632f5ecef33725db1788d5c03a24db1adc4f8e10c85",
        "onlyPathRedactions": false
      },
      "stderr": {
        "content": "   Compiling postfiat-types v0.1.0 (<REVIEW_ROOT>/source/crates/types)\n    Finished `test` profile [unoptimized + debuginfo] target(s) in 3.38s\n     Running tests/review559_controls.rs (<CARGO_TARGET_CACHE>/debug/deps/review559_controls-7eed22d122bd1fa2)\n",
        "sha256": "9f78b8a89234fbe3c416838c7dd745dfcadd2b81868e21de78f97974292f6d8b",
        "originalRawSha256": "a357fc02cbc0ed24808f8faacfe2e20136b61d021c2e062c814cff3490c21622",
        "onlyPathRedactions": true
      }
    },
    "source-audit": {
      "record": {
        "name": "source-audit",
        "argv": [
          "python3",
          "../source_audit.py"
        ],
        "cwd": "source",
        "startedAt": "2026-12-06T14:18:20.604323+00:00",
        "finishedAt": "2026-12-06T14:18:20.773253+00:00",
        "exitCode": 0,
        "stdoutSha256": "c6aff28e53407f71e56d2c25b180395f3b947dd8ccc2509d9f780c666c294b9c",
        "stderrSha256": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        "environment": {
          "CARGO_TARGET_DIR": "shared build cache; compilation uses pinned source",
          "PROPTEST_RNG_SEED": "5592026"
        }
      },
      "stdout": {
        "content": "{\n  \"changedFiles\": 54,\n  \"ledgerFields\": 53,\n  \"namespaces\": 55,\n  \"fixtureFieldCoverage\": 53,\n  \"authorCsvBlockRows\": 2259,\n  \"authorCsvIsolatedTotal\": 2090,\n  \"authorCsvMaxDelta\": 99,\n  \"benchmarkRerun\": false,\n  \"archiveRerun\": false\n}\n",
        "sha256": "c6aff28e53407f71e56d2c25b180395f3b947dd8ccc2509d9f780c666c294b9c",
        "originalRawSha256": "c6aff28e53407f71e56d2c25b180395f3b947dd8ccc2509d9f780c666c294b9c",
        "onlyPathRedactions": false
      },
      "stderr": {
        "content": "",
        "sha256": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        "originalRawSha256": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        "onlyPathRedactions": false
      }
    },
    "unchanged-journal-unit": {
      "record": {
        "name": "unchanged-journal-unit",
        "argv": [
          "cargo",
          "test",
          "--offline",
          "--locked",
          "-p",
          "postfiat-types",
          "--features",
          "keyed-ledger",
          "--lib",
          "keyed_ledger::tracked::tests",
          "--",
          "--nocapture"
        ],
        "cwd": "source",
        "startedAt": "2026-12-06T14:09:46.672742+00:00",
        "finishedAt": "2026-12-06T14:10:12.453587+00:00",
        "exitCode": 0,
        "stdoutSha256": "cd5896da103174845bfc4163e8b4d8ffdfa926e79c4b66d6b9562ffa1d526e38",
        "stderrSha256": "23022b64ed1ed06695bce7f3c34bdf5e06b8727625d7e48f715ba2241ce5a234",
        "environment": {
          "CARGO_TARGET_DIR": "shared build cache; compilation uses pinned source",
          "PROPTEST_RNG_SEED": "5592026"
        }
      },
      "stdout": {
        "content": "\nrunning 1 test\ntest keyed_ledger::tracked::tests::scanning_for_a_mutable_row_only_marks_the_result ... ok\n\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 298 filtered out; finished in 0.00s\n\n",
        "sha256": "cd5896da103174845bfc4163e8b4d8ffdfa926e79c4b66d6b9562ffa1d526e38",
        "originalRawSha256": "cd5896da103174845bfc4163e8b4d8ffdfa926e79c4b66d6b9562ffa1d526e38",
        "onlyPathRedactions": false
      },
      "stderr": {
        "content": "   Compiling postfiat-types v0.1.0 (<REVIEW_ROOT>/source/crates/types)\n    Finished `test` profile [unoptimized + debuginfo] target(s) in 25.04s\n     Running unittests src/lib.rs (<CARGO_TARGET_CACHE>/debug/deps/postfiat_types-cbd16d8fb68958e1)\n",
        "sha256": "e8e80d466163e6f8583dce4f877826002c78ee793797051b2d382bb5ec645557",
        "originalRawSha256": "23022b64ed1ed06695bce7f3c34bdf5e06b8727625d7e48f715ba2241ce5a234",
        "onlyPathRedactions": true
      }
    },
    "unchanged-keyed-types": {
      "record": {
        "name": "unchanged-keyed-types",
        "argv": [
          "cargo",
          "test",
          "--offline",
          "--locked",
          "-p",
          "postfiat-types",
          "--features",
          "keyed-ledger",
          "--test",
          "keyed_ledger",
          "--",
          "--nocapture"
        ],
        "cwd": "source",
        "startedAt": "2026-12-06T14:08:38.181928+00:00",
        "finishedAt": "2026-12-06T14:09:04.289037+00:00",
        "exitCode": 0,
        "stdoutSha256": "9e92ce0a77b4981eeae8f3c85bfc57573a291b33610fc5dadc1d7e0dab8dc895",
        "stderrSha256": "c157a49c77132c7b773d2c11a91ebea49bdb97e706cf3c108b6d1b8b8e45d6c5",
        "environment": {
          "CARGO_TARGET_DIR": "shared build cache; compilation uses pinned source",
          "PROPTEST_RNG_SEED": "5592026"
        }
      },
      "stdout": {
        "content": "\nrunning 7 tests\ntest rejects_gaps_unknown_tags_and_noncanonical_values ... ok\ntest replacing_maps_and_committing_an_old_speculative_branch_is_lossless ... ok\ntest certificate_changes_do_not_rewrite_metadata_and_orphans_fail ... ok\ntest all_field_seed_round_trips_individually ... ok\ntest sorted_slots_match_vec_and_an_independent_fold ... ok\ntest preserves_order_duplicates_and_net_changes ... ok\ntest round_trip_every_namespace ... ok\n\ntest result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.49s\n\n",
        "sha256": "9e92ce0a77b4981eeae8f3c85bfc57573a291b33610fc5dadc1d7e0dab8dc895",
        "originalRawSha256": "9e92ce0a77b4981eeae8f3c85bfc57573a291b33610fc5dadc1d7e0dab8dc895",
        "onlyPathRedactions": false
      },
      "stderr": {
        "content": "   Compiling getrandom v0.3.4\n   Compiling rustix v1.1.6\n   Compiling getrandom v0.4.3\n   Compiling getrandom v0.2.17\n   Compiling errno v0.3.15\n   Compiling bitflags v2.13.2\n   Compiling sha3 v0.10.9\n   Compiling num-traits v0.2.19\n   Compiling once_cell v1.21.4\n   Compiling fastrand v2.5.0\n   Compiling rand_core v0.6.4\n   Compiling ppv-lite86 v0.2.21\n   Compiling wait-timeout v0.2.1\n   Compiling quick-error v1.2.3\n   Compiling bit-vec v0.8.0\n   Compiling fnv v1.0.7\n   Compiling unarray v0.1.4\n   Compiling fips204 v0.4.6 (<REVIEW_ROOT>/source/third_party/fips204)\n   Compiling regex-syntax v0.8.12\n   Compiling bit-set v0.8.0\n   Compiling postfiat-crypto-provider v0.1.0 (<REVIEW_ROOT>/source/crates/crypto_provider)\n   Compiling rand_core v0.9.5\n   Compiling rand_xoshiro v0.7.0\n   Compiling rand_chacha v0.9.0\n   Compiling rand v0.9.5\n   Compiling rand_xorshift v0.4.0\n   Compiling imbl v7.0.2\n   Compiling postfiat-types v0.1.0 (<REVIEW_ROOT>/source/crates/types)\n   Compiling tempfile v3.27.0\n   Compiling rusty-fork v0.3.1\n   Compiling proptest v1.11.0\n    Finished `test` profile [unoptimized + debuginfo] target(s) in 23.99s\n     Running tests/keyed_ledger.rs (<CARGO_TARGET_CACHE>/debug/deps/keyed_ledger-a59782a41c98a34c)\nproptest: FileFailurePersistence::SourceParallel set, but failed to find lib.rs or main.rs\nproptest: FileFailurePersistence::SourceParallel set, but failed to find lib.rs or main.rs\nproptest: FileFailurePersistence::SourceParallel set, but failed to find lib.rs or main.rs\n",
        "sha256": "279f56f274248bded2641e3ea197f33036b5336867572034ce2ec69f9d827a67",
        "originalRawSha256": "c157a49c77132c7b773d2c11a91ebea49bdb97e706cf3c108b6d1b8b8e45d6c5",
        "onlyPathRedactions": true
      }
    }
  },
  "compatibility": {
    "sameBytes": true,
    "modes": [
      "base-default",
      "head-default",
      "head-keyed"
    ],
    "stdoutSha256": "e7cab3a3f33d5d78478d9d7ab282c6ef41171b4a7fe8bba33eed566fe8e7a995",
    "scope": "two synthetic fixtures: populated all53fields and empty; JSON/CBOR encoded bytes compared through length and SHA256; not all historical states"
  },
  "linuxCI": {
    "runUrl": "https://github.com/citadelculture/postfiatl1v2/actions/runs/47659601470",
    "jobId": 146113863138,
    "evidenceCommit": "1dec035f21ed295f660b5f26104b6619cfa6ce73",
    "sourceHead": "93a757c008c1712fe235a2dbeed64487760f49ea",
    "steps": [
      {
        "name": "Set up job",
        "status": "completed",
        "conclusion": "success",
        "number": 1
      },
      {
        "name": "Run actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683",
        "status": "completed",
        "conclusion": "success",
        "number": 2
      },
      {
        "name": "Pin upstream source and toolchain",
        "status": "completed",
        "conclusion": "success",
        "number": 3
      },
      {
        "name": "Unchanged projection tests",
        "status": "completed",
        "conclusion": "success",
        "number": 4
      },
      {
        "name": "Independent mutation controls",
        "status": "completed",
        "conclusion": "success",
        "number": 5
      },
      {
        "name": "Native engine commit and replay controls",
        "status": "completed",
        "conclusion": "success",
        "number": 6
      },
      {
        "name": "Post Run actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683",
        "status": "completed",
        "conclusion": "success",
        "number": 12
      },
      {
        "name": "Complete job",
        "status": "completed",
        "conclusion": "success",
        "number": 13
      }
    ],
    "capturedCombinedStdoutStderr": "2026-12-06T14:14:19.9663181Z ##[group]Run cargo test --locked --manifest-path source/Cargo.toml -p postfiat-types --features keyed-ledger --test keyed_ledger -- --nocapture\n2026-12-06T14:14:19.9663999Z \u001b[36;1mcargo test --locked --manifest-path source/Cargo.toml -p postfiat-types --features keyed-ledger --test keyed_ledger -- --nocapture\u001b[0m\n2026-12-06T14:14:19.9693192Z shell: /usr/bin/bash -e {0}\n2026-12-06T14:14:19.9693469Z env:\n2026-12-06T14:14:19.9693682Z   CARGO_PROFILE_TEST_DEBUG: 0\n2026-12-06T14:14:19.9694005Z   CARGO_PROFILE_DEV_DEBUG: 0\n2026-12-06T14:14:19.9694271Z   PROPTEST_RNG_SEED: 5592026\n2026-12-06T14:14:19.9694651Z ##[endgroup]\n2026-12-06T14:14:20.0138101Z info: syncing channel updates for 1.95.0-x86_64-unknown-linux-gnu\n2026-12-06T14:14:20.1233851Z info: latest update on 2026-04-16 for version 1.95.0 (59807616e 2026-04-14)\n2026-12-06T14:14:20.1327959Z info: downloading 2 components\n2026-12-06T14:14:20.8229174Z     Updating crates.io index\n2026-12-06T14:14:21.7570369Z  Downloading crates ...\n2026-12-06T14:14:21.8107640Z   Downloaded block-buffer v0.10.4\n2026-12-06T14:14:21.8114700Z   Downloaded bit-set v0.8.0\n2026-12-06T14:14:21.8153408Z   Downloaded cfg-if v1.0.5\n2026-12-06T14:14:21.8191787Z   Downloaded crypto-common v0.2.2\n2026-12-06T14:14:21.8214355Z   Downloaded block-buffer v0.12.1\n2026-12-06T14:14:21.8230220Z   Downloaded cpufeatures v0.2.17\n2026-12-06T14:14:21.8242295Z   Downloaded archery v1.2.3\n2026-12-06T14:14:21.8252302Z   Downloaded autocfg v1.5.1\n2026-12-06T14:14:21.8262182Z   Downloaded digest v0.10.7\n2026-12-06T14:14:21.8271865Z   Downloaded generic-array v0.14.7\n2026-12-06T14:14:21.8279512Z   Downloaded const-oid v0.10.3\n2026-12-06T14:14:21.8293276Z   Downloaded bitflags v2.13.2\n2026-12-06T14:14:21.8314931Z   Downloaded fastrand v2.5.0\n2026-12-06T14:14:21.8325268Z   Downloaded solana-sdk-macro v3.0.1\n2026-12-06T14:14:21.8328354Z   Downloaded proc-macro2 v1.0.107\n2026-12-06T14:14:21.8345925Z   Downloaded wait-timeout v0.2.1\n2026-12-06T14:14:21.8352587Z   Downloaded rand_xoshiro v0.7.0\n2026-12-06T14:14:21.8361065Z   Downloaded equivalent v1.0.3\n2026-12-06T14:14:21.8365662Z   Downloaded solana-epoch-schedule v3.4.0\n2026-12-06T14:14:21.8386800Z   Downloaded ppv-lite86 v0.2.21\n2026-12-06T14:14:21.8387223Z   Downloaded fnv v1.0.7\n2026-12-06T14:14:21.8387509Z   Downloaded digest v0.11.3\n2026-12-06T14:14:21.8397699Z   Downloaded tempfile v3.27.0\n2026-12-06T14:14:21.8413622Z   Downloaded rusty-fork v0.3.1\n2026-12-06T14:14:21.8420902Z   Downloaded keccak v0.1.6\n2026-12-06T14:14:21.8426391Z   Downloaded rand_xorshift v0.4.0\n2026-12-06T14:14:21.8431416Z   Downloaded imbl-sized-chunks v0.2.0\n2026-12-06T14:14:21.8447731Z   Downloaded version_check v0.9.5\n2026-12-06T14:14:21.8453709Z   Downloaded unarray v0.1.4\n2026-12-06T14:14:21.8461058Z   Downloaded getrandom v0.2.17\n2026-12-06T14:14:21.8475963Z   Downloaded zeroize_derive v1.5.0\n2026-12-06T14:14:21.8484800Z   Downloaded itoa v1.0.19\n2026-12-06T14:14:21.8492715Z   Downloaded unicode-ident v1.0.27\n2026-12-06T14:14:21.8506225Z   Downloaded serde_derive v1.0.229\n2026-12-06T14:14:21.8523425Z   Downloaded zmij v1.0.23\n2026-12-06T14:14:21.8535487Z   Downloaded wide v0.7.33\n2026-12-06T14:14:21.8562308Z   Downloaded serde_core v1.0.229\n2026-12-06T14:14:21.8578229Z   Downloaded typenum v1.20.1\n2026-12-06T14:14:21.8598708Z   Downloaded memchr v2.8.3\n2026-12-06T14:14:21.8622574Z   Downloaded serde v1.0.229\n2026-12-06T14:14:21.8640438Z   Downloaded num-traits v0.2.19\n2026-12-06T14:14:21.8655029Z   Downloaded serde_json v1.0.154\n2026-12-06T14:14:21.8689337Z   Downloaded imbl v7.0.2\n2026-12-06T14:14:21.8721019Z   Downloaded proptest v1.11.0\n2026-12-06T14:14:21.8765226Z   Downloaded safe_arch v0.7.4\n2026-12-06T14:14:21.8784915Z   Downloaded rand v0.9.5\n2026-12-06T14:14:21.8806334Z   Downloaded zerocopy v0.8.65\n2026-12-06T14:14:21.8914327Z   Downloaded syn v2.0.119\n2026-12-06T14:14:21.8966110Z   Downloaded getrandom v0.3.4\n2026-12-06T14:14:21.8982389Z   Downloaded syn v3.0.10\n2026-12-06T14:14:21.9036851Z   Downloaded tinyvec v1.13.3\n2026-12-06T14:14:21.9054995Z   Downloaded hybrid-array v0.4.15\n2026-12-06T14:14:21.9064589Z   Downloaded half v1.8.3\n2026-12-06T14:14:21.9075861Z   Downloaded regex-syntax v0.8.12\n2026-12-06T14:14:21.9118116Z   Downloaded zeroize v1.9.2\n2026-12-06T14:14:21.9127734Z   Downloaded rustix v1.1.6\n2026-12-06T14:14:21.9237686Z   Downloaded sha2 v0.10.9\n2026-12-06T14:14:21.9248917Z   Downloaded rand_core v0.9.5\n2026-12-06T14:14:21.9256829Z   Downloaded rand_core v0.6.4\n2026-12-06T14:14:21.9264536Z   Downloaded rand_chacha v0.9.0\n2026-12-06T14:14:21.9270647Z   Downloaded sha3 v0.11.0\n2026-12-06T14:14:21.9290685Z   Downloaded quote v1.0.47\n2026-12-06T14:14:21.9304442Z   Downloaded keccak v0.2.2\n2026-12-06T14:14:21.9312416Z   Downloaded getrandom v0.4.3\n2026-12-06T14:14:21.9330123Z   Downloaded quick-error v1.2.3\n2026-12-06T14:14:21.9336448Z   Downloaded errno v0.3.15\n2026-12-06T14:14:21.9343206Z   Downloaded serde_cbor v0.11.2\n2026-12-06T14:14:21.9365307Z   Downloaded once_cell v1.21.4\n2026-12-06T14:14:21.9376710Z   Downloaded base64 v0.22.1\n2026-12-06T14:14:21.9396348Z   Downloaded bytemuck v1.25.2\n2026-12-06T14:14:21.9410929Z   Downloaded bit-vec v0.8.0\n2026-12-06T14:14:21.9419737Z   Downloaded crypto-common v0.1.7\n2026-12-06T14:14:21.9424233Z   Downloaded bs58 v0.5.1\n2026-12-06T14:14:21.9435507Z   Downloaded sha3 v0.10.9\n2026-12-06T14:14:21.9462333Z   Downloaded libc v0.2.191\n2026-12-06T14:14:21.9682539Z   Downloaded linux-raw-sys v0.12.1\n2026-12-06T14:14:22.0252953Z    Compiling libc v0.2.191\n2026-12-06T14:14:22.0253345Z    Compiling cfg-if v1.0.5\n2026-12-06T14:14:22.0253737Z    Compiling proc-macro2 v1.0.107\n2026-12-06T14:14:22.0254060Z    Compiling quote v1.0.47\n2026-12-06T14:14:22.0533464Z    Compiling unicode-ident v1.0.27\n2026-12-06T14:14:22.1026052Z    Compiling typenum v1.20.1\n2026-12-06T14:14:22.5146088Z    Compiling version_check v0.9.5\n2026-12-06T14:14:22.5249438Z    Compiling getrandom v0.3.4\n2026-12-06T14:14:22.6623063Z    Compiling hybrid-array v0.4.15\n2026-12-06T14:14:22.6928911Z    Compiling generic-array v0.14.7\n2026-12-06T14:14:23.0182783Z    Compiling serde_core v1.0.229\n2026-12-06T14:14:23.1423967Z    Compiling syn v2.0.119\n2026-12-06T14:14:23.1457950Z    Compiling crypto-common v0.1.7\n2026-12-06T14:14:23.1516805Z    Compiling block-buffer v0.10.4\n2026-12-06T14:14:23.2060053Z    Compiling digest v0.10.7\n2026-12-06T14:14:23.2064120Z    Compiling zerocopy v0.8.65\n2026-12-06T14:14:23.3088006Z    Compiling getrandom v0.4.3\n2026-12-06T14:14:23.3824904Z    Compiling rand_core v0.9.5\n2026-12-06T14:14:23.3903121Z    Compiling rustix v1.1.6\n2026-12-06T14:14:23.4088582Z    Compiling getrandom v0.2.17\n2026-12-06T14:14:23.4912689Z    Compiling syn v3.0.10\n2026-12-06T14:14:23.5792665Z    Compiling crypto-common v0.2.2\n2026-12-06T14:14:24.2762640Z    Compiling block-buffer v0.12.1\n2026-12-06T14:14:24.3472547Z    Compiling keccak v0.1.6\n2026-12-06T14:14:24.4682863Z    Compiling cpufeatures v0.2.17\n2026-12-06T14:14:24.4882382Z    Compiling serde v1.0.229\n2026-12-06T14:14:24.6072703Z    Compiling autocfg v1.5.1\n2026-12-06T14:14:24.8507794Z    Compiling zmij v1.0.23\n2026-12-06T14:14:24.9587360Z    Compiling bytemuck v1.25.2\n2026-12-06T14:14:25.0722933Z    Compiling const-oid v0.10.3\n2026-12-06T14:14:25.1162758Z    Compiling bitflags v2.13.2\n2026-12-06T14:14:25.1680801Z    Compiling linux-raw-sys v0.12.1\n2026-12-06T14:14:25.2413108Z    Compiling digest v0.11.3\n2026-12-06T14:14:25.2640429Z    Compiling serde_derive v1.0.229\n2026-12-06T14:14:25.3248373Z    Compiling safe_arch v0.7.4\n2026-12-06T14:14:25.6014894Z    Compiling num-traits v0.2.19\n2026-12-06T14:14:25.6682579Z    Compiling sha2 v0.10.9\n2026-12-06T14:14:25.8932857Z    Compiling sha3 v0.10.9\n2026-12-06T14:14:26.0693096Z    Compiling rand_core v0.6.4\n2026-12-06T14:14:26.6905435Z    Compiling zeroize_derive v1.5.0\n2026-12-06T14:14:26.9232616Z    Compiling keccak v0.2.2\n2026-12-06T14:14:26.9708908Z    Compiling once_cell v1.21.4\n2026-12-06T14:14:27.0092830Z    Compiling zeroize v1.9.2\n2026-12-06T14:14:27.0842949Z    Compiling serde_json v1.0.154\n2026-12-06T14:14:27.0943412Z    Compiling fastrand v2.5.0\n2026-12-06T14:14:27.1457654Z    Compiling bs58 v0.5.1\n2026-12-06T14:14:27.2126583Z    Compiling tempfile v3.27.0\n2026-12-06T14:14:27.2409854Z    Compiling solana-sdk-macro v3.0.1\n2026-12-06T14:14:27.4734021Z    Compiling fips204 v0.4.6 (/home/runner/work/postfiatl1v2/postfiatl1v2/source/third_party/fips204)\n2026-12-06T14:14:27.4976209Z    Compiling sha3 v0.11.0\n2026-12-06T14:14:27.8682802Z    Compiling wide v0.7.33\n2026-12-06T14:14:27.9986948Z    Compiling rand_xoshiro v0.7.0\n2026-12-06T14:14:28.1642327Z    Compiling wait-timeout v0.2.1\n2026-12-06T14:14:28.2843043Z    Compiling half v1.8.3\n2026-12-06T14:14:28.4212813Z    Compiling memchr v2.8.3\n2026-12-06T14:14:28.4782815Z    Compiling quick-error v1.2.3\n2026-12-06T14:14:28.5172558Z    Compiling equivalent v1.0.3\n2026-12-06T14:14:28.5393730Z    Compiling archery v1.2.3\n2026-12-06T14:14:28.5962754Z    Compiling imbl-sized-chunks v0.2.0\n2026-12-06T14:14:28.8883046Z    Compiling bit-vec v0.8.0\n2026-12-06T14:14:28.9065166Z    Compiling ppv-lite86 v0.2.21\n2026-12-06T14:14:28.9513222Z    Compiling itoa v1.0.19\n2026-12-06T14:14:28.9782573Z    Compiling fnv v1.0.7\n2026-12-06T14:14:29.0035720Z    Compiling rusty-fork v0.3.1\n2026-12-06T14:14:29.0413005Z    Compiling bit-set v0.8.0\n2026-12-06T14:14:29.1144130Z    Compiling imbl v7.0.2\n2026-12-06T14:14:29.1303875Z    Compiling rand_chacha v0.9.0\n2026-12-06T14:14:29.2092963Z    Compiling serde_cbor v0.11.2\n2026-12-06T14:14:29.2982957Z    Compiling postfiat-crypto-provider v0.1.0 (/home/runner/work/postfiatl1v2/postfiatl1v2/source/crates/crypto_provider)\n2026-12-06T14:14:29.7542899Z    Compiling solana-epoch-schedule v3.4.0\n2026-12-06T14:14:29.7992603Z    Compiling rand v0.9.5\n2026-12-06T14:14:29.8452883Z    Compiling rand_xorshift v0.4.0\n2026-12-06T14:14:29.8923999Z    Compiling base64 v0.22.1\n2026-12-06T14:14:29.8937781Z    Compiling regex-syntax v0.8.12\n2026-12-06T14:14:30.0822662Z    Compiling unarray v0.1.4\n2026-12-06T14:14:30.0874530Z    Compiling postfiat-types v0.1.0 (/home/runner/work/postfiatl1v2/postfiatl1v2/source/crates/types)\n2026-12-06T14:14:30.8447995Z    Compiling proptest v1.11.0\n2026-12-06T14:14:49.6277856Z     Finished `test` profile [unoptimized] target(s) in 28.83s\n2026-12-06T14:14:49.6908990Z      Running tests/keyed_ledger.rs (source/target/debug/deps/keyed_ledger-02b9a08c3943c927)\n2026-12-06T14:14:49.6933815Z \n2026-12-06T14:14:49.6934718Z running 7 tests\n2026-12-06T14:14:49.6962288Z proptest: FileFailurePersistence::SourceParallel set, but failed to find lib.rs or main.rs\n2026-12-06T14:14:49.6995574Z proptest: FileFailurePersistence::SourceParallel set, but failed to find lib.rs or main.rs\n2026-12-06T14:14:49.6996311Z test rejects_gaps_unknown_tags_and_noncanonical_values ... ok\n2026-12-06T14:14:49.7032537Z proptest: FileFailurePersistence::SourceParallel set, but failed to find lib.rs or main.rs\n2026-12-06T14:14:49.7035431Z test all_field_seed_round_trips_individually ... ok\n2026-12-06T14:14:49.7062421Z test replacing_maps_and_committing_an_old_speculative_branch_is_lossless ... ok\n2026-12-06T14:14:49.7082407Z test certificate_changes_do_not_rewrite_metadata_and_orphans_fail ... ok\n2026-12-06T14:14:49.8188249Z test sorted_slots_match_vec_and_an_independent_fold ... ok\n2026-12-06T14:14:49.8743337Z test preserves_order_duplicates_and_net_changes ... ok\n2026-12-06T14:14:51.0662238Z test round_trip_every_namespace ... ok\n2026-12-06T14:14:51.0662743Z \n2026-12-06T14:14:51.0663985Z test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.37s\n2026-12-06T14:14:51.0664418Z \n2026-12-06T14:14:51.0759335Z ##[group]Run cp original_controls.rs source/crates/types/tests/review559_controls.rs\n2026-12-06T14:14:51.0759872Z \u001b[36;1mcp original_controls.rs source/crates/types/tests/review559_controls.rs\u001b[0m\n2026-12-06T14:14:51.0760484Z \u001b[36;1mcargo test --locked --manifest-path source/Cargo.toml -p postfiat-types --features keyed-ledger --test review559_controls -- --nocapture\u001b[0m\n2026-12-06T14:14:51.0789522Z shell: /usr/bin/bash -e {0}\n2026-12-06T14:14:51.0789820Z env:\n2026-12-06T14:14:51.0790049Z   CARGO_PROFILE_TEST_DEBUG: 0\n2026-12-06T14:14:51.0790339Z   CARGO_PROFILE_DEV_DEBUG: 0\n2026-12-06T14:14:51.0790593Z   PROPTEST_RNG_SEED: 5592026\n2026-12-06T14:14:51.0790824Z ##[endgroup]\n2026-12-06T14:14:51.2106554Z    Compiling postfiat-types v0.1.0 (/home/runner/work/postfiatl1v2/postfiatl1v2/source/crates/types)\n2026-12-06T14:14:52.5167945Z     Finished `test` profile [unoptimized] target(s) in 1.41s\n2026-12-06T14:14:52.5240061Z      Running tests/review559_controls.rs (source/target/debug/deps/review559_controls-44c0a032c91f551e)\n2026-12-06T14:14:52.5251522Z \n2026-12-06T14:14:52.5251682Z running 9 tests\n2026-12-06T14:14:52.5298226Z test golden_keys_preserve_empty_unicode_duplicate_and_zero_identity ... ok\n2026-12-06T14:14:52.5299130Z test negative_control_dropping_one_write_is_detected_by_full_oracle ... ok\n2026-12-06T14:14:52.5433310Z test certificate_and_metadata_changes_have_separate_rows_and_required_pairing ... ok\n2026-12-06T14:14:52.5437890Z test positional_middle_deletion_and_reorder_are_not_identity_keyed ... ok\n2026-12-06T14:14:52.5452595Z test nested_mutable_option_and_map_values_are_detected ... ok\n2026-12-06T14:14:52.5519382Z 512 deterministic mixed-operation epochs matched full projection\n2026-12-06T14:14:52.5519824Z test discarded_and_old_branches_and_cross_namespace_swaps_are_isolated ... ok\n2026-12-06T14:14:52.5520382Z test replacing_every_field_clears_all_55_namespaces_without_phantom_rows ... ok\n2026-12-06T14:14:52.5520840Z test deterministic_mixed_mutations_match_full_projection_after_each_epoch ... ok\n2026-12-06T14:14:52.6098042Z 720 permutations match stable Vec sort and row replay\n2026-12-06T14:14:52.6098479Z test stable_sort_matches_standard_vec_for_all_720_permutations ... ok\n2026-12-06T14:14:52.6098734Z \n2026-12-06T14:14:52.6098941Z test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.08s\n2026-12-06T14:14:52.6099242Z \n2026-12-06T14:14:52.6180549Z ##[group]Run cargo test --manifest-path harness/Cargo.toml -- --nocapture\n2026-12-06T14:14:52.6181000Z \u001b[36;1mcargo test --manifest-path harness/Cargo.toml -- --nocapture\u001b[0m\n2026-12-06T14:14:52.6209995Z shell: /usr/bin/bash -e {0}\n2026-12-06T14:14:52.6210279Z env:\n2026-12-06T14:14:52.6210587Z   CARGO_PROFILE_TEST_DEBUG: 0\n2026-12-06T14:14:52.6210846Z   CARGO_PROFILE_DEV_DEBUG: 0\n2026-12-06T14:14:52.6211262Z   PROPTEST_RNG_SEED: 5592026\n2026-12-06T14:14:52.6211642Z ##[endgroup]\n2026-12-06T14:14:52.6652276Z     Updating crates.io index\n2026-12-06T14:14:52.7994913Z      Locking 92 packages to latest compatible versions\n2026-12-06T14:14:52.8038165Z       Adding generic-array v0.14.7 (available: v0.14.9)\n2026-12-06T14:14:52.8263173Z       Adding serde_json v1.0.150 (available: v1.0.154)\n2026-12-06T14:14:52.8530141Z  Downloading crates ...\n2026-12-06T14:14:52.9031642Z   Downloaded crossbeam-deque v0.8.8\n2026-12-06T14:14:52.9163567Z   Downloaded futures-task v0.3.34\n2026-12-06T14:14:52.9219383Z   Downloaded futures-core v0.3.34\n2026-12-06T14:14:52.9225748Z   Downloaded hex v0.4.3\n2026-12-06T14:14:52.9233684Z   Downloaded subtle v2.6.1\n2026-12-06T14:14:52.9272938Z   Downloaded either v1.19.0\n2026-12-06T14:14:52.9280538Z   Downloaded bitflags v1.3.2\n2026-12-06T14:14:52.9295997Z   Downloaded slab v0.4.12\n2026-12-06T14:14:52.9302174Z   Downloaded pin-project-lite v0.2.19\n2026-12-06T14:14:52.9328022Z   Downloaded hmac v0.12.1\n2026-12-06T14:14:52.9336715Z   Downloaded crossbeam-utils v0.8.23\n2026-12-06T14:14:52.9352435Z   Downloaded socket2 v0.4.10\n2026-12-06T14:14:52.9363795Z   Downloaded socket2 v0.6.5\n2026-12-06T14:14:52.9376818Z   Downloaded rayon-core v1.13.0\n2026-12-06T14:14:52.9395618Z   Downloaded tokio-uring v0.5.0\n2026-12-06T14:14:52.9429824Z   Downloaded mio v1.2.5\n2026-12-06T14:14:52.9455753Z   Downloaded memchr v2.8.4\n2026-12-06T14:14:52.9481569Z   Downloaded rayon v1.12.0\n2026-12-06T14:14:52.9521888Z   Downloaded futures-util v0.3.34\n2026-12-06T14:14:52.9570926Z   Downloaded serde_json v1.0.150\n2026-12-06T14:14:52.9603021Z   Downloaded io-uring v0.6.4\n2026-12-06T14:14:52.9615206Z   Downloaded crossbeam-epoch v0.9.21\n2026-12-06T14:14:52.9631291Z   Downloaded tokio v1.54.1\n2026-12-06T14:14:53.0033920Z    Compiling libc v0.2.191\n2026-12-06T14:14:53.0034278Z    Compiling typenum v1.20.1\n2026-12-06T14:14:53.0034749Z    Compiling proc-macro2 v1.0.107\n2026-12-06T14:14:53.0042366Z    Compiling unicode-ident v1.0.27\n2026-12-06T14:14:53.0532625Z    Compiling quote v1.0.47\n2026-12-06T14:14:53.1742597Z    Compiling version_check v0.9.5\n2026-12-06T14:14:53.3702299Z    Compiling generic-array v0.14.7\n2026-12-06T14:14:53.4339059Z    Compiling cfg-if v1.0.5\n2026-12-06T14:14:53.4519240Z    Compiling subtle v2.6.1\n2026-12-06T14:14:53.6405904Z    Compiling crossbeam-utils v0.8.23\n2026-12-06T14:14:53.6876800Z    Compiling syn v2.0.119\n2026-12-06T14:14:53.7612747Z    Compiling hybrid-array v0.4.15\n2026-12-06T14:14:53.9946648Z    Compiling serde_core v1.0.229\n2026-12-06T14:14:54.0232820Z    Compiling crypto-common v0.1.7\n2026-12-06T14:14:54.0632703Z    Compiling block-buffer v0.10.4\n2026-12-06T14:14:54.1124677Z    Compiling digest v0.10.7\n2026-12-06T14:14:54.1153681Z    Compiling crossbeam-epoch v0.9.21\n2026-12-06T14:14:54.2032842Z    Compiling crossbeam-deque v0.8.8\n2026-12-06T14:14:54.2363549Z    Compiling keccak v0.1.6\n2026-12-06T14:14:54.2862542Z    Compiling cpufeatures v0.2.17\n2026-12-06T14:14:54.3054978Z    Compiling sha2 v0.10.9\n2026-12-06T14:14:54.3485740Z    Compiling sha3 v0.10.9\n2026-12-06T14:14:54.5458251Z    Compiling crypto-common v0.2.2\n2026-12-06T14:14:54.6392647Z    Compiling block-buffer v0.12.1\n2026-12-06T14:14:54.7122729Z    Compiling getrandom v0.2.17\n2026-12-06T14:14:54.8072831Z    Compiling syn v3.0.10\n2026-12-06T14:14:55.2682573Z    Compiling io-uring v0.6.4\n2026-12-06T14:14:55.3192695Z    Compiling getrandom v0.4.3\n2026-12-06T14:14:55.3957404Z    Compiling serde v1.0.229\n2026-12-06T14:14:55.5252526Z    Compiling pin-project-lite v0.2.19\n2026-12-06T14:14:55.5538766Z    Compiling rustix v1.1.6\n2026-12-06T14:14:55.6976696Z    Compiling bytemuck v1.25.2\n2026-12-06T14:14:55.8027945Z    Compiling zmij v1.0.23\n2026-12-06T14:14:55.9184692Z    Compiling rayon-core v1.13.0\n2026-12-06T14:14:55.9702606Z    Compiling const-oid v0.10.3\n2026-12-06T14:14:56.1135095Z    Compiling digest v0.11.3\n2026-12-06T14:14:56.1993557Z    Compiling safe_arch v0.7.4\n2026-12-06T14:14:56.2574049Z    Compiling rand_core v0.6.4\n2026-12-06T14:14:56.4482874Z    Compiling socket2 v0.6.5\n2026-12-06T14:14:56.4543020Z    Compiling mio v1.2.5\n2026-12-06T14:14:56.5812889Z    Compiling serde_derive v1.0.229\n2026-12-06T14:14:56.7452849Z    Compiling keccak v0.2.2\n2026-12-06T14:14:56.7583542Z    Compiling bitflags v1.3.2\n2026-12-06T14:14:56.7813620Z    Compiling serde_json v1.0.150\n2026-12-06T14:14:56.7874104Z    Compiling slab v0.4.12\n2026-12-06T14:14:56.8542758Z    Compiling rand_core v0.9.5\n2026-12-06T14:14:56.8796286Z    Compiling futures-task v0.3.34\n2026-12-06T14:14:56.9402795Z    Compiling bitflags v2.13.2\n2026-12-06T14:14:56.9542645Z    Compiling linux-raw-sys v0.12.1\n2026-12-06T14:14:57.0506681Z    Compiling bs58 v0.5.1\n2026-12-06T14:14:57.1442865Z    Compiling futures-core v0.3.34\n2026-12-06T14:14:57.2092940Z    Compiling futures-util v0.3.34\n2026-12-06T14:14:57.2612852Z    Compiling zeroize_derive v1.5.0\n2026-12-06T14:14:57.5652906Z    Compiling zeroize v1.9.2\n2026-12-06T14:14:57.6524209Z    Compiling fips204 v0.4.6 (/home/runner/work/postfiatl1v2/postfiatl1v2/source/third_party/fips204)\n2026-12-06T14:14:58.5732948Z    Compiling solana-sdk-macro v3.0.1\n2026-12-06T14:14:58.6363028Z    Compiling rand_xoshiro v0.7.0\n2026-12-06T14:14:58.6632741Z    Compiling sha3 v0.11.0\n2026-12-06T14:14:58.8160367Z    Compiling tokio v1.54.1\n2026-12-06T14:14:59.1602837Z    Compiling wide v0.7.33\n2026-12-06T14:14:59.3912800Z    Compiling socket2 v0.4.10\n2026-12-06T14:14:59.4913838Z    Compiling archery v1.2.3\n2026-12-06T14:14:59.5492704Z    Compiling once_cell v1.21.4\n2026-12-06T14:14:59.6560104Z    Compiling half v1.8.3\n2026-12-06T14:14:59.6822581Z    Compiling either v1.19.0\n2026-12-06T14:14:59.7835959Z    Compiling equivalent v1.0.3\n2026-12-06T14:14:59.8012629Z    Compiling itoa v1.0.19\n2026-12-06T14:14:59.8120698Z    Compiling memchr v2.8.4\n2026-12-06T14:14:59.8812720Z    Compiling imbl-sized-chunks v0.2.0\n2026-12-06T14:15:00.1962757Z    Compiling fastrand v2.5.0\n2026-12-06T14:15:00.2263055Z    Compiling imbl v7.0.2\n2026-12-06T14:15:00.3162807Z    Compiling tempfile v3.27.0\n2026-12-06T14:15:00.5562671Z    Compiling rayon v1.12.0\n2026-12-06T14:15:01.0132519Z    Compiling tokio-uring v0.5.0\n2026-12-06T14:15:01.0642810Z    Compiling serde_cbor v0.11.2\n2026-12-06T14:15:01.3132793Z    Compiling postfiat-crypto-provider v0.1.0 (/home/runner/work/postfiatl1v2/postfiatl1v2/source/crates/crypto_provider)\n2026-12-06T14:15:01.4772686Z    Compiling solana-epoch-schedule v3.4.0\n2026-12-06T14:15:01.5173095Z    Compiling hmac v0.12.1\n2026-12-06T14:15:01.5790316Z    Compiling base64 v0.22.1\n2026-12-06T14:15:01.7952426Z    Compiling hex v0.4.3\n2026-12-06T14:15:01.8054073Z    Compiling postfiat-types v0.1.0 (/home/runner/work/postfiatl1v2/postfiatl1v2/source/crates/types)\n2026-12-06T14:15:02.0444837Z    Compiling postfiat-state-engine v0.1.0 (/home/runner/work/postfiatl1v2/postfiatl1v2/source/crates/state_engine)\n2026-12-06T14:15:16.9551626Z    Compiling review559-engine-controls v0.1.0 (/home/runner/work/postfiatl1v2/postfiatl1v2/harness)\n2026-12-06T14:15:16.9748860Z warning: unused import: `Engine`\n2026-12-06T14:15:16.9749493Z  --> ../engine_controls.rs:1:57\n2026-12-06T14:15:16.9750244Z   |\n2026-12-06T14:15:16.9750944Z 1 | use postfiat_state_engine::{bare_root,wrap,Block,Config,Engine,Limits,Origin,View};\n2026-12-06T14:15:16.9751811Z   |                                                         ^^^^^^\n2026-12-06T14:15:16.9752348Z   |\n2026-12-06T14:15:16.9752794Z   = note: `#[warn(unused_imports)]` (part of `#[warn(unused)]`) on by default\n2026-12-06T14:15:16.9753186Z \n2026-12-06T14:15:16.9753577Z warning: unused imports: `Account`, `Mirror`, and `decode`\n2026-12-06T14:15:16.9754366Z  --> ../engine_controls.rs:2:22\n2026-12-06T14:15:16.9754758Z   |\n2026-12-06T14:15:16.9755343Z 2 | use postfiat_types::{Account,LedgerState,keyed_ledger::{entries,decode,Mirror,Rows}};\n2026-12-06T14:15:16.9755948Z   |                      ^^^^^^^                                    ^^^^^^ ^^^^^^\n2026-12-06T14:15:16.9756324Z \n2026-12-06T14:15:16.9756619Z warning: unused imports: `Arc` and `Mutex`\n2026-12-06T14:15:16.9757050Z  --> ../engine_controls.rs:3:21\n2026-12-06T14:15:16.9757434Z   |\n2026-12-06T14:15:16.9757807Z 3 | use std::{io,sync::{Arc,Mutex}};\n2026-12-06T14:15:16.9758217Z   |                     ^^^ ^^^^^\n2026-12-06T14:15:16.9758489Z \n2026-12-06T14:15:16.9977550Z warning: function `configuration` is never used\n2026-12-06T14:15:16.9978171Z  --> ../engine_controls.rs:7:4\n2026-12-06T14:15:16.9979018Z   |\n2026-12-06T14:15:16.9980450Z 7 | fn configuration(l:&LedgerState)->Config {\n2026-12-06T14:15:16.9980870Z   |    ^^^^^^^^^^^^^\n2026-12-06T14:15:16.9981475Z   |\n2026-12-06T14:15:16.9981876Z   = note: `#[warn(dead_code)]` (part of `#[warn(unused)]`) on by default\n2026-12-06T14:15:16.9982245Z \n2026-12-06T14:15:16.9982434Z warning: function `read_rows` is never used\n2026-12-06T14:15:16.9982831Z   --> ../engine_controls.rs:12:4\n2026-12-06T14:15:16.9983149Z    |\n2026-12-06T14:15:16.9983537Z 12 | fn read_rows(v:&View)->Rows {\n2026-12-06T14:15:16.9983895Z    |    ^^^^^^^^^\n2026-12-06T14:15:16.9984030Z \n2026-12-06T14:15:16.9984228Z warning: function `replay` is never used\n2026-12-06T14:15:16.9984594Z   --> ../engine_controls.rs:17:4\n2026-12-06T14:15:16.9984896Z    |\n2026-12-06T14:15:16.9985380Z 17 | fn replay(parent:&View,evidence:&[u8])->io::Result<Block>{\n2026-12-06T14:15:16.9985787Z    |    ^^^^^^\n2026-12-06T14:15:16.9985947Z \n2026-12-06T14:15:16.9986126Z warning: function `full_root` is never used\n2026-12-06T14:15:16.9986580Z   --> ../source/crates/node/src/keyed_ledger.rs:11:8\n2026-12-06T14:15:16.9986977Z    |\n2026-12-06T14:15:16.9987394Z 11 | pub fn full_root(ledger: &LedgerState) -> io::Result<Hash> {\n2026-12-06T14:15:16.9987766Z    |        ^^^^^^^^^\n2026-12-06T14:15:16.9987917Z \n2026-12-06T14:15:16.9988099Z warning: function `engine_changes` is never used\n2026-12-06T14:15:16.9988556Z   --> ../source/crates/node/src/keyed_ledger.rs:16:8\n2026-12-06T14:15:16.9988946Z    |\n2026-12-06T14:15:16.9989330Z 16 | pub fn engine_changes(changes: Changes) -> Vec<Change> {\n2026-12-06T14:15:16.9989753Z    |        ^^^^^^^^^^^^^^\n2026-12-06T14:15:16.9989959Z \n2026-12-06T14:15:17.0109757Z warning: `review559-engine-controls` (lib) generated 8 warnings (run `cargo fix --lib -p review559-engine-controls` to apply 3 suggestions)\n2026-12-06T14:15:20.3043396Z     Finished `test` profile [unoptimized] target(s) in 27.65s\n2026-12-06T14:15:20.3275176Z      Running unittests ../engine_controls.rs (harness/target/debug/deps/review559_engine_controls-11f7e87f882534a6)\n2026-12-06T14:15:20.3293913Z \n2026-12-06T14:15:20.3294496Z running 3 tests\n2026-12-06T14:15:20.3306159Z test reviewed_node_helper::tests::fixed_sbk1_root_for_utf8_fee_and_activation_height ... ok\n2026-12-06T14:15:20.3346009Z test negative_control_wrong_expected_genesis_root_is_rejected ... ok\n2026-12-06T14:15:20.4220719Z 16 synthetic journal commits and durable reopen replay matched full rows and SBK1 roots\n2026-12-06T14:15:20.4223326Z test original_journal_commits_equal_full_oracle_and_durable_reopen_replay ... ok\n2026-12-06T14:15:20.4223654Z \n2026-12-06T14:15:20.4223853Z test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.09s\n2026-12-06T14:15:20.4224155Z \n2026-12-06T14:15:20.4230243Z    Doc-tests review559_engine_controls\n2026-12-06T14:15:20.4426572Z \n2026-12-06T14:15:20.4427357Z running 0 tests\n2026-12-06T14:15:20.4427609Z \n2026-12-06T14:15:20.4428010Z test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n2026-12-06T14:15:20.4428441Z \n",
    "publishedExcerptSha256": "f12b5a34ffe1ff05dee7edd01f6ae10ad50ef4b7cd9e10ab3833fda17f2d9e22",
    "fullJobLogSha256": "30f5f5afafd62e3e004c560adfe27b038ff14c34f75f8bef92ac8014e776b4d1",
    "captureScope": "Unaltered timestamped test-step log excerpt, including all compiler diagnostics and output from all three test steps; checkout/setup/cleanup omitted. GitHub merges stdout and stderr. Successful step conclusions establish shell exit0.",
    "harnessLockComparison": {
      "observedCompiledPackages": 83,
      "allObservedVersionsMatch": true,
      "missing": [],
      "qualification": "CI initially resolved the isolated harness manifest; this locally generated lock is compared with every package/version shown as compiled in that CI step. It is not a recovered copy of the CI filesystem."
    }
  },
  "failedLockCapture": {
    "argv": [
      "cargo",
      "generate-lockfile",
      "--offline",
      "--manifest-path",
      "harness/Cargo.toml"
    ],
    "exitCode": 101,
    "result": "No lock generated; cached index has only yanked pin-project-lite versions0.2.16,0.2.17,0.2.18 for required^0.2.6. Follow-up comparison failed with FileNotFoundError because no lock existed. Network-enabled resolution requested separately.",
    "scope": "Dependency capture, not a test failure"
  },
  "redactions": "Only private local path prefixes are replaced in local command/stderr records; raw originals and original hashes retained locally. Test assertions/results are not edited. CI test logs are unaltered; unrelated checkout credentials/setup/cleanup are excluded."
}
```
<!-- END REPLAY_BUNDLE -->
