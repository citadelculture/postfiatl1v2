# PR556 independent root-account authorization review

Pinned head `69f7347a5ba39b77a3129b8dae9512f35a35a3a2`, base `3e0eeaffd1edcbb87d14749c0d1d11904a9c031c`.

Public COMMENT: https://github.com/postfiatorg/postfiatl1v2/pull/556#pullrequestreview-6211320450

Independent review of goodalexander's PR at **69f7347a5ba39b77a3129b8dae9512f35a35a3a2**, against **3e0eeaffd1edcbb87d14749c0d1d11904a9c031c**. This is a COMMENT review, not implementation ownership or approval. Prepared with OpenAI Codex assistance; the implementation and its existing tests are the author's work. The additional synthetic controls and findings below are this review's contribution.

### 1. [P2] The typed fee-quote decoder rejects the prepaid replacement quote accepted by its validator

The node explicitly emits `minimum_fee: 0` when a root control can consume the account's free edit ([lifecycle_queries.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/lifecycle_queries.rs#L2730)). This PR correspondingly permits zero for `replace_everyday_key` in [validate_asset_fee_quote_result](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/rpc_sdk/src/response_validation.rs#L1159), but the existing [decode_asset_fee_quote_summary](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/rpc_sdk/src/protocol_response_helpers.rs#L530) still unconditionally reads `minimum_fee` through `nonzero_u64_field` at line 547.

Reproduced against the real pinned SDK with a response-shaped fixture and real ML-DSA-87 consent: a paid replacement quote passes both APIs; changing only the quoted fee to zero passes `validate_response_kind(AssetFeeQuote)` but makes the typed decoder return `InvalidResult { field: "minimum_fee", message: "expected nonzero unsigned integer value" }`. A separate normative test expecting successful zero-fee decoding fails with exit 101. These are offline SDK calls, not a claim of a live RPC capture.

Clients using the typed helper cannot consume the new prepaid quote. Read the already-validated fee as an unsigned integer, or apply the same operation-specific zero-fee rule in both layers, and retain a negative test for zero on ordinary paid operations.

### 2. [P2] FastPay guard quotes are absent from SDK response validation

The feature-gated [asset-kind allowlist](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/rpc_sdk/src/response_validation.rs#L4418) adds appointment, replacement, and protection funding, but omits `set_fastpay_guard`. Both zero-fee and paid guard quote fixtures therefore fail with `transaction_kind: expected supported asset transaction kind`.

The stronger independent control first signs a disposable guard-enable transaction through the actual root SDK and obtains an accepted receipt from `execute_asset_transaction`, then feeds its operation into the SDK's fee-quote decoder: native execution accepts the prepaid edit, while SDK decoding rejects its kind. This is a synthetic in-memory ledger, with no production keys or transfers.

Adding only the kind is incomplete: [response_account_algorithm](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/rpc_sdk/src/response_validation.rs#L3734) classifies only appointment/replacement as ROOT, and the quote/unsigned fee exception only recognizes replacement. Guard enable is also a prepaid-capable root operation. Align kind recognition, ROOT signer classification, and prepaid fee handling with the node/types contract; test paid enable/disable and prepaid enable in both quote and unsigned-envelope responses. The missing kind is reproduced; the downstream signer/fee gaps are source-traced consequences, not separately claimed successful end-to-end RPC executions.

### Coverage and independently executed controls

The complete inventory contains 176 changed files. I traced stable root identity and canonical addressing; permanent everyday-key ownership and exclusive epoch intervals; current versus certified-historical FastPay/FastSwap authorization; recovery/cancellation cutoffs; root and everyday sequence separation; protective mempool ordering and pending-view invalidation; signing and restore domains; offline CLI file handling; SDK/query ownership; state commitment and compatibility branches. The accompanying report maps every changed file and coverage area to pinned source, hashes, evidence, and limitations. The state-engine/file-lock changes were inspected as part of this diff, without re-claiming the separate keyed-ledger review or PR567/568 work.

On unchanged upstream source: SDK root integration **2 passed**; owned-transfer recovery **34 passed**; root-profile FastSwap **6 passed** and bridge **5 passed**; restore vector **1 passed**; feature-disabled types **302 passed, 1 ignored**. The x402 frame-limit script exited 0. Two early filters selected zero tests and are explicitly counted only as compilation, not validation.

Original out-of-tree Rust controls exercise real root appointment, protection funding, replacement and guard execution; exclusive and same-height epoch boundaries; permanent key index/reuse; ten tampered-key/epoch/envelope rejection cases with unchanged ledger assertions and a valid-current-key positive control; restore/consent/lane domain separation; and omission of optional root fields in legacy-profile serialization. The report preserves fixture-development failures as well as corrected runs. A diagnostic matrix reproduces both SDK findings; a passing diagnostic means the defects were reproduced, not fixed.

Limits: focused native library/integration execution on macOS; no full node build, Linux file-lock/crash campaign, multi-validator network, live RPC, historical archive, production performance, or exhaustive security proof. Node/mempool/recovery orchestration outside those native tests is source-reviewed. Author-reported archive and hosted CI results are not presented as independent runs. The report includes exact commands, raw output with local-path-only redactions, exit codes, original sources, and an executable replay that leaves the reviewed source unchanged.


## Evidence interpretation

Unchanged-source native checks: SDK integration2, recovery34, FastSwap6, bridge5, restore1, types302 pass/1 ignored; JS frame-limit script exit0. Original fixture iteration preserved below: unfunded edits initially failed, then four of five original tests passed; after raising the positive transfer above the destination reserve, its targeted run passed. Downloaded replay runs the coherent final five-test source plus the diagnostic SDK matrix. This report is published before that replay; its subsequent receipt identifies this exact report hash. The two normative SDK acceptance assertions deliberately remain failing evidence, not fixed implementation.

Every test source and all local command/stdout/stderr/exit records are embedded, including dependency-fetch/sandbox failures and compile-only zero-test invocations. Cargo artifact JSON is compilation metadata, not an extra test result. The source checkout is clean. Changes to the independent fixture never modify upstream. Hashes in original command records identify local unredacted bytes; each published stream also carries its own hash after filesystem-path redaction.

## Source and coverage map

|Area|Pinned source|Evidence and limits|
|---|---|---|
|Stable root identity|[crates/types/src/root_accounts/address.rs:37](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/types/src/root_accounts/address.rs#L37)|Canonical address/domain-hash inspection; SDK address integration and native identity controls|
|Epoch history and permanent index|[crates/types/src/account_owned_asset_types.rs:38](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/types/src/account_owned_asset_types.rs#L38)|Exclusive start/end, same-height empty interval, epoch0/MAX and permanent index native assertions|
|Root edits and replay atomicity|[crates/execution/src/root_accounts.rs:2](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/root_accounts.rs#L2)|Root signature/cache, permanent key reuse and guard epoch source trace; original real execution controls|
|Current signing authorization|[crates/execution/src/entrypoints.rs:208](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/entrypoints.rs#L208)|Exact current key/epoch and root/everyday sequence paths; ten negative envelopes and current positive|
|FastPay current/historical authorization|[crates/execution/src/owned_transfer_recovery.rs:201](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/owned_transfer_recovery.rs#L201)|Current vote/cancel versus certified historical order, windows/retirement; 34 native recovery tests|
|FastPay direct path|[crates/execution/src/owned_transfer.rs:1](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/owned_transfer.rs#L1)|Stable object identity, direct/recovery boundaries and guard tracing|
|FastSwap historical/current signing|[crates/execution/src/fastswap.rs:405](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/fastswap.rs#L405)|Certified historical authority gated by certificate path; 6 native root-profile tests|
|Bridge authorization|[crates/execution/src/fastswap_bridge.rs:986](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/fastswap_bridge.rs#L986)|Issuer/current appointment, destinations, retry/atomicity; 5 native root-profile tests|
|Mempool ordering|[crates/node/src/mempool_proposals.rs:222](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/mempool_proposals.rs#L222)|Protective-control ordering, bounded capacity and ordinary invalidation source trace only|
|Pending snapshot|[crates/node/src/admission_snapshot.rs:17](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/admission_snapshot.rs#L17)|Pending-view base/version locking and root overlay source trace only|
|Replay/rollback|[crates/node/src/block_replay_wallet.rs:54](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/block_replay_wallet.rs#L54)|Anchor/window filtering and dependent replay source trace only; no node campaign|
|Node recovery|[crates/node/src/fastpay_recovery_node.rs:77](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/fastpay_recovery_node.rs#L77)|Journal/tip/guard handling and reservation source trace; no live network|
|Offline root and restore|[crates/rpc_sdk/src/root_accounts.rs:91](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/rpc_sdk/src/root_accounts.rs#L91)|Domain-bound SLH/HKDF restore, consent and context separation; SDK and original native tests|
|Offline CLI file handling|[crates/rpc_sdk/src/bin/root_account.rs:41](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/rpc_sdk/src/bin/root_account.rs#L41)|Bounded input, private output and atomic non-clobber; 2 SDK integration tests|
|Everyday SDK|[crates/rpc_sdk/src/wallet_sdk.rs:1537](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/rpc_sdk/src/wallet_sdk.rs#L1537)|Epoch-bound ordinary/lane signing and canonical destination tracing|
|Queries and fee quote|[crates/node/src/lifecycle_queries.rs:2730](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/lifecycle_queries.rs#L2730)|Stable owner queries and root sequence/fee source tracing; original SDK response fixtures|
|Typed fee decoder|[crates/rpc_sdk/src/protocol_response_helpers.rs:530](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/rpc_sdk/src/protocol_response_helpers.rs#L530)|Unchanged dependency: BUG1 reproduced through real SDK APIs|
|Guard response validation|[crates/rpc_sdk/src/response_validation.rs:4418](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/rpc_sdk/src/response_validation.rs#L4418)|BUG2 reproduced through real SDK; signer classification and fee exception source-traced|
|Default profile|[crates/types/src/core_chain.rs:354](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/types/src/core_chain.rs#L354)|Opt-in genesis branch and omitted optional fields; feature-disabled types 302 pass/1 ignored|
|State commitment|[crates/node/src/state_commitment.rs:2269](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/state_commitment.rs#L2269)|Conditional root fields/history/protected fees source trace; no archive replay|
|Frame sizing|[tools/x402-facilitator/test_request_size_limits.js:20](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/tools/x402-facilitator/test_request_size_limits.js#L20)|JS script exit0; root/128-vote and legacy frame boundary assertions|
|File lock lifetime|[crates/state_engine/src/resources.rs:12](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/state_engine/src/resources.rs#L12)|RAII store lock diff inspection only; separate keyed-ledger work excluded|

## Downloaded-artifact replay

With Rust1.95.0 and dependencies available, download this immutable report as REPORT.md. Extract only its embedded replay script, then run it against a disposable clean checkout. The script verifies all176 changed-file hashes and three additional dependency/toolchain hashes, compiles its external original harness using actual pinned Cargo artifacts, and runs all six original tests. The sixth is diagnostic: it succeeds only when the two SDK defects reproduce. No reviewed file is written. `--full` also repeats the listed upstream tests.

```python
import pathlib,json,hashlib
s=pathlib.Path("REPORT.md").read_text()
b=json.loads(s.split("<!-- BEGIN REPLAY_BUNDLE -->\n```json\n",1)[1].split("\n```\n<!-- END REPLAY_BUNDLE -->",1)[0])
f=b["files"]["replay.py"]; data=f["content"].encode()
assert hashlib.sha256(data).hexdigest()==f["sha256"]
pathlib.Path("replay.py").write_bytes(data)
```

```sh
git clone https://github.com/postfiatorg/postfiatl1v2.git source
git -C source checkout --detach 69f7347a5ba39b77a3129b8dae9512f35a35a3a2
(cd source && cargo fetch --locked)
python3 replay.py --report REPORT.md --source source --out replay-output
```

## Complete changed-file inventory

Hunk start lines, hashes, counts and depth labels are included for every file; native execution remains limited to the explicit run records.

|File|Added/deleted|SHA256|Coverage|
|---|---|---|---|
|[.github/workflows/rust-ci.yml](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/.github/workflows/rust-ci.yml)|+12/-0|d57853e3855d7ed4966fcf7def347cef1b40742372224b2199791618a0060d63|Documentation/CI contract comparison; author claims kept separate|
|[Cargo.lock](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/Cargo.lock)|+57/-6|7b2bbd84b857a9964181a8230a0cb7f64d5d91902b852559539696c5fb2c9c2f|Dependency/feature diff inspection; lock/toolchain compilation evidence|
|[crates/bench_harness/src/bin/postfiat_storage_corpus_batches.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/bench_harness/src/bin/postfiat_storage_corpus_batches.rs)|+1/-0|f7bbefbe28fd5457c98d4e6456e2e4807237ad6c82dc8590ffed1b5215fcc627|Ancillary adapter/storage/fixture diff inspection; no independent system-level execution claim|
|[crates/bench_harness/src/main.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/bench_harness/src/main.rs)|+1/-0|5cd610de4114c471f03284537ee9dc18ead8d49356f4b377cf520ff4f6ff1481|Ancillary adapter/storage/fixture diff inspection; no independent system-level execution claim|
|[crates/consensus_cobalt/examples/support/atomic_swap_batch.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/consensus_cobalt/examples/support/atomic_swap_batch.rs)|+1/-0|6fd2118f30d34aa8fa963a1df5dff9c5a1e7054b553038efe964f67baaf5a863|Ancillary adapter/storage/fixture diff inspection; no independent system-level execution claim|
|[crates/crypto_provider/Cargo.toml](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/crypto_provider/Cargo.toml)|+4/-2|960c8e6adadf28a6951f699373f282f2287911f05e5c95f4e1657bebe0af58cd|Identity, signing, data-model and compatibility diff inspection; selected native controls|
|[crates/crypto_provider/src/signature.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/crypto_provider/src/signature.rs)|+40/-27|5284ea7780811e7e32440be10ef56d287a480ca7c47c554393e1675974c622a9|Identity, signing, data-model and compatibility diff inspection; selected native controls|
|[crates/crypto_provider/src/signature/tests.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/crypto_provider/src/signature/tests.rs)|+27/-14|e74d551e0c12802e72c569f24987fc477d3d8582d3f4267d34474d0641342199|Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records|
|[crates/execution/Cargo.toml](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/Cargo.toml)|+1/-0|132b96910a83cf6f202ca8e7fec09543680d1aca7212a0dc53ecda0c76ddb228|Authorization/execution path tracing; native recovery and root-control/fastswap coverage where recorded|
|[crates/execution/src/account_profile_tests.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/account_profile_tests.rs)|+576/-0|3c14982a440b30ffdc15873646a40568cdf65d51b78e0d48cbcd6998617bfe6b|Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records|
|[crates/execution/src/atomic_swap_execution_tests.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/atomic_swap_execution_tests.rs)|+43/-47|d0fb9d47852c3334efd83a99a2c67c4dfff0aefa5f9cb7055bd20bb4f4f2e409|Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records|
|[crates/execution/src/atomic_swap_hashing_tests.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/atomic_swap_hashing_tests.rs)|+3/-2|c17b0177470eb558af6eed557e9ec8f74beb5e06059ccb3bda352015b7dce3fc|Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records|
|[crates/execution/src/b23_facility_atomic_tests.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/b23_facility_atomic_tests.rs)|+22/-22|a6698234ee9246a0e88d647cc6e5bd663b8d5f83e6f5bdd38e74728dc9d6b59c|Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records|
|[crates/execution/src/b23_facility_revision3_tests.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/b23_facility_revision3_tests.rs)|+8/-7|fe26d6e7ad67e47cbe5697736d756f7f5b94be44c11f0137874d9c852cece7bb|Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records|
|[crates/execution/src/b23_facility_tests.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/b23_facility_tests.rs)|+24/-22|ef9b79b0f5da7d03ba9707f5603087679ec5dc213067150ec8745ae03e5f4b69|Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records|
|[crates/execution/src/bridge_governance_execution_tests.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/bridge_governance_execution_tests.rs)|+42/-42|2592829f616f27bc5ebe456453636f90aeb61f3467dbc5876f89b6ea30091279|Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records|
|[crates/execution/src/core_asset_execution_tests.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/core_asset_execution_tests.rs)|+113/-111|f23c01901b6c5eb219105f401618e60ad8427f1e69ccda76bb77a09d5444234e|Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records|
|[crates/execution/src/entrypoints.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/entrypoints.rs)|+233/-124|c6e845e05352c363a25735c6e6025f572e624881a815536e3757fff4d7c05259|Authorization/execution path tracing; native recovery and root-control/fastswap coverage where recorded|
|[crates/execution/src/external_lane_release.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/external_lane_release.rs)|+84/-1|59c08584b1562a813c51fd4d771115392fdf6807f9651ab1ba44e70cbc8995d3|Authorization/execution path tracing; native recovery and root-control/fastswap coverage where recorded|
|[crates/execution/src/fastlane_primary.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/fastlane_primary.rs)|+53/-6|2ba3269fc1ceede5ff4db2308a4fae51e83ff49911cf154c92f0bc2a5058da64|Authorization/execution path tracing; native recovery and root-control/fastswap coverage where recorded|
|[crates/execution/src/fastpay_certificate_bound_tests.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/fastpay_certificate_bound_tests.rs)|+661/-0|8987535d8df213b1716903598c8c87882063fb419b41dcc0e31d8238b57741c3|Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records|
|[crates/execution/src/fastpay_recovery_v2_tests.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/fastpay_recovery_v2_tests.rs)|+2/-0|cbf6dc625baf2f40fc4ddf5f05f0ff708c3f23928bbc7495f4517a0977179dfc|Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records|
|[crates/execution/src/fastswap.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/fastswap.rs)|+227/-22|fd90539292427252426ada736461a7c45c66236bfce0b04563bc7f3b2b1faf9e|Authorization/execution path tracing; native recovery and root-control/fastswap coverage where recorded|
|[crates/execution/src/fastswap_asset_control.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/fastswap_asset_control.rs)|+34/-2|941675d98a0173f0107c65142fb9055914356496b5ddebf54da2cc8f7fa27ad8|Authorization/execution path tracing; native recovery and root-control/fastswap coverage where recorded|
|[crates/execution/src/fastswap_bridge.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/fastswap_bridge.rs)|+306/-16|79a15a9b0128785256d87cc210de1cd56449dee6197f1c76f4d406899fc8fba8|Authorization/execution path tracing; native recovery and root-control/fastswap coverage where recorded|
|[crates/execution/src/fastswap_checkpoint.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/fastswap_checkpoint.rs)|+1/-0|d8bc1a2ae8903f3bae3928f160bfbe12a3e86583a33d020844ef61f32b24ae73|Authorization/execution path tracing; native recovery and root-control/fastswap coverage where recorded|
|[crates/execution/src/fee_replay_execution_tests.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/fee_replay_execution_tests.rs)|+109/-96|eb4a6561af881320442aa0e4c2bbc6be2b362a25e291c107746bf94f2f4725ca|Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records|
|[crates/execution/src/fees_offer_planning.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/fees_offer_planning.rs)|+12/-1|f7dcc57c3ba3ef741e23b0019b294120dce29c571b89eb125edbb6a0f5ee5860|Authorization/execution path tracing; native recovery and root-control/fastswap coverage where recorded|
|[crates/execution/src/fx_fix_execution_tests.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/fx_fix_execution_tests.rs)|+18/-7|1ba31b3ec32a020de580e8f348c878dbe3c734749f79d385a2cf2bbb2b77943c|Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records|
|[crates/execution/src/issued_asset_ledger_helpers.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/issued_asset_ledger_helpers.rs)|+1/-0|72bc54220fe3bb820ee1a46613c5e19bda0b535a68cf0e3e71ca2d9dea726569|Authorization/execution path tracing; native recovery and root-control/fastswap coverage where recorded|
|[crates/execution/src/lib.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/lib.rs)|+3/-0|d33041059a2c096ded4cb1a1d9055ea9c537ed582858c4e03e513a01a7dd7880|Authorization/execution path tracing; native recovery and root-control/fastswap coverage where recorded|
|[crates/execution/src/market_nav_execution_tests.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/market_nav_execution_tests.rs)|+113/-104|423f8cf46223df2a7d1020e8b5029ca66fa53d68a65abaf42d0616bd0cc188de|Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records|
|[crates/execution/src/nav_vault_asset_execution.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/nav_vault_asset_execution.rs)|+15/-7|e94ae5680bf07e5770d8b3c7c16c3f7df01e86b2d0589917c6296921f111326d|Authorization/execution path tracing; native recovery and root-control/fastswap coverage where recorded|
|[crates/execution/src/navcoin_vault_safety_tests.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/navcoin_vault_safety_tests.rs)|+3/-3|17fccf2404cce7a020a6b448c615b339b12bca9df474778ddc8cd2eba7fbdcaa|Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records|
|[crates/execution/src/nft_escrow_asset_execution.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/nft_escrow_asset_execution.rs)|+46/-0|9cae4018e3504a002cd553a6aaf240d4f45145297746492799b75c6331d5f329|Authorization/execution path tracing; native recovery and root-control/fastswap coverage where recorded|
|[crates/execution/src/owned_transfer.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/owned_transfer.rs)|+384/-63|c202f81043f38be66cecd314bafcb955ecb8724edb5d5a2e22a7fbc9510162b8|Authorization/execution path tracing; native recovery and root-control/fastswap coverage where recorded|
|[crates/execution/src/owned_transfer_recovery.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/owned_transfer_recovery.rs)|+568/-103|d4e8ae99dea54921b7699f121f0b079a1de21fecca7b1f09fc8999b165927fca|Authorization/execution path tracing; native recovery and root-control/fastswap coverage where recorded|
|[crates/execution/src/pftl_uniswap_bridge_policy_update_tests.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/pftl_uniswap_bridge_policy_update_tests.rs)|+5/-5|8741055e1f9086f0b54ad45edc50a621d28ef5c818dfc58fe78b85a83f340a4e|Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records|
|[crates/execution/src/recipient_format.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/recipient_format.rs)|+23/-4|9b4dce1a02fe86384a7cb29b0e13e9be4aa99cf6470a2118180e17ce397a33ea|Authorization/execution path tracing; native recovery and root-control/fastswap coverage where recorded|
|[crates/execution/src/recipient_format_execution_tests.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/recipient_format_execution_tests.rs)|+28/-13|1a15e81c9ab48fdc8c542c32c128d9c167bbe90b891bb4231d6de7bfa5a8edfd|Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records|
|[crates/execution/src/rejected_fee_claim.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/rejected_fee_claim.rs)|+10/-13|a1d6bab043abe3e37faae0e7530cd03cdfef4fefb385e2f7dfddf2e30191a655|Authorization/execution path tracing; native recovery and root-control/fastswap coverage where recorded|
|[crates/execution/src/rejected_fee_claim_execution_tests.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/rejected_fee_claim_execution_tests.rs)|+15/-13|88c1cc0ca2d64d8809cf57d62286f02f2996ac7fae7543ae6733d38615a8bc25|Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records|
|[crates/execution/src/root_accounts.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/root_accounts.rs)|+211/-0|53bccaf62b3e823cde626a7b7ab41d08dc1fbb40c2d19ae72f037ca345ab02cf|Authorization/execution path tracing; native recovery and root-control/fastswap coverage where recorded|
|[crates/execution/src/solana_bridge.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/solana_bridge.rs)|+8/-0|5ccf339652689469809b2feb1e29bb779c31697f6b919166cb9cc5078070a2db|Authorization/execution path tracing; native recovery and root-control/fastswap coverage where recorded|
|[crates/execution/src/swap_settlement_execution_tests.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/swap_settlement_execution_tests.rs)|+4/-4|bb558c4dd14576d3a14fbc9f6210c4a25d785c8a12b534def14d7c0b7a04cdd8|Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records|
|[crates/execution/src/tests.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/tests.rs)|+1/-0|658b91aac01274c82b1e4fd5ec42b5127e830b20f000c017d1634e02cdff39a9|Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records|
|[crates/execution/src/train_a_regression_tests.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/train_a_regression_tests.rs)|+95/-64|f0a5c00cb4b3e2915912df0d00a793f0dc88abbb529652bc3a02f302b8b09857|Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records|
|[crates/execution/src/yolo_target_execution_tests.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/yolo_target_execution_tests.rs)|+3/-3|cd3473b320a14742381b26a2d70a952b45fa4d582d85fe40ee247a678415706c|Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records|
|[crates/fastpay-prototype/src/flow.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/fastpay-prototype/src/flow.rs)|+1/-0|896139aae5032151ec3a35ad6ea6f1065ea66442ac41e0f34b92049a512912d6|Ancillary adapter/storage/fixture diff inspection; no independent system-level execution claim|
|[crates/fuzz_harness/src/main.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/fuzz_harness/src/main.rs)|+10/-0|fd62e119415be29daa5180b90c012921032ee0b3a2dbe2b60de1021658e4497d|Ancillary adapter/storage/fixture diff inspection; no independent system-level execution claim|
|[crates/mempool_dag/src/lib.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/mempool_dag/src/lib.rs)|+76/-17|32f3c2564778adafc8650661ed770e540ebc00cf2ecbde374fca4949a341c40e|Ancillary adapter/storage/fixture diff inspection; no independent system-level execution claim|
|[crates/node/Cargo.toml](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/Cargo.toml)|+1/-0|d8f642fa2e9b8c5fe7195f1089c17be62b068aeeb6a239adffe7e4dc4e662484|Node orchestration/query/admission/replay source tracing; no full-node execution claim|
|[crates/node/src/account_tx_disk_index.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/account_tx_disk_index.rs)|+20/-4|0ffd39ec309a6dae894432e760a75af1bd46647156394dbab1a2db94a3bcc5e7|Node orchestration/query/admission/replay source tracing; no full-node execution claim|
|[crates/node/src/admission_snapshot.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/admission_snapshot.rs)|+118/-7|7a8d866d1c914dd70cadca0260b91c22205c2e62043af7c73d393caf429413c0|Node orchestration/query/admission/replay source tracing; no full-node execution claim|
|[crates/node/src/atomic_swap_rpc.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/atomic_swap_rpc.rs)|+11/-6|b30d67a487629f8ba4388372f0c378e91f966ffa6c6fef3a6d94b66d321213ca|Node orchestration/query/admission/replay source tracing; no full-node execution claim|
|[crates/node/src/atomic_swap_rpc_server.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/atomic_swap_rpc_server.rs)|+17/-6|e0d19d5d0f1373dc55080a4ee4a4cee23d2a079e351b698c79d8a3adb1400058|Node orchestration/query/admission/replay source tracing; no full-node execution claim|
|[crates/node/src/batch_snapshot.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/batch_snapshot.rs)|+2/-2|a962a1a1f25e028fa20df277da3e6d136c11b61507175035f562d138f4d1a5a8|Node orchestration/query/admission/replay source tracing; no full-node execution claim|
|[crates/node/src/bin/pftl_swapctl.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/bin/pftl_swapctl.rs)|+63/-15|aa09830f4bcc51da1014ee2a74aa03e09b33ae08ae1d4013d74166a0dfb7a81c|Node orchestration/query/admission/replay source tracing; no full-node execution claim|
|[crates/node/src/bin/pftl_swapd.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/bin/pftl_swapd.rs)|+8/-3|9d8737fb7626836dc3d28476ef71edfc82d5eeb7e05b1d46394e9f3a878c73f2|Node orchestration/query/admission/replay source tracing; no full-node execution claim|
|[crates/node/src/block_finality.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/block_finality.rs)|+97/-13|ec5ba09c02b59cd409ff85a5a4671af4d482be933065fb7e61e334417ef7e4fe|Node orchestration/query/admission/replay source tracing; no full-node execution claim|
|[crates/node/src/block_replay_wallet.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/block_replay_wallet.rs)|+231/-1|e17495503b650f1368ff0afe1a3f26586edba0465bed5c97a6241ecb26782766|Node orchestration/query/admission/replay source tracing; no full-node execution claim|
|[crates/node/src/consensus_artifacts.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/consensus_artifacts.rs)|+61/-3|2f15fcda29b13b22c61ee4bc91c58f6ec1b1695e0a4f38cc6ef6849b6d37623b|Node orchestration/query/admission/replay source tracing; no full-node execution claim|
|[crates/node/src/execution_actions.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/execution_actions.rs)|+61/-4|5b87e2ec4186b8e97c64af5cd424096f17692cc66b9fe2b02ec1426860a1cde0|Node orchestration/query/admission/replay source tracing; no full-node execution claim|
|[crates/node/src/fastpay_committee_prepare.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/fastpay_committee_prepare.rs)|+1/-0|4aa8c1a358457e930e846c4d6aeb7dd19e229757e48ae8b49f48444df75d5c7e|Node orchestration/query/admission/replay source tracing; no full-node execution claim|
|[crates/node/src/fastpay_recovery_node.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/fastpay_recovery_node.rs)|+284/-48|5d6b5a6f5a65e2f9a8657a395f7a2a5d8107b07ea96e126db1e287972e784ca0|Node orchestration/query/admission/replay source tracing; no full-node execution claim|
|[crates/node/src/fastpay_rpc_v2.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/fastpay_rpc_v2.rs)|+83/-22|f2cdf4730a514f454df3da36e9421f97e36058b14cac199f8ca5ef63c131de53|Node orchestration/query/admission/replay source tracing; no full-node execution claim|
|[crates/node/src/fastswap_committee_migration_tests.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/fastswap_committee_migration_tests.rs)|+1/-0|543e5c6652b119f80eee4c40e7c5a99f48fb935787c8220328219bc09d24da90|Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records|
|[crates/node/src/fastswap_service.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/fastswap_service.rs)|+238/-29|871d5d07dfa58a500fa3460cdea492dbce16025258f222077265b6acaab36e26|Node orchestration/query/admission/replay source tracing; no full-node execution claim|
|[crates/node/src/governance.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/governance.rs)|+1/-1|748a333cc478e69f4dcb2badf5eaf57436bcc1882fe948c45664737989a90588|Node orchestration/query/admission/replay source tracing; no full-node execution claim|
|[crates/node/src/lib.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/lib.rs)|+7/-6|c8f4d0da5283811d9ac7932a1823670af36d6f792c84748055c2e8c32d086ec1|Node orchestration/query/admission/replay source tracing; no full-node execution claim|
|[crates/node/src/lib_tests.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/lib_tests.rs)|+2/-0|cf30dbd088d323f00c9f9234727fcc26bcad01cec49c916bfbb6d7cee7fcfa73|Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records|
|[crates/node/src/lifecycle_queries.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/lifecycle_queries.rs)|+285/-73|75337cc556813f83946b16f1ffa3286eeb476e868bef7e13cb59c490b7d448fa|Node orchestration/query/admission/replay source tracing; no full-node execution claim|
|[crates/node/src/main_parts/certified_asset_ops.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/main_parts/certified_asset_ops.rs)|+4/-0|f771bc860c588568f09410af6562cdb667a6f035696e393c88677ff8a379df75|Node orchestration/query/admission/replay source tracing; no full-node execution claim|
|[crates/node/src/main_parts/cli_dispatch.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/main_parts/cli_dispatch.rs)|+1/-1|f3de258f183a151c7e9bef9af3ad7b4cc658bdc1ce6b24f3212235919f87e800|Node orchestration/query/admission/replay source tracing; no full-node execution claim|
|[crates/node/src/main_parts/cli_dispatch_parts/group_03.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/main_parts/cli_dispatch_parts/group_03.rs)|+37/-4|0c1d446e94bf88b8303a1370195a8c11fcc79074871c0b431e98d384872f22a9|Node orchestration/query/admission/replay source tracing; no full-node execution claim|
|[crates/node/src/main_parts/runtime_helpers.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/main_parts/runtime_helpers.rs)|+8/-8|36ce00da56f972b88ece6082ed46e8b770feb6a09f745694040f65715966d9bb|Node orchestration/query/admission/replay source tracing; no full-node execution claim|
|[crates/node/src/main_parts/tests/pq_rehearsal_issue.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/main_parts/tests/pq_rehearsal_issue.rs)|+1/-0|4e253c31bb33bf0b0736d07e8aed57c242aa6cf98b8879edf417d812fe74b705|Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records|
|[crates/node/src/main_parts/tests/private_action_six_validator_tests.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/main_parts/tests/private_action_six_validator_tests.rs)|+1/-0|ff06fa790ad216cc4a44f2f14de9d93f8150fd76586a2032b52d8e86cc3cfe7a|Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records|
|[crates/node/src/main_parts/tests/rpc_serve_request_tests.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/main_parts/tests/rpc_serve_request_tests.rs)|+6/-2|88b9ca60e6a3cbbfbbd62995c623c490ec8fc9fc5774db217724991da9b4ed72|Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records|
|[crates/node/src/mempool_admission_legacy.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/mempool_admission_legacy.rs)|+10/-9|00fbf2ab029eaf26700dcf0856f16c3c69f21d8e6bb6575a3ebd81694ee5f1c7|Node orchestration/query/admission/replay source tracing; no full-node execution claim|
|[crates/node/src/mempool_pending_view.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/mempool_pending_view.rs)|+32/-3|627ab54bced47a0d169a2647c7c63838b6c3430ba3949bac01fecb1e3304531d|Node orchestration/query/admission/replay source tracing; no full-node execution claim|
|[crates/node/src/mempool_proposals.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/mempool_proposals.rs)|+425/-35|d7c899188cb7d95401f43e6da034a801c60204c78b314341671bf49d901395e4|Node orchestration/query/admission/replay source tracing; no full-node execution claim|
|[crates/node/src/node_types.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/node_types.rs)|+4/-0|de2f66d4621ed2b7d4a7a8faa7a8a106d9d51c6256b339e7119ee1bfc8c77ab3|Node orchestration/query/admission/replay source tracing; no full-node execution claim|
|[crates/node/src/orchard_policy_actions.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/orchard_policy_actions.rs)|+49/-12|6ab4f419e56c63256909615b40095e2a81649748564003f6a08571d4b89778be|Node orchestration/query/admission/replay source tracing; no full-node execution claim|
|[crates/node/src/orchard_state_application.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/orchard_state_application.rs)|+4/-0|68f4759f6879da74fd375a34f3f6b633af1d7f3673e751061916730c201489ec|Node orchestration/query/admission/replay source tracing; no full-node execution claim|
|[crates/node/src/pftl_swap_service.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/pftl_swap_service.rs)|+115/-5|88e6d7e090808022a72646078334b20d55d1d77aff33ce7f33588aff8c44db9d|Node orchestration/query/admission/replay source tracing; no full-node execution claim|
|[crates/node/src/pq_payment_actions.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/pq_payment_actions.rs)|+2/-2|190abae08afc8250855c4b8f35d986159eb64ea3ec5793ebfd1591abd8f7de58|Node orchestration/query/admission/replay source tracing; no full-node execution claim|
|[crates/node/src/rpc_cli.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/rpc_cli.rs)|+26/-14|369f25dea7727c2ea29f6c4d4b5a54d931f1558d472e9e15f1f051f901a4038e|Node orchestration/query/admission/replay source tracing; no full-node execution claim|
|[crates/node/src/rpc_dispatch.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/rpc_dispatch.rs)|+4/-1|6bce3fb4dd9b1a6417b9ad0f849003b05fd744eb2833204fd05f977dd2002ee0|Node orchestration/query/admission/replay source tracing; no full-node execution claim|
|[crates/node/src/rpc_serve_runtime.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/rpc_serve_runtime.rs)|+3/-0|b9f18ca476faa928526350b4f922fb028d6fe6fd8d1f1ac08319b92b05a9b451|Node orchestration/query/admission/replay source tracing; no full-node execution claim|
|[crates/node/src/shielded_batch_actions.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/shielded_batch_actions.rs)|+2/-1|a7b4e5ad92e12f30f7ad5520467d21ca6c9dfeec80ed038b85c4fcbca29b0dda|Node orchestration/query/admission/replay source tracing; no full-node execution claim|
|[crates/node/src/state_commitment.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/state_commitment.rs)|+49/-0|acff1475d51a5d8c54492e6d33656daa54d0dc250deabdb0091fe8f4a98a8ea6|Node orchestration/query/admission/replay source tracing; no full-node execution claim|
|[crates/node/src/storage_commit.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/storage_commit.rs)|+49/-26|d32ea4451f9de09b96fbbe28ba113ca84a7c055819076708ef440d4f51588092|Node orchestration/query/admission/replay source tracing; no full-node execution claim|
|[crates/node/src/tests/account_tx_chunked_index.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/tests/account_tx_chunked_index.rs)|+1/-1|61e4736b5437495dd75492b63d60a850303241c3a60bc4190881901648150686|Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records|
|[crates/node/src/tests/asset_orchard_egress_policy_tests.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/tests/asset_orchard_egress_policy_tests.rs)|+11/-0|cccbfd97e8d0e100a95a5da6b8edee96fdeb90cdcc67f1c0a321bfd8621e9c8a|Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records|
|[crates/node/src/tests/asset_orchard_sound_circuits_cutover_tests.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/tests/asset_orchard_sound_circuits_cutover_tests.rs)|+1/-0|245343dd5e65da1e9c4d2b71f147d2d5deac73a46913ec356feaafd4d826ba0a|Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records|
|[crates/node/src/tests/atomic_swap_consensus.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/tests/atomic_swap_consensus.rs)|+1/-1|a39088e7707ac5692d14075076ca849f8937827517e50f16a9af59a5c663eb68|Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records|
|[crates/node/src/tests/fastpay_account_epoch.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/tests/fastpay_account_epoch.rs)|+540/-0|f3dc3877ab1bf1fe22f05ef5612a9012e1d6b230b475916434423089c0a6016d|Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records|
|[crates/node/src/tests/fastpay_commitment_versions.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/tests/fastpay_commitment_versions.rs)|+2/-0|70610fb8a1ae64e07abc15ee9f799f21b56039356a412cfd7f73d4478c1ee374|Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records|
|[crates/node/src/tests/fastpay_committee_any_size.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/tests/fastpay_committee_any_size.rs)|+4/-0|7552948fa0f00341cea38c0e7b10d8bec495b6b8411b749128887941d5ba4426|Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records|
|[crates/node/src/tests/fastpay_committee_rules_v1.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/tests/fastpay_committee_rules_v1.rs)|+3/-0|b99413012a28593fab1c35593424f6f13ad63ac3b6d9e6718daa37284f681a2e|Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records|
|[crates/node/src/tests/fastpay_non_signer_anchor.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/tests/fastpay_non_signer_anchor.rs)|+2/-0|306a11d8fb73f593a769a79c2b73255acc58261d90aea4407cbf563e9f73eed3|Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records|
|[crates/node/src/tests/fastpay_payment_safety.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/tests/fastpay_payment_safety.rs)|+26/-0|0b07f2781522b6ec74420235d754db24010c3700c95e84556534cfca8841b786|Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records|
|[crates/node/src/tests/fastpay_recovery_committee_read_tests.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/tests/fastpay_recovery_committee_read_tests.rs)|+1/-0|7bb85b6cd293eee1f825aed0ba2f2d72a065c0a63e0739c2e6ba1cc685ed5825|Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records|
|[crates/node/src/tests/governance_bft_quorum.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/tests/governance_bft_quorum.rs)|+1/-0|1978907e7892410adc846e79aa01cddad0b13e5ab7aeb8cc4316f4c1efa668fc|Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records|
|[crates/node/src/tests/governance_history_manifest_tests.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/tests/governance_history_manifest_tests.rs)|+1/-0|255897dfcfac0f71e4fd73d93cfe927010e33a563c9eaf46fe975e1efb11d682|Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records|
|[crates/node/src/tests/helpers_orchard_transfer_escrow.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/tests/helpers_orchard_transfer_escrow.rs)|+7/-0|4ed4b8e96fd6db24434d03e6d02a14f0342289322c88bef0a5fc87c340eda8c3|Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records|
|[crates/node/src/tests/mempool_admission_pending_view.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/tests/mempool_admission_pending_view.rs)|+331/-0|335b7ab463fb0e36291a26e97a1b8087243585472049406b7f95ced091fa97aa|Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records|
|[crates/node/src/tests/owned_objects_cursor_tests.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/tests/owned_objects_cursor_tests.rs)|+2/-0|a99800affe6c993133832395b184c12dd95598db70c28ed1467542430aaa670d|Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records|
|[crates/node/src/tests/owned_objects_inventory_revision_tests.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/tests/owned_objects_inventory_revision_tests.rs)|+2/-0|47072cd6fc8c90a1834f20e55ccbacbd9136617962c7001db0fcf57501e2d655|Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records|
|[crates/node/src/tests/recipient_format_activation.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/tests/recipient_format_activation.rs)|+14/-0|60e7e5ba4f1f7859078c8323133182f3526fa1aec4a7d0aa38f4c7c8f5ae8fbc|Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records|
|[crates/node/src/tests/rejected_fee_require_memo.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/tests/rejected_fee_require_memo.rs)|+1/-1|f736c4b260de1f895eb00cd3c9dd40a101bcd1f19a5bc8902412ac12160958aa|Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records|
|[crates/node/src/tests/rpc_read_summary_commit_tests.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/tests/rpc_read_summary_commit_tests.rs)|+1/-0|1ac3c5c5eaa74a379a7dab40f1b1c766dacf729ac04b2f011e1b1ada2d9402a5|Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records|
|[crates/node/src/tests/signer_committee_rotation_dry_run.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/tests/signer_committee_rotation_dry_run.rs)|+2/-0|aeae2011b72976f4bde6c107a37edb79db8c6574e222573db7eed38807f34ad5|Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records|
|[crates/node/src/tests/solana_bridge_tests.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/tests/solana_bridge_tests.rs)|+63/-0|b7f106df594b078c09ae19830053c7dfc55a57e6de3221e62f6950f2ad53caa6|Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records|
|[crates/node/src/tests/train_a_integration_tests.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/tests/train_a_integration_tests.rs)|+3/-0|cbc40a758e06745f00f3623274c3862c3e9cdcb3931f4ca9fbecac67917ac925|Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records|
|[crates/node/src/tests/train_a_review_tests.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/tests/train_a_review_tests.rs)|+2/-0|37f2e5c8c66310d32d8339bda07f9e69bbce8174221bb7a20f6ac08989220a2a|Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records|
|[crates/node/src/tests/transfer_fee_quote_pending_recipient.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/tests/transfer_fee_quote_pending_recipient.rs)|+1/-0|3c2ee3845c46c0f76f0bde11e992bb6982d080378c7e8a69306f21dfb505cbb3|Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records|
|[crates/node/src/transport_protocol.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/transport_protocol.rs)|+7/-2|6e80a0658de9849c09954627cd2f6004544824800d335cebc3ee89da78ac256b|Node orchestration/query/admission/replay source tracing; no full-node execution claim|
|[crates/node/src/validator_loop.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/validator_loop.rs)|+1/-0|92fa394e0c0af20fa1fad58f8c6c77e9cc2d446a0ece8638f6ee3e5a0f3aee0a|Node orchestration/query/admission/replay source tracing; no full-node execution claim|
|[crates/node/src/validator_signer.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/validator_signer.rs)|+1/-0|5865dec4be76a09db4113a2f96415492fe804231ce9a18f90f8f0687d19a8916|Node orchestration/query/admission/replay source tracing; no full-node execution claim|
|[crates/node/src/validator_signer_guard/tests.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/validator_signer_guard/tests.rs)|+2/-0|9efbf318faee846091cbe5148154dcecc40dcc6ed9f87d875e1e0931cb419b7c|Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records|
|[crates/node/tests/b23_facility_reads.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/tests/b23_facility_reads.rs)|+1/-0|f469ab269b210b5aa3f53f1ef7e59bcaf00490b7f020707920490b980c4a773c|Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records|
|[crates/node/tests/fastpay_default_rpc.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/tests/fastpay_default_rpc.rs)|+445/-4|8683960157a7db69ca5653f8d87c2100c233a42e5eb2f4f9c9f29d39a532f9ef|Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records|
|[crates/node/tests/fastswap_local_six.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/tests/fastswap_local_six.rs)|+1/-0|cd36cdaddf288d9dbf0a8b589f6f1a364b25671ccf13b4c3d28048dda8af44bf|Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records|
|[crates/node/tests/validator_signer_six_chain.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/tests/validator_signer_six_chain.rs)|+2/-0|85d7d7f1d80e4e0eff96f6805a5c524c6c36ce1985ce7ca771edde4d44951a99|Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records|
|[crates/rpc_sdk/Cargo.toml](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/rpc_sdk/Cargo.toml)|+12/-0|019a819d0ab4313595c47a4605d53d9896068ade9b2905c2a56a5df90c9063bd|SDK/client signing, response and schema compatibility tracing; focused native/JS coverage|
|[crates/rpc_sdk/src/atomic_swap_response_validation.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/rpc_sdk/src/atomic_swap_response_validation.rs)|+8/-1|644932f0118371b4c2d297d25a0f8773b7c881254a4cf68b85767e8044235cc8|SDK/client signing, response and schema compatibility tracing; focused native/JS coverage|
|[crates/rpc_sdk/src/atomic_swap_wallet.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/rpc_sdk/src/atomic_swap_wallet.rs)|+35/-21|5812c37b1d4aa0a12556e109c2b721165974ec414d1964f863ed1b695bf9820e|SDK/client signing, response and schema compatibility tracing; focused native/JS coverage|
|[crates/rpc_sdk/src/atomic_swap_wallet_tests.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/rpc_sdk/src/atomic_swap_wallet_tests.rs)|+32/-0|05b86214314d8f4a340815940a1f6a75f1223470818cacec342924d9757cc517|Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records|
|[crates/rpc_sdk/src/bin/root_account.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/rpc_sdk/src/bin/root_account.rs)|+236/-0|f79c52b71ee4d5f907b6e02918739f8262fe166080c971364659611fac4e9d4f|SDK/client signing, response and schema compatibility tracing; focused native/JS coverage|
|[crates/rpc_sdk/src/fastswap_signing.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/rpc_sdk/src/fastswap_signing.rs)|+118/-112|3702325615472300fd26690525e5b2d0e9de71adfe0c258130653bba9e79face|SDK/client signing, response and schema compatibility tracing; focused native/JS coverage|
|[crates/rpc_sdk/src/lib.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/rpc_sdk/src/lib.rs)|+3/-0|386c65dae707eaef3cf9751fc09e078926f786811910e1f92e7b4d52b57e91e3|SDK/client signing, response and schema compatibility tracing; focused native/JS coverage|
|[crates/rpc_sdk/src/main.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/rpc_sdk/src/main.rs)|+127/-24|3163fd230d224e610493f786780335a5eccfe90164843c414cede226ab854ad3|SDK/client signing, response and schema compatibility tracing; focused native/JS coverage|
|[crates/rpc_sdk/src/owned_certificate_tests.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/rpc_sdk/src/owned_certificate_tests.rs)|+1/-0|9ad2ad18df7054d3be10af3575fbe21937e79f075dff6194aad617cda7745661|Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records|
|[crates/rpc_sdk/src/owned_recovery_capabilities_tests.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/rpc_sdk/src/owned_recovery_capabilities_tests.rs)|+1/-0|efa58aa8ef4e8e8d86c3aa7fb3c93bfa9d0dba1f83420bbf60a3087d970d5891|Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records|
|[crates/rpc_sdk/src/owned_recovery_status_tests.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/rpc_sdk/src/owned_recovery_status_tests.rs)|+1/-0|e53b8ad154dd61292bbb7874690b8cb94d0f7b6c9f12653f6462184b96d6b86a|Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records|
|[crates/rpc_sdk/src/protocol_requests.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/rpc_sdk/src/protocol_requests.rs)|+29/-9|0f2d19e66bf3c6e8143b64167cf108cba3f97d0a229248fb3efba9c40d792924|SDK/client signing, response and schema compatibility tracing; focused native/JS coverage|
|[crates/rpc_sdk/src/response_validation.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/rpc_sdk/src/response_validation.rs)|+95/-18|5fee4642ecc49946fdcf09ec1f0cb1d1c7edec1120c4756faed2c9d37828ca45|SDK/client signing, response and schema compatibility tracing; focused native/JS coverage|
|[crates/rpc_sdk/src/response_validation_tests.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/rpc_sdk/src/response_validation_tests.rs)|+2/-0|590f8ddeaca1ddf2ea7dcc18be4dc1b742b4cfe29808672be5fe066ca2aa5740|Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records|
|[crates/rpc_sdk/src/root_accounts.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/rpc_sdk/src/root_accounts.rs)|+525/-0|f2fd7641ab10474d264f54285c26412e45d27aa7615ba2f4b83c193de7eb40b4|SDK/client signing, response and schema compatibility tracing; focused native/JS coverage|
|[crates/rpc_sdk/src/wallet_sdk.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/rpc_sdk/src/wallet_sdk.rs)|+285/-180|fcbf50cf9707c44f255dbe49b92670b676886cdda2694eb1954e76de0280a89d|SDK/client signing, response and schema compatibility tracing; focused native/JS coverage|
|[crates/rpc_sdk/tests/cli_owned_certificate.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/rpc_sdk/tests/cli_owned_certificate.rs)|+1/-0|57440badd8f3bae2ab820f4b6e19ec9794ea260c4d568c0f14635848958ddbf4|Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records|
|[crates/rpc_sdk/tests/root_accounts.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/rpc_sdk/tests/root_accounts.rs)|+244/-0|d5ef0f998f6de8f9cfce4e97ae3c69b7ef50f4ebbcdfafa0992e1c436af9a29d|Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records|
|[crates/state_engine/src/codec.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/state_engine/src/codec.rs)|+2/-2|123e8f78ec811f164ae9c9ec3b54548dd26652f00e3b90775f4c8a8e004acd4c|File-handle/locking lifetime diff inspection; no independent Linux or crash execution|
|[crates/state_engine/src/migrate.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/state_engine/src/migrate.rs)|+1/-2|5f8229cf7cdd6f8ebba2969087cbb876257fef08bb9a79c7f2c8b206fddda271|File-handle/locking lifetime diff inspection; no independent Linux or crash execution|
|[crates/state_engine/src/pack.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/state_engine/src/pack.rs)|+8/-6|1aa24208aea37e702e7c196586ebee760c3a56e973a037a65bdf66ce5058b2cc|File-handle/locking lifetime diff inspection; no independent Linux or crash execution|
|[crates/state_engine/src/resources.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/state_engine/src/resources.rs)|+35/-0|f4e9293c6fd1a708025927bdbb9032ed13dd9ed9d3368cd416938f2d54c621ad|File-handle/locking lifetime diff inspection; no independent Linux or crash execution|
|[crates/state_engine/src/store.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/state_engine/src/store.rs)|+65/-45|43a20c15249f4ddc370e3513489b411be0951ad06522d32368d8e37c37f90b9d|File-handle/locking lifetime diff inspection; no independent Linux or crash execution|
|[crates/state_engine/src/tree.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/state_engine/src/tree.rs)|+8/-7|e6ddb8fb0ee3246c90a784968f4a1fcd8a619b43511d99b3298d1c8756b7f6d2|File-handle/locking lifetime diff inspection; no independent Linux or crash execution|
|[crates/storage/src/fastswap_store.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/storage/src/fastswap_store.rs)|+9/-2|9c50115f64a986f683b36465dd82b815b9132ef7b9aec2dd6be41373725b1464|Ancillary adapter/storage/fixture diff inspection; no independent system-level execution claim|
|[crates/storage/src/transactional.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/storage/src/transactional.rs)|+1/-0|cb398990019854e4da9d0dd6457d9004c552f78325f7d2bb65d62e98d57fded8|Ancillary adapter/storage/fixture diff inspection; no independent system-level execution claim|
|[crates/types/Cargo.toml](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/types/Cargo.toml)|+1/-0|771ed9da24dfee6f93acea63267535ba8c09785f150975bb6bea8021113a481d|Identity, signing, data-model and compatibility diff inspection; selected native controls|
|[crates/types/src/account_owned_asset_types.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/types/src/account_owned_asset_types.rs)|+62/-2|046e59841c5bce275b450f91dcbe09cb563e7d20b8a3aa3196d3f788ee71bda7|Identity, signing, data-model and compatibility diff inspection; selected native controls|
|[crates/types/src/core_chain.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/types/src/core_chain.rs)|+32/-0|a6a8489854c4fe5fa32075a1afdd7342a205d0d65b7fcbdf7a079af2ead231b9|Identity, signing, data-model and compatibility diff inspection; selected native controls|
|[crates/types/src/fastpay_recovery_types.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/types/src/fastpay_recovery_types.rs)|+32/-0|47a4795d9ef01abbb47a9f9f832281f9d8dbfc16b52600f8643ce7ccc23673fe|Identity, signing, data-model and compatibility diff inspection; selected native controls|
|[crates/types/src/fastswap_types.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/types/src/fastswap_types.rs)|+29/-0|0099b5c06abdb46c3ca523d0e857569c72aecaf80cc6873b03a831811f373c1a|Identity, signing, data-model and compatibility diff inspection; selected native controls|
|[crates/types/src/fx_fix_types.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/types/src/fx_fix_types.rs)|+18/-3|8ca0b0153c8ca1894cfac0470a2c6a03bdf95055835b0eae1daf555dc602a620|Identity, signing, data-model and compatibility diff inspection; selected native controls|
|[crates/types/src/lib.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/types/src/lib.rs)|+2/-0|c7ccb91d8822dca57367e0a4f033238f98d6782fd9e67b7f3d68136101978ced|Identity, signing, data-model and compatibility diff inspection; selected native controls|
|[crates/types/src/market_nav_asset_types.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/types/src/market_nav_asset_types.rs)|+25/-0|0ea1afc7d6e0e8978eaf9147843c26f5a79b07742719b566c17452e8a845e18b|Identity, signing, data-model and compatibility diff inspection; selected native controls|
|[crates/types/src/root_accounts.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/types/src/root_accounts.rs)|+64/-0|a498413a17bcc2498377485c4105b865aacb7e89dec68efddd07913e1ec17584|Identity, signing, data-model and compatibility diff inspection; selected native controls|
|[crates/types/src/root_accounts/address.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/types/src/root_accounts/address.rs)|+97/-0|afa6a98d142816706c7c919e877cd3c3733588771eb166dca018a1e964096ae4|Identity, signing, data-model and compatibility diff inspection; selected native controls|
|[crates/types/src/tests.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/types/src/tests.rs)|+2/-0|356b218a582b72e09e3a0523392c97404d9e6fe13854d806f57f21196f80e922|Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records|
|[crates/types/src/transactions_mempool_receipts.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/types/src/transactions_mempool_receipts.rs)|+260/-44|d23acc322863e4f9862202aba989491dd2fc06f12113edd43c75a752567fbed5|Identity, signing, data-model and compatibility diff inspection; selected native controls|
|[crates/types/src/transactions_validation_helpers.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/types/src/transactions_validation_helpers.rs)|+9/-0|0c1ef775fc798f17561d294455569f372e8d4ed86aa37338baafab92a2fda79f|Identity, signing, data-model and compatibility diff inspection; selected native controls|
|[docs/integrate/fastpay-for-agents.md](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/docs/integrate/fastpay-for-agents.md)|+23/-0|eb49b674056f6cca5ff7b9832bdcbe071ccb968ba510f2fbb8bf9d221d77e882|Documentation/CI contract comparison; author claims kept separate|
|[docs/status/OPEN-SOURCE-PROOF-PUBLIC-INPUT-INVENTORY-20260716.json](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/docs/status/OPEN-SOURCE-PROOF-PUBLIC-INPUT-INVENTORY-20260716.json)|+4/-4|abe16d2f56622b50b4a4fc9ae90555e48d9dd48f68a4993d6cdee84db440fad4|Documentation/CI contract comparison; author claims kept separate|
|[python/postfiat_rpc/operation_schemas.json](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/python/postfiat_rpc/operation_schemas.json)|+20/-0|81ad0305c471421382f2aaf9b62c355b30c2ebe8ce0cf9995606ada7f82d94ec|SDK/client signing, response and schema compatibility tracing; focused native/JS coverage|
|[scripts/test-appointed-account-kinds](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/scripts/test-appointed-account-kinds)|+58/-0|088c70edd0a4a7d259be2cea671f0d47b28e17f941ac29a25897ed4240186d33|Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records|
|[scripts/test-root-account-wallet-cli](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/scripts/test-root-account-wallet-cli)|+122/-0|aaac65de1d9ba75038492244bdde5e3b2a2d9fab4baeccca94e178ed1cbeb54a|Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records|
|[scripts/test-root-request-size-limits](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/scripts/test-root-request-size-limits)|+108/-0|3027081c6019b28642b3d42e1025d38feb97e83e50fd0db7401f2c6aa25f909d|Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records|
|[third_party/fips204/src/lib.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/third_party/fips204/src/lib.rs)|+4/-3|22d4c473417b1dd9af1ddc0facbc2908b223d3c721a2bea0e7f581f77c92a9c8|Identity, signing, data-model and compatibility diff inspection; selected native controls|
|[third_party/fips205/src/lib.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/third_party/fips205/src/lib.rs)|+2/-1|5a7fbc718de3369b146f3ae165078ca79b60ff8e0fbb6de623a41499df924968|Identity, signing, data-model and compatibility diff inspection; selected native controls|
|[tools/x402-facilitator/fastpay-rpc-v2.js](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/tools/x402-facilitator/fastpay-rpc-v2.js)|+11/-7|f76507561a370fba0e5e12c1f7501f3d698b72aef52888b1fed98decb7e453c4|SDK/client signing, response and schema compatibility tracing; focused native/JS coverage|
|[tools/x402-facilitator/package.json](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/tools/x402-facilitator/package.json)|+1/-1|a4efb22238b5dbfdfe6cbfbc68d6987ed5bf894f98d10438ba0427b3a0b92425|SDK/client signing, response and schema compatibility tracing; focused native/JS coverage|
|[tools/x402-facilitator/test_request_size_limits.js](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/tools/x402-facilitator/test_request_size_limits.js)|+27/-0|ad06a1ec1af803b57cd91218678b80f3d3904cdd30cd6c5f72ce22a9569f2eed|Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records|

## Self-contained replay bundle

<!-- BEGIN REPLAY_BUNDLE -->
```json
{
  "head": "69f7347a5ba39b77a3129b8dae9512f35a35a3a2",
  "base": "3e0eeaffd1edcbb87d14749c0d1d11904a9c031c",
  "createdAt": "2026-12-06T14:55:24.674649+00:00",
  "review": "Independent review of goodalexander's PR at **69f7347a5ba39b77a3129b8dae9512f35a35a3a2**, against **3e0eeaffd1edcbb87d14749c0d1d11904a9c031c**. This is a COMMENT review, not implementation ownership or approval. Prepared with OpenAI Codex assistance; the implementation and its existing tests are the author's work. The additional synthetic controls and findings below are this review's contribution.\n\n### 1. [P2] The typed fee-quote decoder rejects the prepaid replacement quote accepted by its validator\n\nThe node explicitly emits `minimum_fee: 0` when a root control can consume the account's free edit ([lifecycle_queries.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/lifecycle_queries.rs#L2730)). This PR correspondingly permits zero for `replace_everyday_key` in [validate_asset_fee_quote_result](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/rpc_sdk/src/response_validation.rs#L1159), but the existing [decode_asset_fee_quote_summary](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/rpc_sdk/src/protocol_response_helpers.rs#L530) still unconditionally reads `minimum_fee` through `nonzero_u64_field` at line 547.\n\nReproduced against the real pinned SDK with a response-shaped fixture and real ML-DSA-87 consent: a paid replacement quote passes both APIs; changing only the quoted fee to zero passes `validate_response_kind(AssetFeeQuote)` but makes the typed decoder return `InvalidResult { field: \"minimum_fee\", message: \"expected nonzero unsigned integer value\" }`. A separate normative test expecting successful zero-fee decoding fails with exit 101. These are offline SDK calls, not a claim of a live RPC capture.\n\nClients using the typed helper cannot consume the new prepaid quote. Read the already-validated fee as an unsigned integer, or apply the same operation-specific zero-fee rule in both layers, and retain a negative test for zero on ordinary paid operations.\n\n### 2. [P2] FastPay guard quotes are absent from SDK response validation\n\nThe feature-gated [asset-kind allowlist](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/rpc_sdk/src/response_validation.rs#L4418) adds appointment, replacement, and protection funding, but omits `set_fastpay_guard`. Both zero-fee and paid guard quote fixtures therefore fail with `transaction_kind: expected supported asset transaction kind`.\n\nThe stronger independent control first signs a disposable guard-enable transaction through the actual root SDK and obtains an accepted receipt from `execute_asset_transaction`, then feeds its operation into the SDK's fee-quote decoder: native execution accepts the prepaid edit, while SDK decoding rejects its kind. This is a synthetic in-memory ledger, with no production keys or transfers.\n\nAdding only the kind is incomplete: [response_account_algorithm](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/rpc_sdk/src/response_validation.rs#L3734) classifies only appointment/replacement as ROOT, and the quote/unsigned fee exception only recognizes replacement. Guard enable is also a prepaid-capable root operation. Align kind recognition, ROOT signer classification, and prepaid fee handling with the node/types contract; test paid enable/disable and prepaid enable in both quote and unsigned-envelope responses. The missing kind is reproduced; the downstream signer/fee gaps are source-traced consequences, not separately claimed successful end-to-end RPC executions.\n\n### Coverage and independently executed controls\n\nThe complete inventory contains 176 changed files. I traced stable root identity and canonical addressing; permanent everyday-key ownership and exclusive epoch intervals; current versus certified-historical FastPay/FastSwap authorization; recovery/cancellation cutoffs; root and everyday sequence separation; protective mempool ordering and pending-view invalidation; signing and restore domains; offline CLI file handling; SDK/query ownership; state commitment and compatibility branches. The accompanying report maps every changed file and coverage area to pinned source, hashes, evidence, and limitations. The state-engine/file-lock changes were inspected as part of this diff, without re-claiming the separate keyed-ledger review or PR567/568 work.\n\nOn unchanged upstream source: SDK root integration **2 passed**; owned-transfer recovery **34 passed**; root-profile FastSwap **6 passed** and bridge **5 passed**; restore vector **1 passed**; feature-disabled types **302 passed, 1 ignored**. The x402 frame-limit script exited 0. Two early filters selected zero tests and are explicitly counted only as compilation, not validation.\n\nOriginal out-of-tree Rust controls exercise real root appointment, protection funding, replacement and guard execution; exclusive and same-height epoch boundaries; permanent key index/reuse; ten tampered-key/epoch/envelope rejection cases with unchanged ledger assertions and a valid-current-key positive control; restore/consent/lane domain separation; and omission of optional root fields in legacy-profile serialization. The report preserves fixture-development failures as well as corrected runs. A diagnostic matrix reproduces both SDK findings; a passing diagnostic means the defects were reproduced, not fixed.\n\nLimits: focused native library/integration execution on macOS; no full node build, Linux file-lock/crash campaign, multi-validator network, live RPC, historical archive, production performance, or exhaustive security proof. Node/mempool/recovery orchestration outside those native tests is source-reviewed. Author-reported archive and hosted CI results are not presented as independent runs. The report includes exact commands, raw output with local-path-only redactions, exit codes, original sources, and an executable replay that leaves the reviewed source unchanged.\n",
  "reviewProof": {
    "observedAt": "2026-12-06T14:55:19.501753+00:00",
    "anonymous": true,
    "authorizationHeaderSent": false,
    "redirectsDisabled": true,
    "httpStatus": 200,
    "apiUrl": "https://api.github.com/repos/postfiatorg/postfiatl1v2/pulls/556/reviews/6211320450",
    "url": "https://github.com/postfiatorg/postfiatl1v2/pull/556#pullrequestreview-6211320450",
    "reviewId": 6211320450,
    "state": "COMMENTED",
    "head": "69f7347a5ba39b77a3129b8dae9512f35a35a3a2",
    "author": "citadelculture",
    "body": "Independent review of goodalexander's PR at **69f7347a5ba39b77a3129b8dae9512f35a35a3a2**, against **3e0eeaffd1edcbb87d14749c0d1d11904a9c031c**. This is a COMMENT review, not implementation ownership or approval. Prepared with OpenAI Codex assistance; the implementation and its existing tests are the author's work. The additional synthetic controls and findings below are this review's contribution.\n\n### 1. [P2] The typed fee-quote decoder rejects the prepaid replacement quote accepted by its validator\n\nThe node explicitly emits `minimum_fee: 0` when a root control can consume the account's free edit ([lifecycle_queries.rs](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/lifecycle_queries.rs#L2730)). This PR correspondingly permits zero for `replace_everyday_key` in [validate_asset_fee_quote_result](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/rpc_sdk/src/response_validation.rs#L1159), but the existing [decode_asset_fee_quote_summary](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/rpc_sdk/src/protocol_response_helpers.rs#L530) still unconditionally reads `minimum_fee` through `nonzero_u64_field` at line 547.\n\nReproduced against the real pinned SDK with a response-shaped fixture and real ML-DSA-87 consent: a paid replacement quote passes both APIs; changing only the quoted fee to zero passes `validate_response_kind(AssetFeeQuote)` but makes the typed decoder return `InvalidResult { field: \"minimum_fee\", message: \"expected nonzero unsigned integer value\" }`. A separate normative test expecting successful zero-fee decoding fails with exit 101. These are offline SDK calls, not a claim of a live RPC capture.\n\nClients using the typed helper cannot consume the new prepaid quote. Read the already-validated fee as an unsigned integer, or apply the same operation-specific zero-fee rule in both layers, and retain a negative test for zero on ordinary paid operations.\n\n### 2. [P2] FastPay guard quotes are absent from SDK response validation\n\nThe feature-gated [asset-kind allowlist](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/rpc_sdk/src/response_validation.rs#L4418) adds appointment, replacement, and protection funding, but omits `set_fastpay_guard`. Both zero-fee and paid guard quote fixtures therefore fail with `transaction_kind: expected supported asset transaction kind`.\n\nThe stronger independent control first signs a disposable guard-enable transaction through the actual root SDK and obtains an accepted receipt from `execute_asset_transaction`, then feeds its operation into the SDK's fee-quote decoder: native execution accepts the prepaid edit, while SDK decoding rejects its kind. This is a synthetic in-memory ledger, with no production keys or transfers.\n\nAdding only the kind is incomplete: [response_account_algorithm](https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/rpc_sdk/src/response_validation.rs#L3734) classifies only appointment/replacement as ROOT, and the quote/unsigned fee exception only recognizes replacement. Guard enable is also a prepaid-capable root operation. Align kind recognition, ROOT signer classification, and prepaid fee handling with the node/types contract; test paid enable/disable and prepaid enable in both quote and unsigned-envelope responses. The missing kind is reproduced; the downstream signer/fee gaps are source-traced consequences, not separately claimed successful end-to-end RPC executions.\n\n### Coverage and independently executed controls\n\nThe complete inventory contains 176 changed files. I traced stable root identity and canonical addressing; permanent everyday-key ownership and exclusive epoch intervals; current versus certified-historical FastPay/FastSwap authorization; recovery/cancellation cutoffs; root and everyday sequence separation; protective mempool ordering and pending-view invalidation; signing and restore domains; offline CLI file handling; SDK/query ownership; state commitment and compatibility branches. The accompanying report maps every changed file and coverage area to pinned source, hashes, evidence, and limitations. The state-engine/file-lock changes were inspected as part of this diff, without re-claiming the separate keyed-ledger review or PR567/568 work.\n\nOn unchanged upstream source: SDK root integration **2 passed**; owned-transfer recovery **34 passed**; root-profile FastSwap **6 passed** and bridge **5 passed**; restore vector **1 passed**; feature-disabled types **302 passed, 1 ignored**. The x402 frame-limit script exited 0. Two early filters selected zero tests and are explicitly counted only as compilation, not validation.\n\nOriginal out-of-tree Rust controls exercise real root appointment, protection funding, replacement and guard execution; exclusive and same-height epoch boundaries; permanent key index/reuse; ten tampered-key/epoch/envelope rejection cases with unchanged ledger assertions and a valid-current-key positive control; restore/consent/lane domain separation; and omission of optional root fields in legacy-profile serialization. The report preserves fixture-development failures as well as corrected runs. A diagnostic matrix reproduces both SDK findings; a passing diagnostic means the defects were reproduced, not fixed.\n\nLimits: focused native library/integration execution on macOS; no full node build, Linux file-lock/crash campaign, multi-validator network, live RPC, historical archive, production performance, or exhaustive security proof. Node/mempool/recovery orchestration outside those native tests is source-reviewed. Author-reported archive and hosted CI results are not presented as independent runs. The report includes exact commands, raw output with local-path-only redactions, exit codes, original sources, and an executable replay that leaves the reviewed source unchanged.\n",
    "bodyBytes": 6014,
    "bodySha256": "e057f6da6a4556ca4cb3cbf1edbae981bee05876122ac97bb768ac3843f2c2e8"
  },
  "sourceAudit": {
    "head": "69f7347a5ba39b77a3129b8dae9512f35a35a3a2",
    "base": "3e0eeaffd1edcbb87d14749c0d1d11904a9c031c",
    "statusPorcelain": "",
    "files": [
      {
        "path": ".github/workflows/rust-ci.yml",
        "bytes": 20221,
        "lines": 418,
        "sha256": "d57853e3855d7ed4966fcf7def347cef1b40742372224b2199791618a0060d63",
        "added": "12",
        "deleted": "0",
        "coverage": "Documentation/CI contract comparison; author claims kept separate",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/.github/workflows/rust-ci.yml",
        "changedHunkLines": [
          29
        ]
      },
      {
        "path": "Cargo.lock",
        "bytes": 147535,
        "lines": 6252,
        "sha256": "7b2bbd84b857a9964181a8230a0cb7f64d5d91902b852559539696c5fb2c9c2f",
        "added": "57",
        "deleted": "6",
        "coverage": "Dependency/feature diff inspection; lock/toolchain compilation evidence",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/Cargo.lock",
        "changedHunkLines": [
          744,
          906,
          1126,
          1277,
          1378,
          1926,
          1947,
          3058,
          3460,
          3516,
          3524,
          3526,
          3536,
          4047,
          4421
        ]
      },
      {
        "path": "crates/bench_harness/src/bin/postfiat_storage_corpus_batches.rs",
        "bytes": 7893,
        "lines": 234,
        "sha256": "f7bbefbe28fd5457c98d4e6456e2e4807237ad6c82dc8590ffed1b5215fcc627",
        "added": "1",
        "deleted": "0",
        "coverage": "Ancillary adapter/storage/fixture diff inspection; no independent system-level execution claim",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/bench_harness/src/bin/postfiat_storage_corpus_batches.rs",
        "changedHunkLines": [
          156
        ]
      },
      {
        "path": "crates/bench_harness/src/main.rs",
        "bytes": 19688,
        "lines": 548,
        "sha256": "5cd610de4114c471f03284537ee9dc18ead8d49356f4b377cf520ff4f6ff1481",
        "added": "1",
        "deleted": "0",
        "coverage": "Ancillary adapter/storage/fixture diff inspection; no independent system-level execution claim",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/bench_harness/src/main.rs",
        "changedHunkLines": [
          249
        ]
      },
      {
        "path": "crates/consensus_cobalt/examples/support/atomic_swap_batch.rs",
        "bytes": 5216,
        "lines": 135,
        "sha256": "6fd2118f30d34aa8fa963a1df5dff9c5a1e7054b553038efe964f67baaf5a863",
        "added": "1",
        "deleted": "0",
        "coverage": "Ancillary adapter/storage/fixture diff inspection; no independent system-level execution claim",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/consensus_cobalt/examples/support/atomic_swap_batch.rs",
        "changedHunkLines": [
          102
        ]
      },
      {
        "path": "crates/crypto_provider/Cargo.toml",
        "bytes": 1081,
        "lines": 33,
        "sha256": "960c8e6adadf28a6951f699373f282f2287911f05e5c95f4e1657bebe0af58cd",
        "added": "4",
        "deleted": "2",
        "coverage": "Identity, signing, data-model and compatibility diff inspection; selected native controls",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/crypto_provider/Cargo.toml",
        "changedHunkLines": [
          14,
          17,
          25
        ]
      },
      {
        "path": "crates/crypto_provider/src/signature.rs",
        "bytes": 27994,
        "lines": 784,
        "sha256": "5284ea7780811e7e32440be10ef56d287a480ca7c47c554393e1675974c622a9",
        "added": "40",
        "deleted": "27",
        "coverage": "Identity, signing, data-model and compatibility diff inspection; selected native controls",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/crypto_provider/src/signature.rs",
        "changedHunkLines": [
          14,
          17,
          19,
          22,
          150,
          486,
          495,
          579,
          580,
          675,
          684,
          696,
          708,
          717,
          722,
          732,
          742,
          755,
          757,
          765
        ]
      },
      {
        "path": "crates/crypto_provider/src/signature/tests.rs",
        "bytes": 35856,
        "lines": 993,
        "sha256": "e74d551e0c12802e72c569f24987fc477d3d8582d3f4267d34474d0641342199",
        "added": "27",
        "deleted": "14",
        "coverage": "Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/crypto_provider/src/signature/tests.rs",
        "changedHunkLines": [
          59,
          109,
          789,
          797,
          802,
          838,
          840,
          843,
          855,
          862,
          864,
          866,
          876,
          880,
          923
        ]
      },
      {
        "path": "crates/execution/Cargo.toml",
        "bytes": 907,
        "lines": 28,
        "sha256": "132b96910a83cf6f202ca8e7fec09543680d1aca7212a0dc53ecda0c76ddb228",
        "added": "1",
        "deleted": "0",
        "coverage": "Authorization/execution path tracing; native recovery and root-control/fastswap coverage where recorded",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/Cargo.toml",
        "changedHunkLines": [
          14
        ]
      },
      {
        "path": "crates/execution/src/account_profile_tests.rs",
        "bytes": 23972,
        "lines": 576,
        "sha256": "3c14982a440b30ffdc15873646a40568cdf65d51b78e0d48cbcd6998617bfe6b",
        "added": "576",
        "deleted": "0",
        "coverage": "Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/account_profile_tests.rs",
        "changedHunkLines": [
          1
        ]
      },
      {
        "path": "crates/execution/src/atomic_swap_execution_tests.rs",
        "bytes": 42766,
        "lines": 1134,
        "sha256": "d0fb9d47852c3334efd83a99a2c67c4dfff0aefa5f9cb7055bd20bb4f4f2e409",
        "added": "43",
        "deleted": "47",
        "coverage": "Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/atomic_swap_execution_tests.rs",
        "changedHunkLines": [
          32,
          39,
          45,
          48,
          54,
          57,
          71,
          75,
          154,
          159,
          173,
          178,
          183,
          192,
          202,
          375,
          384,
          480,
          497,
          504,
          511,
          518,
          526,
          542,
          572,
          578,
          600,
          608,
          616,
          838
        ]
      },
      {
        "path": "crates/execution/src/atomic_swap_hashing_tests.rs",
        "bytes": 10236,
        "lines": 255,
        "sha256": "c17b0177470eb558af6eed557e9ec8f74beb5e06059ccb3bda352015b7dce3fc",
        "added": "3",
        "deleted": "2",
        "coverage": "Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/atomic_swap_hashing_tests.rs",
        "changedHunkLines": [
          199,
          203
        ]
      },
      {
        "path": "crates/execution/src/b23_facility_atomic_tests.rs",
        "bytes": 16899,
        "lines": 466,
        "sha256": "a6698234ee9246a0e88d647cc6e5bd663b8d5f83e6f5bdd38e74728dc9d6b59c",
        "added": "22",
        "deleted": "22",
        "coverage": "Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/b23_facility_atomic_tests.rs",
        "changedHunkLines": [
          154,
          166,
          169,
          175,
          178,
          192,
          195,
          273,
          278,
          292,
          295,
          297,
          300,
          302,
          311,
          335
        ]
      },
      {
        "path": "crates/execution/src/b23_facility_revision3_tests.rs",
        "bytes": 23525,
        "lines": 655,
        "sha256": "fe26d6e7ad67e47cbe5697736d756f7f5b94be44c11f0137874d9c852cece7bb",
        "added": "8",
        "deleted": "7",
        "coverage": "Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/b23_facility_revision3_tests.rs",
        "changedHunkLines": [
          212,
          346,
          353,
          359,
          363,
          565
        ]
      },
      {
        "path": "crates/execution/src/b23_facility_tests.rs",
        "bytes": 41269,
        "lines": 1170,
        "sha256": "ef9b79b0f5da7d03ba9707f5603087679ec5dc213067150ec8745ae03e5f4b69",
        "added": "24",
        "deleted": "22",
        "coverage": "Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/b23_facility_tests.rs",
        "changedHunkLines": [
          1,
          28,
          30,
          35,
          219,
          226,
          232,
          236,
          277,
          284,
          290,
          294,
          341,
          374,
          513,
          569,
          866,
          1108,
          1125
        ]
      },
      {
        "path": "crates/execution/src/bridge_governance_execution_tests.rs",
        "bytes": 82542,
        "lines": 1984,
        "sha256": "2592829f616f27bc5ebe456453636f90aeb61f3467dbc5876f89b6ea30091279",
        "added": "42",
        "deleted": "42",
        "coverage": "Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/bridge_governance_execution_tests.rs",
        "changedHunkLines": [
          133,
          135,
          424,
          427,
          431,
          810,
          813,
          817,
          1060,
          1063,
          1066,
          1359,
          1364,
          1369,
          1677,
          1680,
          1683,
          1688,
          1884,
          1887,
          1928,
          1930,
          1941,
          1946
        ]
      },
      {
        "path": "crates/execution/src/core_asset_execution_tests.rs",
        "bytes": 137289,
        "lines": 3423,
        "sha256": "f23c01901b6c5eb219105f401618e60ad8427f1e69ccda76bb77a09d5444234e",
        "added": "113",
        "deleted": "111",
        "coverage": "Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/core_asset_execution_tests.rs",
        "changedHunkLines": [
          208,
          359,
          363,
          370,
          375,
          380,
          936,
          962,
          1036,
          1039,
          1172,
          1191,
          1233,
          1240,
          1247,
          1251,
          1290,
          1297,
          1305,
          1309,
          1323,
          1330,
          1336,
          1340,
          1346,
          1381,
          1388,
          1394,
          1398,
          1439,
          1446,
          1452,
          1456,
          1497,
          1504,
          1510,
          1514,
          1723,
          1726,
          1760,
          1763,
          1782,
          1785,
          1823,
          1827,
          1831,
          1836,
          1841,
          1938,
          1942,
          1946,
          1951,
          1956,
          2050,
          2054,
          2058,
          2063,
          2068,
          2173,
          2177,
          2181,
          2186,
          2191,
          2269,
          2272,
          2287,
          2292,
          2328,
          2342,
          2346,
          2351,
          2356,
          2599,
          2603,
          2607,
          2612,
          2617,
          2910,
          2913,
          2916,
          2921,
          3005,
          3008,
          3011,
          3016
        ]
      },
      {
        "path": "crates/execution/src/entrypoints.rs",
        "bytes": 96224,
        "lines": 2691,
        "sha256": "c6e845e05352c363a25735c6e6025f572e624881a815536e3757fff4d7c05259",
        "added": "233",
        "deleted": "124",
        "coverage": "Authorization/execution path tracing; native recovery and root-control/fastswap coverage where recorded",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/entrypoints.rs",
        "changedHunkLines": [
          177,
          258,
          265,
          306,
          319,
          337,
          342,
          368,
          481,
          649,
          651,
          667,
          670,
          734,
          777,
          1116,
          1122,
          1142,
          1144,
          1195,
          1217,
          1227,
          1237,
          1246,
          1272,
          1299,
          1306,
          1331,
          1466,
          1534,
          1579,
          1590,
          1675,
          1693,
          1905,
          1908,
          1961,
          1983,
          2141,
          2144,
          2197,
          2219,
          2381,
          2439,
          2461,
          2655,
          2661
        ]
      },
      {
        "path": "crates/execution/src/external_lane_release.rs",
        "bytes": 72956,
        "lines": 1927,
        "sha256": "59c08584b1562a813c51fd4d771115392fdf6807f9651ab1ba44e70cbc8995d3",
        "added": "84",
        "deleted": "1",
        "coverage": "Authorization/execution path tracing; native recovery and root-control/fastswap coverage where recorded",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/external_lane_release.rs",
        "changedHunkLines": [
          642,
          926,
          1700
        ]
      },
      {
        "path": "crates/execution/src/fastlane_primary.rs",
        "bytes": 40467,
        "lines": 965,
        "sha256": "2ba3269fc1ceede5ff4db2308a4fae51e83ff49911cf154c92f0bc2a5058da64",
        "added": "53",
        "deleted": "6",
        "coverage": "Authorization/execution path tracing; native recovery and root-control/fastswap coverage where recorded",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/fastlane_primary.rs",
        "changedHunkLines": [
          1,
          181,
          198,
          321,
          352,
          382,
          403,
          503,
          559,
          567,
          616,
          680,
          751,
          760,
          819
        ]
      },
      {
        "path": "crates/execution/src/fastpay_certificate_bound_tests.rs",
        "bytes": 39727,
        "lines": 977,
        "sha256": "8987535d8df213b1716903598c8c87882063fb419b41dcc0e31d8238b57741c3",
        "added": "661",
        "deleted": "0",
        "coverage": "Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/fastpay_certificate_bound_tests.rs",
        "changedHunkLines": [
          34,
          132,
          319
        ]
      },
      {
        "path": "crates/execution/src/fastpay_recovery_v2_tests.rs",
        "bytes": 33349,
        "lines": 808,
        "sha256": "cbf6dc625baf2f40fc4ddf5f05f0ff708c3f23928bbc7495f4517a0977179dfc",
        "added": "2",
        "deleted": "0",
        "coverage": "Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/fastpay_recovery_v2_tests.rs",
        "changedHunkLines": [
          79,
          108
        ]
      },
      {
        "path": "crates/execution/src/fastswap.rs",
        "bytes": 45641,
        "lines": 1223,
        "sha256": "fd90539292427252426ada736461a7c45c66236bfce0b04563bc7f3b2b1faf9e",
        "added": "227",
        "deleted": "22",
        "coverage": "Authorization/execution path tracing; native recovery and root-control/fastswap coverage where recorded",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/fastswap.rs",
        "changedHunkLines": [
          79,
          90,
          102,
          105,
          110,
          125,
          130,
          281,
          324,
          386,
          454,
          458,
          465,
          588,
          611,
          622,
          634,
          649,
          660,
          679,
          762,
          959,
          1021,
          1037,
          1191,
          1209,
          1219
        ]
      },
      {
        "path": "crates/execution/src/fastswap_asset_control.rs",
        "bytes": 7279,
        "lines": 199,
        "sha256": "941675d98a0173f0107c65142fb9055914356496b5ddebf54da2cc8f7fa27ad8",
        "added": "34",
        "deleted": "2",
        "coverage": "Authorization/execution path tracing; native recovery and root-control/fastswap coverage where recorded",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/fastswap_asset_control.rs",
        "changedHunkLines": [
          34,
          55,
          106,
          154
        ]
      },
      {
        "path": "crates/execution/src/fastswap_bridge.rs",
        "bytes": 57943,
        "lines": 1501,
        "sha256": "79a15a9b0128785256d87cc210de1cd56449dee6197f1c76f4d406899fc8fba8",
        "added": "306",
        "deleted": "16",
        "coverage": "Authorization/execution path tracing; native recovery and root-control/fastswap coverage where recorded",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/fastswap_bridge.rs",
        "changedHunkLines": [
          59,
          84,
          106,
          128,
          145,
          173,
          185,
          258,
          470,
          479,
          485,
          490,
          510,
          543,
          568,
          670,
          694,
          722,
          986,
          1089,
          1150,
          1163,
          1197,
          1318,
          1455
        ]
      },
      {
        "path": "crates/execution/src/fastswap_checkpoint.rs",
        "bytes": 20376,
        "lines": 529,
        "sha256": "d8bc1a2ae8903f3bae3928f160bfbe12a3e86583a33d020844ef61f32b24ae73",
        "added": "1",
        "deleted": "0",
        "coverage": "Authorization/execution path tracing; native recovery and root-control/fastswap coverage where recorded",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/fastswap_checkpoint.rs",
        "changedHunkLines": [
          410
        ]
      },
      {
        "path": "crates/execution/src/fee_replay_execution_tests.rs",
        "bytes": 120436,
        "lines": 2926,
        "sha256": "eb4a6561af881320442aa0e4c2bbc6be2b362a25e291c107746bf94f2f4725ca",
        "added": "109",
        "deleted": "96",
        "coverage": "Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/fee_replay_execution_tests.rs",
        "changedHunkLines": [
          3,
          5,
          11,
          82,
          84,
          91,
          164,
          167,
          178,
          183,
          278,
          281,
          292,
          297,
          377,
          380,
          391,
          396,
          624,
          626,
          633,
          664,
          666,
          672,
          709,
          712,
          716,
          781,
          784,
          787,
          789,
          801,
          807,
          822,
          825,
          835,
          849,
          852,
          854,
          862,
          877,
          881,
          896,
          899,
          916,
          928,
          931,
          940,
          983,
          1003,
          1053,
          1059,
          1191,
          1202,
          1228,
          1252,
          1261,
          1325,
          1371,
          1373,
          2096,
          2098,
          2147,
          2152,
          2319,
          2321,
          2367,
          2472,
          2476,
          2479,
          2492,
          2497,
          2502,
          2685,
          2742,
          2807,
          2835,
          2852
        ]
      },
      {
        "path": "crates/execution/src/fees_offer_planning.rs",
        "bytes": 45989,
        "lines": 1255,
        "sha256": "f7dcc57c3ba3ef741e23b0019b294120dce29c571b89eb125edbb6a0f5ee5860",
        "added": "12",
        "deleted": "1",
        "coverage": "Authorization/execution path tracing; native recovery and root-control/fastswap coverage where recorded",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/fees_offer_planning.rs",
        "changedHunkLines": [
          76
        ]
      },
      {
        "path": "crates/execution/src/fx_fix_execution_tests.rs",
        "bytes": 17154,
        "lines": 408,
        "sha256": "1ba31b3ec32a020de580e8f348c878dbe3c734749f79d385a2cf2bbb2b77943c",
        "added": "18",
        "deleted": "7",
        "coverage": "Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/fx_fix_execution_tests.rs",
        "changedHunkLines": [
          39,
          43,
          47,
          52,
          57,
          96
        ]
      },
      {
        "path": "crates/execution/src/issued_asset_ledger_helpers.rs",
        "bytes": 67340,
        "lines": 1917,
        "sha256": "72bc54220fe3bb820ee1a46613c5e19bda0b535a68cf0e3e71ca2d9dea726569",
        "added": "1",
        "deleted": "0",
        "coverage": "Authorization/execution path tracing; native recovery and root-control/fastswap coverage where recorded",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/issued_asset_ledger_helpers.rs",
        "changedHunkLines": [
          1691
        ]
      },
      {
        "path": "crates/execution/src/lib.rs",
        "bytes": 1287,
        "lines": 53,
        "sha256": "d33041059a2c096ded4cb1a1d9055ea9c537ed582858c4e03e513a01a7dd7880",
        "added": "3",
        "deleted": "0",
        "coverage": "Authorization/execution path tracing; native recovery and root-control/fastswap coverage where recorded",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/lib.rs",
        "changedHunkLines": [
          8
        ]
      },
      {
        "path": "crates/execution/src/market_nav_execution_tests.rs",
        "bytes": 345167,
        "lines": 8806,
        "sha256": "423f8cf46223df2a7d1020e8b5029ca66fa53d68a65abaf42d0616bd0cc188de",
        "added": "113",
        "deleted": "104",
        "coverage": "Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/market_nav_execution_tests.rs",
        "changedHunkLines": [
          3,
          7,
          11,
          16,
          21,
          297,
          300,
          303,
          308,
          504,
          507,
          514,
          519,
          1162,
          1166,
          1180,
          1185,
          1190,
          1629,
          1632,
          1640,
          1645,
          1997,
          2091,
          2253,
          2256,
          2332,
          2547,
          2549,
          2619,
          2687,
          2690,
          2698,
          2703,
          2871,
          2874,
          2880,
          2885,
          3523,
          3527,
          3529,
          3534,
          3553,
          3558,
          3563,
          3568,
          4072,
          4159,
          4190,
          4223,
          4273,
          4393,
          4424,
          4491,
          4519,
          4528,
          4644,
          4667,
          4688,
          4727,
          4749,
          4762,
          5057,
          5119,
          5150,
          5175,
          5220,
          5766,
          5983,
          6978,
          7001,
          7005,
          7010,
          7015,
          7573,
          7579,
          7585,
          7588,
          7602,
          7607,
          7900,
          7903,
          7906,
          7911,
          8255,
          8257,
          8431,
          8450,
          8453,
          8458,
          8637,
          8652,
          8778,
          8794
        ]
      },
      {
        "path": "crates/execution/src/nav_vault_asset_execution.rs",
        "bytes": 381833,
        "lines": 9733,
        "sha256": "e94ae5680bf07e5770d8b3c7c16c3f7df01e86b2d0589917c6296921f111326d",
        "added": "15",
        "deleted": "7",
        "coverage": "Authorization/execution path tracing; native recovery and root-control/fastswap coverage where recorded",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/nav_vault_asset_execution.rs",
        "changedHunkLines": [
          1828,
          1858,
          1875,
          1905,
          8062,
          8069,
          8078,
          8165
        ]
      },
      {
        "path": "crates/execution/src/navcoin_vault_safety_tests.rs",
        "bytes": 16018,
        "lines": 447,
        "sha256": "17fccf2404cce7a020a6b448c615b339b12bca9df474778ddc8cd2eba7fbdcaa",
        "added": "3",
        "deleted": "3",
        "coverage": "Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/navcoin_vault_safety_tests.rs",
        "changedHunkLines": [
          32,
          134,
          240
        ]
      },
      {
        "path": "crates/execution/src/nft_escrow_asset_execution.rs",
        "bytes": 191105,
        "lines": 4341,
        "sha256": "9cae4018e3504a002cd553a6aaf240d4f45145297746492799b75c6331d5f329",
        "added": "46",
        "deleted": "0",
        "coverage": "Authorization/execution path tracing; native recovery and root-control/fastswap coverage where recorded",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/nft_escrow_asset_execution.rs",
        "changedHunkLines": [
          831,
          923,
          953,
          994,
          1035,
          1076,
          1117,
          1708,
          3794
        ]
      },
      {
        "path": "crates/execution/src/owned_transfer.rs",
        "bytes": 92526,
        "lines": 2321,
        "sha256": "c202f81043f38be66cecd314bafcb955ecb8724edb5d5a2e22a7fbc9510162b8",
        "added": "384",
        "deleted": "63",
        "coverage": "Authorization/execution path tracing; native recovery and root-control/fastswap coverage where recorded",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/owned_transfer.rs",
        "changedHunkLines": [
          120,
          134,
          152,
          163,
          293,
          307,
          340,
          354,
          396,
          418,
          425,
          466,
          474,
          542,
          565,
          607,
          619,
          621,
          628,
          643,
          752,
          812,
          828,
          875,
          887,
          931,
          966,
          982,
          1009,
          1068,
          1116,
          1130,
          1164,
          1184,
          1210,
          1262,
          1265,
          1287,
          1293,
          1324,
          1471,
          1494,
          1517,
          1564,
          1588,
          1635,
          1667,
          1735,
          1804,
          1871,
          1923,
          1940,
          1962,
          1978,
          2221
        ]
      },
      {
        "path": "crates/execution/src/owned_transfer_recovery.rs",
        "bytes": 128541,
        "lines": 3241,
        "sha256": "d4e8ae99dea54921b7699f121f0b079a1de21fecca7b1f09fc8999b165927fca",
        "added": "568",
        "deleted": "103",
        "coverage": "Authorization/execution path tracing; native recovery and root-control/fastswap coverage where recorded",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/owned_transfer_recovery.rs",
        "changedHunkLines": [
          147,
          324,
          337,
          351,
          465,
          500,
          505,
          519,
          524,
          556,
          591,
          596,
          618,
          648,
          675,
          677,
          682,
          715,
          742,
          744,
          749,
          806,
          839,
          841,
          843,
          864,
          870,
          918,
          920,
          922,
          938,
          942,
          949,
          955,
          1011,
          1142,
          1158,
          1160,
          1162,
          1177,
          1179,
          1181,
          1224,
          1242,
          1313,
          1320,
          1325,
          1332,
          1400,
          1407,
          1433,
          1437,
          1442,
          1463,
          1467,
          1472,
          1513,
          1531,
          1538,
          1577,
          1587,
          1622,
          1635,
          1700,
          1744,
          1746,
          1748,
          1760,
          1762,
          1764,
          1824,
          1829,
          1847,
          1875,
          1918,
          1925,
          1930,
          1937,
          1993,
          2003,
          2010,
          2030,
          2109,
          2270,
          2312,
          2391,
          2432,
          2529,
          2790,
          2919
        ]
      },
      {
        "path": "crates/execution/src/pftl_uniswap_bridge_policy_update_tests.rs",
        "bytes": 21119,
        "lines": 578,
        "sha256": "8741055e1f9086f0b54ad45edc50a621d28ef5c818dfc58fe78b85a83f340a4e",
        "added": "5",
        "deleted": "5",
        "coverage": "Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/pftl_uniswap_bridge_policy_update_tests.rs",
        "changedHunkLines": [
          50,
          53,
          56,
          61
        ]
      },
      {
        "path": "crates/execution/src/recipient_format.rs",
        "bytes": 7674,
        "lines": 193,
        "sha256": "9b4dce1a02fe86384a7cb29b0e13e9be4aa99cf6470a2118180e17ce397a33ea",
        "added": "23",
        "deleted": "4",
        "coverage": "Authorization/execution path tracing; native recovery and root-control/fastswap coverage where recorded",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/recipient_format.rs",
        "changedHunkLines": [
          120,
          167,
          169,
          185,
          187
        ]
      },
      {
        "path": "crates/execution/src/recipient_format_execution_tests.rs",
        "bytes": 17947,
        "lines": 432,
        "sha256": "1a15e81c9ab48fdc8c542c32c128d9c167bbe90b891bb4231d6de7bfa5a8edfd",
        "added": "28",
        "deleted": "13",
        "coverage": "Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/recipient_format_execution_tests.rs",
        "changedHunkLines": [
          61,
          63,
          76,
          134,
          150,
          152,
          174,
          209,
          211,
          267,
          302,
          304
        ]
      },
      {
        "path": "crates/execution/src/rejected_fee_claim.rs",
        "bytes": 20484,
        "lines": 557,
        "sha256": "a1d6bab043abe3e37faae0e7530cd03cdfef4fefb385e2f7dfddf2e30191a655",
        "added": "10",
        "deleted": "13",
        "coverage": "Authorization/execution path tracing; native recovery and root-control/fastswap coverage where recorded",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/rejected_fee_claim.rs",
        "changedHunkLines": [
          31,
          121,
          126,
          259,
          301,
          303,
          497,
          515,
          523
        ]
      },
      {
        "path": "crates/execution/src/rejected_fee_claim_execution_tests.rs",
        "bytes": 38322,
        "lines": 1024,
        "sha256": "88c1cc0ca2d64d8809cf57d62286f02f2996ac7fae7543ae6733d38615a8bc25",
        "added": "15",
        "deleted": "13",
        "coverage": "Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/rejected_fee_claim_execution_tests.rs",
        "changedHunkLines": [
          74,
          77,
          80,
          298,
          334,
          754,
          757,
          839,
          887,
          948,
          963,
          972
        ]
      },
      {
        "path": "crates/execution/src/root_accounts.rs",
        "bytes": 7438,
        "lines": 211,
        "sha256": "53bccaf62b3e823cde626a7b7ab41d08dc1fbb40c2d19ae72f037ca345ab02cf",
        "added": "211",
        "deleted": "0",
        "coverage": "Authorization/execution path tracing; native recovery and root-control/fastswap coverage where recorded",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/root_accounts.rs",
        "changedHunkLines": [
          1
        ]
      },
      {
        "path": "crates/execution/src/solana_bridge.rs",
        "bytes": 72454,
        "lines": 1861,
        "sha256": "5ccf339652689469809b2feb1e29bb779c31697f6b919166cb9cc5078070a2db",
        "added": "8",
        "deleted": "0",
        "coverage": "Authorization/execution path tracing; native recovery and root-control/fastswap coverage where recorded",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/solana_bridge.rs",
        "changedHunkLines": [
          164
        ]
      },
      {
        "path": "crates/execution/src/swap_settlement_execution_tests.rs",
        "bytes": 10525,
        "lines": 265,
        "sha256": "bb558c4dd14576d3a14fbc9f6210c4a25d785c8a12b534def14d7c0b7a04cdd8",
        "added": "4",
        "deleted": "4",
        "coverage": "Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/swap_settlement_execution_tests.rs",
        "changedHunkLines": [
          11,
          13,
          18
        ]
      },
      {
        "path": "crates/execution/src/tests.rs",
        "bytes": 647,
        "lines": 15,
        "sha256": "658b91aac01274c82b1e4fd5ec42b5127e830b20f000c017d1634e02cdff39a9",
        "added": "1",
        "deleted": "0",
        "coverage": "Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/tests.rs",
        "changedHunkLines": [
          1
        ]
      },
      {
        "path": "crates/execution/src/train_a_regression_tests.rs",
        "bytes": 66501,
        "lines": 2016,
        "sha256": "f0a5c00cb4b3e2915912df0d00a793f0dc88abbb529652bc3a02f302b8b09857",
        "added": "95",
        "deleted": "64",
        "coverage": "Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/train_a_regression_tests.rs",
        "changedHunkLines": [
          1,
          7,
          28,
          38,
          46,
          48,
          63,
          73,
          80,
          83,
          108,
          114,
          118,
          138,
          144,
          148,
          168,
          174,
          177,
          197,
          203,
          207,
          1181,
          1292,
          1331,
          1338,
          1342,
          1345,
          1350,
          1384,
          1423,
          1429,
          1432,
          1438,
          1524,
          1531,
          1535,
          1538,
          1543,
          1547,
          1563,
          1791,
          1820,
          1825,
          1831,
          1836,
          1846,
          1869,
          1872
        ]
      },
      {
        "path": "crates/execution/src/yolo_target_execution_tests.rs",
        "bytes": 12753,
        "lines": 340,
        "sha256": "cd3473b320a14742381b26a2d70a952b45fa4d582d85fe40ee247a678415706c",
        "added": "3",
        "deleted": "3",
        "coverage": "Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/yolo_target_execution_tests.rs",
        "changedHunkLines": [
          217,
          219
        ]
      },
      {
        "path": "crates/fastpay-prototype/src/flow.rs",
        "bytes": 5239,
        "lines": 135,
        "sha256": "896139aae5032151ec3a35ad6ea6f1065ea66442ac41e0f34b92049a512912d6",
        "added": "1",
        "deleted": "0",
        "coverage": "Ancillary adapter/storage/fixture diff inspection; no independent system-level execution claim",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/fastpay-prototype/src/flow.rs",
        "changedHunkLines": [
          24
        ]
      },
      {
        "path": "crates/fuzz_harness/src/main.rs",
        "bytes": 136119,
        "lines": 3490,
        "sha256": "fd62e119415be29daa5180b90c012921032ee0b3a2dbe2b60de1021658e4497d",
        "added": "10",
        "deleted": "0",
        "coverage": "Ancillary adapter/storage/fixture diff inspection; no independent system-level execution claim",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/fuzz_harness/src/main.rs",
        "changedHunkLines": [
          498,
          1077,
          1135,
          1162,
          1180,
          1190,
          1265,
          1433,
          1568,
          1678
        ]
      },
      {
        "path": "crates/mempool_dag/src/lib.rs",
        "bytes": 70917,
        "lines": 1840,
        "sha256": "32f3c2564778adafc8650661ed770e540ebc00cf2ecbde374fca4949a341c40e",
        "added": "76",
        "deleted": "17",
        "coverage": "Ancillary adapter/storage/fixture diff inspection; no independent system-level execution claim",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/mempool_dag/src/lib.rs",
        "changedHunkLines": [
          22,
          28,
          436,
          586,
          687,
          760,
          840,
          919,
          1088,
          1111,
          1130,
          1167,
          1198,
          1229,
          1260,
          1292,
          1345
        ]
      },
      {
        "path": "crates/node/Cargo.toml",
        "bytes": 3190,
        "lines": 99,
        "sha256": "d8f642fa2e9b8c5fe7195f1089c17be62b068aeeb6a239adffe7e4dc4e662484",
        "added": "1",
        "deleted": "0",
        "coverage": "Node orchestration/query/admission/replay source tracing; no full-node execution claim",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/Cargo.toml",
        "changedHunkLines": [
          88
        ]
      },
      {
        "path": "crates/node/src/account_tx_disk_index.rs",
        "bytes": 33945,
        "lines": 890,
        "sha256": "0ffd39ec309a6dae894432e760a75af1bd46647156394dbab1a2db94a3bcc5e7",
        "added": "20",
        "deleted": "4",
        "coverage": "Node orchestration/query/admission/replay source tracing; no full-node execution claim",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/account_tx_disk_index.rs",
        "changedHunkLines": [
          216,
          250,
          362,
          400,
          425
        ]
      },
      {
        "path": "crates/node/src/admission_snapshot.rs",
        "bytes": 15367,
        "lines": 435,
        "sha256": "7a8d866d1c914dd70cadca0260b91c22205c2e62043af7c73d393caf429413c0",
        "added": "118",
        "deleted": "7",
        "coverage": "Node orchestration/query/admission/replay source tracing; no full-node execution claim",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/admission_snapshot.rs",
        "changedHunkLines": [
          17,
          22,
          141,
          181,
          188,
          214,
          253,
          273,
          320
        ]
      },
      {
        "path": "crates/node/src/atomic_swap_rpc.rs",
        "bytes": 16827,
        "lines": 452,
        "sha256": "b30d67a487629f8ba4388372f0c378e91f966ffa6c6fef3a6d94b66d321213ca",
        "added": "11",
        "deleted": "6",
        "coverage": "Node orchestration/query/admission/replay source tracing; no full-node execution claim",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/atomic_swap_rpc.rs",
        "changedHunkLines": [
          105,
          108,
          114,
          120,
          243,
          275
        ]
      },
      {
        "path": "crates/node/src/atomic_swap_rpc_server.rs",
        "bytes": 19723,
        "lines": 482,
        "sha256": "e0d19d5d0f1373dc55080a4ee4a4cee23d2a079e351b698c79d8a3adb1400058",
        "added": "17",
        "deleted": "6",
        "coverage": "Node orchestration/query/admission/replay source tracing; no full-node execution claim",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/atomic_swap_rpc_server.rs",
        "changedHunkLines": [
          5,
          14,
          28,
          34,
          42,
          50,
          57,
          70
        ]
      },
      {
        "path": "crates/node/src/batch_snapshot.rs",
        "bytes": 165833,
        "lines": 4230,
        "sha256": "a962a1a1f25e028fa20df277da3e6d136c11b61507175035f562d138f4d1a5a8",
        "added": "2",
        "deleted": "2",
        "coverage": "Node orchestration/query/admission/replay source tracing; no full-node execution claim",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/batch_snapshot.rs",
        "changedHunkLines": [
          704,
          1119
        ]
      },
      {
        "path": "crates/node/src/bin/pftl_swapctl.rs",
        "bytes": 31718,
        "lines": 890,
        "sha256": "aa09830f4bcc51da1014ee2a74aa03e09b33ae08ae1d4013d74166a0dfb7a81c",
        "added": "63",
        "deleted": "15",
        "coverage": "Node orchestration/query/admission/replay source tracing; no full-node execution claim",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/bin/pftl_swapctl.rs",
        "changedHunkLines": [
          29,
          46,
          95,
          139,
          165,
          177,
          183,
          194,
          204,
          206,
          263,
          327,
          335,
          363,
          371,
          405,
          671,
          674,
          695,
          698,
          775,
          879
        ]
      },
      {
        "path": "crates/node/src/bin/pftl_swapd.rs",
        "bytes": 151854,
        "lines": 4077,
        "sha256": "9d8737fb7626836dc3d28476ef71edfc82d5eeb7e05b1d46394e9f3a878c73f2",
        "added": "8",
        "deleted": "3",
        "coverage": "Node orchestration/query/admission/replay source tracing; no full-node execution claim",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/bin/pftl_swapd.rs",
        "changedHunkLines": [
          6,
          459,
          465,
          1181,
          1239
        ]
      },
      {
        "path": "crates/node/src/block_finality.rs",
        "bytes": 235161,
        "lines": 6146,
        "sha256": "ec5ba09c02b59cd409ff85a5a4671af4d482be933065fb7e61e334417ef7e4fe",
        "added": "97",
        "deleted": "13",
        "coverage": "Node orchestration/query/admission/replay source tracing; no full-node execution claim",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/block_finality.rs",
        "changedHunkLines": [
          481,
          746,
          902,
          919,
          921,
          928,
          942,
          987,
          1022,
          1044,
          1051,
          1061,
          1076,
          1103,
          1117,
          1161,
          1655
        ]
      },
      {
        "path": "crates/node/src/block_replay_wallet.rs",
        "bytes": 181181,
        "lines": 4564,
        "sha256": "e17495503b650f1368ff0afe1a3f26586edba0465bed5c97a6241ecb26782766",
        "added": "231",
        "deleted": "1",
        "coverage": "Node orchestration/query/admission/replay source tracing; no full-node execution claim",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/block_replay_wallet.rs",
        "changedHunkLines": [
          2298,
          3049,
          3122,
          3161,
          3266,
          3351,
          3883
        ]
      },
      {
        "path": "crates/node/src/consensus_artifacts.rs",
        "bytes": 221923,
        "lines": 6025,
        "sha256": "2f15fcda29b13b22c61ee4bc91c58f6ec1b1695e0a4f38cc6ef6849b6d37623b",
        "added": "61",
        "deleted": "3",
        "coverage": "Node orchestration/query/admission/replay source tracing; no full-node execution claim",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/consensus_artifacts.rs",
        "changedHunkLines": [
          2110,
          3339,
          5158,
          5249,
          5348,
          5415
        ]
      },
      {
        "path": "crates/node/src/execution_actions.rs",
        "bytes": 246038,
        "lines": 6160,
        "sha256": "5b87e2ec4186b8e97c64af5cd424096f17692cc66b9fe2b02ec1426860a1cde0",
        "added": "61",
        "deleted": "4",
        "coverage": "Node orchestration/query/admission/replay source tracing; no full-node execution claim",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/execution_actions.rs",
        "changedHunkLines": [
          102,
          126,
          164,
          201,
          739,
          776,
          1916,
          4737,
          5041
        ]
      },
      {
        "path": "crates/node/src/fastpay_committee_prepare.rs",
        "bytes": 36815,
        "lines": 933,
        "sha256": "4aa8c1a358457e930e846c4d6aeb7dd19e229757e48ae8b49f48444df75d5c7e",
        "added": "1",
        "deleted": "0",
        "coverage": "Node orchestration/query/admission/replay source tracing; no full-node execution claim",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/fastpay_committee_prepare.rs",
        "changedHunkLines": [
          664
        ]
      },
      {
        "path": "crates/node/src/fastpay_recovery_node.rs",
        "bytes": 146767,
        "lines": 3821,
        "sha256": "5d6b5a6f5a65e2f9a8657a395f7a2a5d8107b07ea96e126db1e287972e784ca0",
        "added": "284",
        "deleted": "48",
        "coverage": "Node orchestration/query/admission/replay source tracing; no full-node execution claim",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/fastpay_recovery_node.rs",
        "changedHunkLines": [
          420,
          610,
          957,
          1013,
          1072,
          1189,
          1202,
          1507,
          1573,
          1635,
          1661,
          1702,
          1791,
          1810,
          1840,
          1898,
          1902,
          1920,
          2058,
          2351,
          2438,
          2476,
          2523,
          2561,
          2668,
          2742,
          2845,
          2873,
          2877,
          2896,
          2912,
          2916,
          3068,
          3080,
          3102,
          3116,
          3121,
          3140,
          3154,
          3200,
          3202,
          3222,
          3244,
          3258,
          3263,
          3282,
          3297,
          3343,
          3345,
          3698,
          3756
        ]
      },
      {
        "path": "crates/node/src/fastpay_rpc_v2.rs",
        "bytes": 54800,
        "lines": 1417,
        "sha256": "f2cdf4730a514f454df3da36e9421f97e36058b14cac199f8ca5ef63c131de53",
        "added": "83",
        "deleted": "22",
        "coverage": "Node orchestration/query/admission/replay source tracing; no full-node execution claim",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/fastpay_rpc_v2.rs",
        "changedHunkLines": [
          4,
          33,
          56,
          338,
          346,
          366,
          373,
          425,
          443,
          445,
          453,
          460,
          495,
          497,
          635,
          680,
          682,
          697,
          718,
          727,
          733,
          794,
          804,
          827,
          863,
          869,
          1138,
          1169,
          1173,
          1202
        ]
      },
      {
        "path": "crates/node/src/fastswap_committee_migration_tests.rs",
        "bytes": 24496,
        "lines": 673,
        "sha256": "543e5c6652b119f80eee4c40e7c5a99f48fb935787c8220328219bc09d24da90",
        "added": "1",
        "deleted": "0",
        "coverage": "Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/fastswap_committee_migration_tests.rs",
        "changedHunkLines": [
          552
        ]
      },
      {
        "path": "crates/node/src/fastswap_service.rs",
        "bytes": 226736,
        "lines": 5569,
        "sha256": "871d5d07dfa58a500fa3460cdea492dbce16025258f222077265b6acaab36e26",
        "added": "238",
        "deleted": "29",
        "coverage": "Node orchestration/query/admission/replay source tracing; no full-node execution claim",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/fastswap_service.rs",
        "changedHunkLines": [
          3,
          5,
          9,
          68,
          245,
          397,
          430,
          445,
          467,
          469,
          472,
          615,
          667,
          1016,
          1116,
          1470,
          1485,
          1555,
          1576,
          2547,
          4315
        ]
      },
      {
        "path": "crates/node/src/governance.rs",
        "bytes": 133656,
        "lines": 3210,
        "sha256": "748a333cc478e69f4dcb2badf5eaf57436bcc1882fe948c45664737989a90588",
        "added": "1",
        "deleted": "1",
        "coverage": "Node orchestration/query/admission/replay source tracing; no full-node execution claim",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/governance.rs",
        "changedHunkLines": [
          2861
        ]
      },
      {
        "path": "crates/node/src/lib.rs",
        "bytes": 46068,
        "lines": 720,
        "sha256": "c8f4d0da5283811d9ac7932a1823670af36d6f792c84748055c2e8c32d086ec1",
        "added": "7",
        "deleted": "6",
        "coverage": "Node orchestration/query/admission/replay source tracing; no full-node execution claim",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/lib.rs",
        "changedHunkLines": [
          64,
          77,
          104
        ]
      },
      {
        "path": "crates/node/src/lib_tests.rs",
        "bytes": 3773,
        "lines": 93,
        "sha256": "cf30dbd088d323f00c9f9234727fcc26bcad01cec49c916bfbb6d7cee7fcfa73",
        "added": "2",
        "deleted": "0",
        "coverage": "Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/lib_tests.rs",
        "changedHunkLines": [
          28
        ]
      },
      {
        "path": "crates/node/src/lifecycle_queries.rs",
        "bytes": 231159,
        "lines": 5924,
        "sha256": "75337cc556813f83946b16f1ffa3286eeb476e868bef7e13cb59c490b7d448fa",
        "added": "285",
        "deleted": "73",
        "coverage": "Node orchestration/query/admission/replay source tracing; no full-node execution claim",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/lifecycle_queries.rs",
        "changedHunkLines": [
          735,
          810,
          847,
          852,
          877,
          930,
          980,
          1001,
          1019,
          1054,
          1065,
          2568,
          2571,
          2611,
          2635,
          2666,
          2691,
          2729,
          4401,
          4422,
          4455,
          4485,
          4911,
          5714
        ]
      },
      {
        "path": "crates/node/src/main_parts/certified_asset_ops.rs",
        "bytes": 41423,
        "lines": 975,
        "sha256": "f771bc860c588568f09410af6562cdb667a6f035696e393c88677ff8a379df75",
        "added": "4",
        "deleted": "0",
        "coverage": "Node orchestration/query/admission/replay source tracing; no full-node execution claim",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/main_parts/certified_asset_ops.rs",
        "changedHunkLines": [
          337
        ]
      },
      {
        "path": "crates/node/src/main_parts/cli_dispatch.rs",
        "bytes": 53130,
        "lines": 1063,
        "sha256": "f3de258f183a151c7e9bef9af3ad7b4cc658bdc1ce6b24f3212235919f87e800",
        "added": "1",
        "deleted": "1",
        "coverage": "Node orchestration/query/admission/replay source tracing; no full-node execution claim",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/main_parts/cli_dispatch.rs",
        "changedHunkLines": [
          307
        ]
      },
      {
        "path": "crates/node/src/main_parts/cli_dispatch_parts/group_03.rs",
        "bytes": 170104,
        "lines": 3289,
        "sha256": "0c1d446e94bf88b8303a1370195a8c11fcc79074871c0b431e98d384872f22a9",
        "added": "37",
        "deleted": "4",
        "coverage": "Node orchestration/query/admission/replay source tracing; no full-node execution claim",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/main_parts/cli_dispatch_parts/group_03.rs",
        "changedHunkLines": [
          15,
          1271,
          1318,
          1390,
          1463,
          1536
        ]
      },
      {
        "path": "crates/node/src/main_parts/runtime_helpers.rs",
        "bytes": 91706,
        "lines": 1054,
        "sha256": "36ce00da56f972b88ece6082ed46e8b770feb6a09f745694040f65715966d9bb",
        "added": "8",
        "deleted": "8",
        "coverage": "Node orchestration/query/admission/replay source tracing; no full-node execution claim",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/main_parts/runtime_helpers.rs",
        "changedHunkLines": [
          750
        ]
      },
      {
        "path": "crates/node/src/main_parts/tests/pq_rehearsal_issue.rs",
        "bytes": 12900,
        "lines": 358,
        "sha256": "4e253c31bb33bf0b0736d07e8aed57c242aa6cf98b8879edf417d812fe74b705",
        "added": "1",
        "deleted": "0",
        "coverage": "Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/main_parts/tests/pq_rehearsal_issue.rs",
        "changedHunkLines": [
          31
        ]
      },
      {
        "path": "crates/node/src/main_parts/tests/private_action_six_validator_tests.rs",
        "bytes": 53188,
        "lines": 1177,
        "sha256": "ff06fa790ad216cc4a44f2f14de9d93f8150fd76586a2032b52d8e86cc3cfe7a",
        "added": "1",
        "deleted": "0",
        "coverage": "Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/main_parts/tests/private_action_six_validator_tests.rs",
        "changedHunkLines": [
          496
        ]
      },
      {
        "path": "crates/node/src/main_parts/tests/rpc_serve_request_tests.rs",
        "bytes": 136707,
        "lines": 3121,
        "sha256": "88b9ca60e6a3cbbfbbd62995c623c490ec8fc9fc5774db217724991da9b4ed72",
        "added": "6",
        "deleted": "2",
        "coverage": "Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/main_parts/tests/rpc_serve_request_tests.rs",
        "changedHunkLines": [
          784,
          811,
          824,
          1168,
          2526,
          2534
        ]
      },
      {
        "path": "crates/node/src/mempool_admission_legacy.rs",
        "bytes": 24647,
        "lines": 714,
        "sha256": "00fbf2ab029eaf26700dcf0856f16c3c69f21d8e6bb6575a3ebd81694ee5f1c7",
        "added": "10",
        "deleted": "9",
        "coverage": "Node orchestration/query/admission/replay source tracing; no full-node execution claim",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/mempool_admission_legacy.rs",
        "changedHunkLines": [
          12,
          23,
          25,
          185,
          187,
          339,
          341
        ]
      },
      {
        "path": "crates/node/src/mempool_pending_view.rs",
        "bytes": 35421,
        "lines": 1022,
        "sha256": "627ab54bced47a0d169a2647c7c63838b6c3430ba3949bac01fecb1e3304531d",
        "added": "32",
        "deleted": "3",
        "coverage": "Node orchestration/query/admission/replay source tracing; no full-node execution claim",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/mempool_pending_view.rs",
        "changedHunkLines": [
          537,
          849,
          854,
          869,
          889
        ]
      },
      {
        "path": "crates/node/src/mempool_proposals.rs",
        "bytes": 253114,
        "lines": 6695,
        "sha256": "d7c899188cb7d95401f43e6da034a801c60204c78b314341671bf49d901395e4",
        "added": "425",
        "deleted": "35",
        "coverage": "Node orchestration/query/admission/replay source tracing; no full-node execution claim",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/mempool_proposals.rs",
        "changedHunkLines": [
          201,
          204,
          213,
          245,
          247,
          325,
          372,
          374,
          442,
          498,
          535,
          895,
          949,
          998,
          1000,
          1128,
          1130,
          1293,
          1418,
          1532,
          1545,
          1699,
          1759,
          1843,
          2251,
          2429,
          2439,
          2873,
          2916,
          2984,
          3633,
          3711,
          3864,
          3910,
          4895,
          4967,
          5086,
          5191,
          5253,
          5582
        ]
      },
      {
        "path": "crates/node/src/node_types.rs",
        "bytes": 192983,
        "lines": 6005,
        "sha256": "de2f66d4621ed2b7d4a7a8faa7a8a106d9d51c6256b339e7119ee1bfc8c77ab3",
        "added": "4",
        "deleted": "0",
        "coverage": "Node orchestration/query/admission/replay source tracing; no full-node execution claim",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/node_types.rs",
        "changedHunkLines": [
          3526,
          3539,
          3551
        ]
      },
      {
        "path": "crates/node/src/orchard_policy_actions.rs",
        "bytes": 161848,
        "lines": 4105,
        "sha256": "6ab4f419e56c63256909615b40095e2a81649748564003f6a08571d4b89778be",
        "added": "49",
        "deleted": "12",
        "coverage": "Node orchestration/query/admission/replay source tracing; no full-node execution claim",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/orchard_policy_actions.rs",
        "changedHunkLines": [
          726,
          751,
          985,
          1001,
          1056,
          1065,
          3820,
          3878,
          3891,
          3935
        ]
      },
      {
        "path": "crates/node/src/orchard_state_application.rs",
        "bytes": 110902,
        "lines": 3099,
        "sha256": "68f4759f6879da74fd375a34f3f6b633af1d7f3673e751061916730c201489ec",
        "added": "4",
        "deleted": "0",
        "coverage": "Node orchestration/query/admission/replay source tracing; no full-node execution claim",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/orchard_state_application.rs",
        "changedHunkLines": [
          536
        ]
      },
      {
        "path": "crates/node/src/pftl_swap_service.rs",
        "bytes": 89783,
        "lines": 2393,
        "sha256": "88e6d7e090808022a72646078334b20d55d1d77aff33ce7f33588aff8c44db9d",
        "added": "115",
        "deleted": "5",
        "coverage": "Node orchestration/query/admission/replay source tracing; no full-node execution claim",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/pftl_swap_service.rs",
        "changedHunkLines": [
          243,
          335,
          1030,
          1166,
          1566
        ]
      },
      {
        "path": "crates/node/src/pq_payment_actions.rs",
        "bytes": 15301,
        "lines": 455,
        "sha256": "190abae08afc8250855c4b8f35d986159eb64ea3ec5793ebfd1591abd8f7de58",
        "added": "2",
        "deleted": "2",
        "coverage": "Node orchestration/query/admission/replay source tracing; no full-node execution claim",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/pq_payment_actions.rs",
        "changedHunkLines": [
          303,
          361
        ]
      },
      {
        "path": "crates/node/src/rpc_cli.rs",
        "bytes": 281662,
        "lines": 6912,
        "sha256": "369f25dea7727c2ea29f6c4d4b5a54d931f1558d472e9e15f1f051f901a4038e",
        "added": "26",
        "deleted": "14",
        "coverage": "Node orchestration/query/admission/replay source tracing; no full-node execution claim",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/rpc_cli.rs",
        "changedHunkLines": [
          134,
          696,
          708,
          718,
          723,
          909,
          935,
          1014,
          1557,
          1596,
          1672,
          1908,
          1960,
          4142,
          4144,
          4149,
          4151,
          6312
        ]
      },
      {
        "path": "crates/node/src/rpc_dispatch.rs",
        "bytes": 176352,
        "lines": 4261,
        "sha256": "6bce3fb4dd9b1a6417b9ad0f849003b05fd744eb2833204fd05f977dd2002ee0",
        "added": "4",
        "deleted": "1",
        "coverage": "Node orchestration/query/admission/replay source tracing; no full-node execution claim",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/rpc_dispatch.rs",
        "changedHunkLines": [
          2988
        ]
      },
      {
        "path": "crates/node/src/rpc_serve_runtime.rs",
        "bytes": 21510,
        "lines": 440,
        "sha256": "b9f18ca476faa928526350b4f922fb028d6fe6fd8d1f1ac08319b92b05a9b451",
        "added": "3",
        "deleted": "0",
        "coverage": "Node orchestration/query/admission/replay source tracing; no full-node execution claim",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/rpc_serve_runtime.rs",
        "changedHunkLines": [
          202,
          204
        ]
      },
      {
        "path": "crates/node/src/shielded_batch_actions.rs",
        "bytes": 93585,
        "lines": 2606,
        "sha256": "a7b4e5ad92e12f30f7ad5520467d21ca6c9dfeec80ed038b85c4fcbca29b0dda",
        "added": "2",
        "deleted": "1",
        "coverage": "Node orchestration/query/admission/replay source tracing; no full-node execution claim",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/shielded_batch_actions.rs",
        "changedHunkLines": [
          76,
          1639
        ]
      },
      {
        "path": "crates/node/src/state_commitment.rs",
        "bytes": 181872,
        "lines": 5319,
        "sha256": "acff1475d51a5d8c54492e6d33656daa54d0dc250deabdb0091fe8f4a98a8ea6",
        "added": "49",
        "deleted": "0",
        "coverage": "Node orchestration/query/admission/replay source tracing; no full-node execution claim",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/state_commitment.rs",
        "changedHunkLines": [
          776,
          1306,
          1984,
          2046,
          2269,
          4773
        ]
      },
      {
        "path": "crates/node/src/storage_commit.rs",
        "bytes": 133632,
        "lines": 3584,
        "sha256": "d32ea4451f9de09b96fbbe28ba113ca84a7c055819076708ef440d4f51588092",
        "added": "49",
        "deleted": "26",
        "coverage": "Node orchestration/query/admission/replay source tracing; no full-node execution claim",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/storage_commit.rs",
        "changedHunkLines": [
          951,
          958,
          970,
          1001,
          1008,
          1021,
          1034,
          1042,
          1053,
          1066,
          1074,
          1085,
          1098,
          1106,
          1117,
          1130,
          1138,
          1149,
          1193,
          1253,
          1670
        ]
      },
      {
        "path": "crates/node/src/tests/account_tx_chunked_index.rs",
        "bytes": 17805,
        "lines": 454,
        "sha256": "61e4736b5437495dd75492b63d60a850303241c3a60bc4190881901648150686",
        "added": "1",
        "deleted": "1",
        "coverage": "Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/tests/account_tx_chunked_index.rs",
        "changedHunkLines": [
          338
        ]
      },
      {
        "path": "crates/node/src/tests/asset_orchard_egress_policy_tests.rs",
        "bytes": 18982,
        "lines": 413,
        "sha256": "cccbfd97e8d0e100a95a5da6b8edee96fdeb90cdcc67f1c0a321bfd8621e9c8a",
        "added": "11",
        "deleted": "0",
        "coverage": "Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/tests/asset_orchard_egress_policy_tests.rs",
        "changedHunkLines": [
          58
        ]
      },
      {
        "path": "crates/node/src/tests/asset_orchard_sound_circuits_cutover_tests.rs",
        "bytes": 147965,
        "lines": 3412,
        "sha256": "245343dd5e65da1e9c4d2b71f147d2d5deac73a46913ec356feaafd4d826ba0a",
        "added": "1",
        "deleted": "0",
        "coverage": "Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/tests/asset_orchard_sound_circuits_cutover_tests.rs",
        "changedHunkLines": [
          1698
        ]
      },
      {
        "path": "crates/node/src/tests/atomic_swap_consensus.rs",
        "bytes": 84947,
        "lines": 2212,
        "sha256": "a39088e7707ac5692d14075076ca849f8937827517e50f16a9af59a5c663eb68",
        "added": "1",
        "deleted": "1",
        "coverage": "Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/tests/atomic_swap_consensus.rs",
        "changedHunkLines": [
          1452
        ]
      },
      {
        "path": "crates/node/src/tests/fastpay_account_epoch.rs",
        "bytes": 21997,
        "lines": 540,
        "sha256": "f3dc3877ab1bf1fe22f05ef5612a9012e1d6b230b475916434423089c0a6016d",
        "added": "540",
        "deleted": "0",
        "coverage": "Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/tests/fastpay_account_epoch.rs",
        "changedHunkLines": [
          1
        ]
      },
      {
        "path": "crates/node/src/tests/fastpay_commitment_versions.rs",
        "bytes": 4618,
        "lines": 92,
        "sha256": "70610fb8a1ae64e07abc15ee9f799f21b56039356a412cfd7f73d4478c1ee374",
        "added": "2",
        "deleted": "0",
        "coverage": "Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/tests/fastpay_commitment_versions.rs",
        "changedHunkLines": [
          22,
          53
        ]
      },
      {
        "path": "crates/node/src/tests/fastpay_committee_any_size.rs",
        "bytes": 41176,
        "lines": 1066,
        "sha256": "7552948fa0f00341cea38c0e7b10d8bec495b6b8411b749128887941d5ba4426",
        "added": "4",
        "deleted": "0",
        "coverage": "Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/tests/fastpay_committee_any_size.rs",
        "changedHunkLines": [
          39,
          97,
          351,
          501
        ]
      },
      {
        "path": "crates/node/src/tests/fastpay_committee_rules_v1.rs",
        "bytes": 48674,
        "lines": 1226,
        "sha256": "b99413012a28593fab1c35593424f6f13ad63ac3b6d9e6718daa37284f681a2e",
        "added": "3",
        "deleted": "0",
        "coverage": "Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/tests/fastpay_committee_rules_v1.rs",
        "changedHunkLines": [
          59,
          368,
          878
        ]
      },
      {
        "path": "crates/node/src/tests/fastpay_non_signer_anchor.rs",
        "bytes": 18678,
        "lines": 462,
        "sha256": "306a11d8fb73f593a769a79c2b73255acc58261d90aea4407cbf563e9f73eed3",
        "added": "2",
        "deleted": "0",
        "coverage": "Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/tests/fastpay_non_signer_anchor.rs",
        "changedHunkLines": [
          42,
          206
        ]
      },
      {
        "path": "crates/node/src/tests/fastpay_payment_safety.rs",
        "bytes": 176552,
        "lines": 4399,
        "sha256": "0b07f2781522b6ec74420235d754db24010c3700c95e84556534cfca8841b786",
        "added": "26",
        "deleted": "0",
        "coverage": "Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/tests/fastpay_payment_safety.rs",
        "changedHunkLines": [
          60,
          200,
          238,
          340,
          862,
          889,
          910,
          1054,
          1211,
          1289,
          1825,
          1948,
          2170,
          2665,
          2761,
          2777,
          2966,
          2975,
          3022,
          3122,
          3646,
          3796,
          3970,
          4192,
          4278,
          4295
        ]
      },
      {
        "path": "crates/node/src/tests/fastpay_recovery_committee_read_tests.rs",
        "bytes": 13100,
        "lines": 319,
        "sha256": "7bb85b6cd293eee1f825aed0ba2f2d72a065c0a63e0739c2e6ba1cc685ed5825",
        "added": "1",
        "deleted": "0",
        "coverage": "Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/tests/fastpay_recovery_committee_read_tests.rs",
        "changedHunkLines": [
          61
        ]
      },
      {
        "path": "crates/node/src/tests/governance_bft_quorum.rs",
        "bytes": 71787,
        "lines": 1821,
        "sha256": "1978907e7892410adc846e79aa01cddad0b13e5ab7aeb8cc4316f4c1efa668fc",
        "added": "1",
        "deleted": "0",
        "coverage": "Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/tests/governance_bft_quorum.rs",
        "changedHunkLines": [
          1286
        ]
      },
      {
        "path": "crates/node/src/tests/governance_history_manifest_tests.rs",
        "bytes": 182430,
        "lines": 4076,
        "sha256": "255897dfcfac0f71e4fd73d93cfe927010e33a563c9eaf46fe975e1efb11d682",
        "added": "1",
        "deleted": "0",
        "coverage": "Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/tests/governance_history_manifest_tests.rs",
        "changedHunkLines": [
          3462
        ]
      },
      {
        "path": "crates/node/src/tests/helpers_orchard_transfer_escrow.rs",
        "bytes": 231844,
        "lines": 5578,
        "sha256": "4ed4b8e96fd6db24434d03e6d02a14f0342289322c88bef0a5fc87c340eda8c3",
        "added": "7",
        "deleted": "0",
        "coverage": "Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/tests/helpers_orchard_transfer_escrow.rs",
        "changedHunkLines": [
          1034,
          1099,
          1145,
          1402,
          1458,
          1485,
          1994
        ]
      },
      {
        "path": "crates/node/src/tests/mempool_admission_pending_view.rs",
        "bytes": 75639,
        "lines": 1767,
        "sha256": "335b7ab463fb0e36291a26e97a1b8087243585472049406b7f95ced091fa97aa",
        "added": "331",
        "deleted": "0",
        "coverage": "Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/tests/mempool_admission_pending_view.rs",
        "changedHunkLines": [
          1437
        ]
      },
      {
        "path": "crates/node/src/tests/owned_objects_cursor_tests.rs",
        "bytes": 17232,
        "lines": 459,
        "sha256": "a99800affe6c993133832395b184c12dd95598db70c28ed1467542430aaa670d",
        "added": "2",
        "deleted": "0",
        "coverage": "Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/tests/owned_objects_cursor_tests.rs",
        "changedHunkLines": [
          10,
          380
        ]
      },
      {
        "path": "crates/node/src/tests/owned_objects_inventory_revision_tests.rs",
        "bytes": 18497,
        "lines": 448,
        "sha256": "47072cd6fc8c90a1834f20e55ccbacbd9136617962c7001db0fcf57501e2d655",
        "added": "2",
        "deleted": "0",
        "coverage": "Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/tests/owned_objects_inventory_revision_tests.rs",
        "changedHunkLines": [
          280,
          301
        ]
      },
      {
        "path": "crates/node/src/tests/recipient_format_activation.rs",
        "bytes": 18213,
        "lines": 454,
        "sha256": "60e7e5ba4f1f7859078c8323133182f3526fa1aec4a7d0aa38f4c7c8f5ae8fbc",
        "added": "14",
        "deleted": "0",
        "coverage": "Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/tests/recipient_format_activation.rs",
        "changedHunkLines": [
          417
        ]
      },
      {
        "path": "crates/node/src/tests/rejected_fee_require_memo.rs",
        "bytes": 25964,
        "lines": 648,
        "sha256": "f736c4b260de1f895eb00cd3c9dd40a101bcd1f19a5bc8902412ac12160958aa",
        "added": "1",
        "deleted": "1",
        "coverage": "Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/tests/rejected_fee_require_memo.rs",
        "changedHunkLines": [
          544
        ]
      },
      {
        "path": "crates/node/src/tests/rpc_read_summary_commit_tests.rs",
        "bytes": 39944,
        "lines": 959,
        "sha256": "1ac3c5c5eaa74a379a7dab40f1b1c766dacf729ac04b2f011e1b1ada2d9402a5",
        "added": "1",
        "deleted": "0",
        "coverage": "Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/tests/rpc_read_summary_commit_tests.rs",
        "changedHunkLines": [
          67
        ]
      },
      {
        "path": "crates/node/src/tests/signer_committee_rotation_dry_run.rs",
        "bytes": 17641,
        "lines": 455,
        "sha256": "aeae2011b72976f4bde6c107a37edb79db8c6574e222573db7eed38807f34ad5",
        "added": "2",
        "deleted": "0",
        "coverage": "Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/tests/signer_committee_rotation_dry_run.rs",
        "changedHunkLines": [
          56,
          388
        ]
      },
      {
        "path": "crates/node/src/tests/solana_bridge_tests.rs",
        "bytes": 15016,
        "lines": 340,
        "sha256": "b7f106df594b078c09ae19830053c7dfc55a57e6de3221e62f6950f2ad53caa6",
        "added": "63",
        "deleted": "0",
        "coverage": "Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/tests/solana_bridge_tests.rs",
        "changedHunkLines": [
          278
        ]
      },
      {
        "path": "crates/node/src/tests/train_a_integration_tests.rs",
        "bytes": 28566,
        "lines": 767,
        "sha256": "cbc40a758e06745f00f3623274c3862c3e9cdcb3931f4ca9fbecac67917ac925",
        "added": "3",
        "deleted": "0",
        "coverage": "Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/tests/train_a_integration_tests.rs",
        "changedHunkLines": [
          160,
          354,
          677
        ]
      },
      {
        "path": "crates/node/src/tests/train_a_review_tests.rs",
        "bytes": 26349,
        "lines": 664,
        "sha256": "37f2e5c8c66310d32d8339bda07f9e69bbce8174221bb7a20f6ac08989220a2a",
        "added": "2",
        "deleted": "0",
        "coverage": "Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/tests/train_a_review_tests.rs",
        "changedHunkLines": [
          63,
          219
        ]
      },
      {
        "path": "crates/node/src/tests/transfer_fee_quote_pending_recipient.rs",
        "bytes": 22501,
        "lines": 549,
        "sha256": "3c2ee3845c46c0f76f0bde11e992bb6982d080378c7e8a69306f21dfb505cbb3",
        "added": "1",
        "deleted": "0",
        "coverage": "Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/tests/transfer_fee_quote_pending_recipient.rs",
        "changedHunkLines": [
          341
        ]
      },
      {
        "path": "crates/node/src/transport_protocol.rs",
        "bytes": 186463,
        "lines": 4590,
        "sha256": "6e80a0658de9849c09954627cd2f6004544824800d335cebc3ee89da78ac256b",
        "added": "7",
        "deleted": "2",
        "coverage": "Node orchestration/query/admission/replay source tracing; no full-node execution claim",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/transport_protocol.rs",
        "changedHunkLines": [
          727,
          729,
          734,
          745
        ]
      },
      {
        "path": "crates/node/src/validator_loop.rs",
        "bytes": 142732,
        "lines": 3565,
        "sha256": "92fa394e0c0af20fa1fad58f8c6c77e9cc2d446a0ece8638f6ee3e5a0f3aee0a",
        "added": "1",
        "deleted": "0",
        "coverage": "Node orchestration/query/admission/replay source tracing; no full-node execution claim",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/validator_loop.rs",
        "changedHunkLines": [
          2366
        ]
      },
      {
        "path": "crates/node/src/validator_signer.rs",
        "bytes": 107379,
        "lines": 2676,
        "sha256": "5865dec4be76a09db4113a2f96415492fe804231ce9a18f90f8f0687d19a8916",
        "added": "1",
        "deleted": "0",
        "coverage": "Node orchestration/query/admission/replay source tracing; no full-node execution claim",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/validator_signer.rs",
        "changedHunkLines": [
          2098
        ]
      },
      {
        "path": "crates/node/src/validator_signer_guard/tests.rs",
        "bytes": 122362,
        "lines": 3292,
        "sha256": "9efbf318faee846091cbe5148154dcecc40dcc6ed9f87d875e1e0931cb419b7c",
        "added": "2",
        "deleted": "0",
        "coverage": "Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/validator_signer_guard/tests.rs",
        "changedHunkLines": [
          1300,
          2476
        ]
      },
      {
        "path": "crates/node/tests/b23_facility_reads.rs",
        "bytes": 22104,
        "lines": 573,
        "sha256": "f469ab269b210b5aa3f53f1ef7e59bcaf00490b7f020707920490b980c4a773c",
        "added": "1",
        "deleted": "0",
        "coverage": "Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/tests/b23_facility_reads.rs",
        "changedHunkLines": [
          221
        ]
      },
      {
        "path": "crates/node/tests/fastpay_default_rpc.rs",
        "bytes": 48162,
        "lines": 1254,
        "sha256": "8683960157a7db69ca5653f8d87c2100c233a42e5eb2f4f9c9f29d39a532f9ef",
        "added": "445",
        "deleted": "4",
        "coverage": "Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/tests/fastpay_default_rpc.rs",
        "changedHunkLines": [
          60,
          99,
          100,
          823
        ]
      },
      {
        "path": "crates/node/tests/fastswap_local_six.rs",
        "bytes": 60351,
        "lines": 1518,
        "sha256": "cd36cdaddf288d9dbf0a8b589f6f1a364b25671ccf13b4c3d28048dda8af44bf",
        "added": "1",
        "deleted": "0",
        "coverage": "Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/tests/fastswap_local_six.rs",
        "changedHunkLines": [
          155
        ]
      },
      {
        "path": "crates/node/tests/validator_signer_six_chain.rs",
        "bytes": 57382,
        "lines": 1408,
        "sha256": "85d7d7f1d80e4e0eff96f6805a5c524c6c36ce1985ce7ca771edde4d44951a99",
        "added": "2",
        "deleted": "0",
        "coverage": "Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/tests/validator_signer_six_chain.rs",
        "changedHunkLines": [
          900,
          1071
        ]
      },
      {
        "path": "crates/rpc_sdk/Cargo.toml",
        "bytes": 1161,
        "lines": 38,
        "sha256": "019a819d0ab4313595c47a4605d53d9896068ade9b2905c2a56a5df90c9063bd",
        "added": "12",
        "deleted": "0",
        "coverage": "SDK/client signing, response and schema compatibility tracing; focused native/JS coverage",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/rpc_sdk/Cargo.toml",
        "changedHunkLines": [
          13,
          17,
          34
        ]
      },
      {
        "path": "crates/rpc_sdk/src/atomic_swap_response_validation.rs",
        "bytes": 27347,
        "lines": 704,
        "sha256": "644932f0118371b4c2d297d25a0f8773b7c881254a4cf68b85767e8044235cc8",
        "added": "8",
        "deleted": "1",
        "coverage": "SDK/client signing, response and schema compatibility tracing; focused native/JS coverage",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/rpc_sdk/src/atomic_swap_response_validation.rs",
        "changedHunkLines": [
          548
        ]
      },
      {
        "path": "crates/rpc_sdk/src/atomic_swap_wallet.rs",
        "bytes": 3771,
        "lines": 99,
        "sha256": "5812c37b1d4aa0a12556e109c2b721165974ec414d1964f863ed1b695bf9820e",
        "added": "35",
        "deleted": "21",
        "coverage": "SDK/client signing, response and schema compatibility tracing; focused native/JS coverage",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/rpc_sdk/src/atomic_swap_wallet.rs",
        "changedHunkLines": [
          1,
          4,
          19,
          21,
          34,
          59,
          67,
          70
        ]
      },
      {
        "path": "crates/rpc_sdk/src/atomic_swap_wallet_tests.rs",
        "bytes": 7451,
        "lines": 154,
        "sha256": "05b86214314d8f4a340815940a1f6a75f1223470818cacec342924d9757cc517",
        "added": "32",
        "deleted": "0",
        "coverage": "Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/rpc_sdk/src/atomic_swap_wallet_tests.rs",
        "changedHunkLines": [
          102
        ]
      },
      {
        "path": "crates/rpc_sdk/src/bin/root_account.rs",
        "bytes": 10753,
        "lines": 236,
        "sha256": "f79c52b71ee4d5f907b6e02918739f8262fe166080c971364659611fac4e9d4f",
        "added": "236",
        "deleted": "0",
        "coverage": "SDK/client signing, response and schema compatibility tracing; focused native/JS coverage",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/rpc_sdk/src/bin/root_account.rs",
        "changedHunkLines": [
          1
        ]
      },
      {
        "path": "crates/rpc_sdk/src/fastswap_signing.rs",
        "bytes": 19566,
        "lines": 469,
        "sha256": "3702325615472300fd26690525e5b2d0e9de71adfe0c258130653bba9e79face",
        "added": "118",
        "deleted": "112",
        "coverage": "SDK/client signing, response and schema compatibility tracing; focused native/JS coverage",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/rpc_sdk/src/fastswap_signing.rs",
        "changedHunkLines": [
          1,
          11,
          14,
          30,
          37,
          39,
          43,
          46,
          55,
          57,
          59,
          63,
          70,
          77,
          79,
          83,
          86,
          95,
          98,
          105,
          115,
          122,
          125,
          131,
          133,
          135,
          139,
          147,
          160,
          162,
          171,
          173,
          182,
          193,
          218,
          224,
          424
        ]
      },
      {
        "path": "crates/rpc_sdk/src/lib.rs",
        "bytes": 1168,
        "lines": 40,
        "sha256": "386c65dae707eaef3cf9751fc09e078926f786811910e1f92e7b4d52b57e91e3",
        "added": "3",
        "deleted": "0",
        "coverage": "SDK/client signing, response and schema compatibility tracing; focused native/JS coverage",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/rpc_sdk/src/lib.rs",
        "changedHunkLines": [
          3
        ]
      },
      {
        "path": "crates/rpc_sdk/src/main.rs",
        "bytes": 256335,
        "lines": 5605,
        "sha256": "3163fd230d224e610493f786780335a5eccfe90164843c414cede226ab854ad3",
        "added": "127",
        "deleted": "24",
        "coverage": "SDK/client signing, response and schema compatibility tracing; focused native/JS coverage",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/rpc_sdk/src/main.rs",
        "changedHunkLines": [
          81,
          96,
          99,
          105,
          251,
          450,
          2067,
          2124,
          2126,
          2128,
          2136,
          2138,
          2140,
          2472,
          2634,
          3030,
          3175,
          3182,
          3644,
          3654,
          3955,
          3965,
          4237,
          4247
        ]
      },
      {
        "path": "crates/rpc_sdk/src/owned_certificate_tests.rs",
        "bytes": 19477,
        "lines": 472,
        "sha256": "9ad2ad18df7054d3be10af3575fbe21937e79f075dff6194aad617cda7745661",
        "added": "1",
        "deleted": "0",
        "coverage": "Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/rpc_sdk/src/owned_certificate_tests.rs",
        "changedHunkLines": [
          28
        ]
      },
      {
        "path": "crates/rpc_sdk/src/owned_recovery_capabilities_tests.rs",
        "bytes": 9549,
        "lines": 255,
        "sha256": "efa58aa8ef4e8e8d86c3aa7fb3c93bfa9d0dba1f83420bbf60a3087d970d5891",
        "added": "1",
        "deleted": "0",
        "coverage": "Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/rpc_sdk/src/owned_recovery_capabilities_tests.rs",
        "changedHunkLines": [
          33
        ]
      },
      {
        "path": "crates/rpc_sdk/src/owned_recovery_status_tests.rs",
        "bytes": 14695,
        "lines": 363,
        "sha256": "e53b8ad154dd61292bbb7874690b8cb94d0f7b6c9f12653f6462184b96d6b86a",
        "added": "1",
        "deleted": "0",
        "coverage": "Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/rpc_sdk/src/owned_recovery_status_tests.rs",
        "changedHunkLines": [
          30
        ]
      },
      {
        "path": "crates/rpc_sdk/src/protocol_requests.rs",
        "bytes": 189054,
        "lines": 5171,
        "sha256": "0f2d19e66bf3c6e8143b64167cf108cba3f97d0a229248fb3efba9c40d792924",
        "added": "29",
        "deleted": "9",
        "coverage": "SDK/client signing, response and schema compatibility tracing; focused native/JS coverage",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/rpc_sdk/src/protocol_requests.rs",
        "changedHunkLines": [
          239,
          385,
          408,
          1971,
          1977,
          2822,
          2825,
          2840,
          4682,
          4706,
          4713
        ]
      },
      {
        "path": "crates/rpc_sdk/src/response_validation.rs",
        "bytes": 300992,
        "lines": 7556,
        "sha256": "5fee4642ecc49946fdcf09ec1f0cb1d1c7edec1120c4756faed2c9d37828ca45",
        "added": "95",
        "deleted": "18",
        "coverage": "SDK/client signing, response and schema compatibility tracing; focused native/JS coverage",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/rpc_sdk/src/response_validation.rs",
        "changedHunkLines": [
          1160,
          1171,
          3734,
          3772,
          3784,
          3795,
          3807,
          3848,
          3868,
          3870,
          3876,
          3890,
          3910,
          3922,
          3942,
          3954,
          3974,
          3985,
          3989,
          4005,
          4015,
          4270,
          4419,
          6580
        ]
      },
      {
        "path": "crates/rpc_sdk/src/response_validation_tests.rs",
        "bytes": 239993,
        "lines": 5724,
        "sha256": "590f8ddeaca1ddf2ea7dcc18be4dc1b742b4cfe29808672be5fe066ca2aa5740",
        "added": "2",
        "deleted": "0",
        "coverage": "Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/rpc_sdk/src/response_validation_tests.rs",
        "changedHunkLines": [
          1178,
          1186
        ]
      },
      {
        "path": "crates/rpc_sdk/src/root_accounts.rs",
        "bytes": 18853,
        "lines": 525,
        "sha256": "f2fd7641ab10474d264f54285c26412e45d27aa7615ba2f4b83c193de7eb40b4",
        "added": "525",
        "deleted": "0",
        "coverage": "SDK/client signing, response and schema compatibility tracing; focused native/JS coverage",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/rpc_sdk/src/root_accounts.rs",
        "changedHunkLines": [
          1
        ]
      },
      {
        "path": "crates/rpc_sdk/src/wallet_sdk.rs",
        "bytes": 73492,
        "lines": 1948,
        "sha256": "fcbf50cf9707c44f255dbe49b92670b676886cdda2694eb1954e76de0280a89d",
        "added": "285",
        "deleted": "180",
        "coverage": "SDK/client signing, response and schema compatibility tracing; focused native/JS coverage",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/rpc_sdk/src/wallet_sdk.rs",
        "changedHunkLines": [
          30,
          258,
          271,
          273,
          278,
          284,
          302,
          309,
          311,
          315,
          334,
          336,
          353,
          355,
          369,
          376,
          378,
          382,
          399,
          401,
          419,
          421,
          435,
          446,
          448,
          488,
          499,
          501,
          505,
          522,
          544,
          546,
          557,
          563,
          574,
          576,
          616,
          627,
          629,
          633,
          650,
          672,
          674,
          685,
          691,
          702,
          704,
          744,
          755,
          757,
          761,
          778,
          800,
          802,
          813,
          1204,
          1217,
          1219,
          1267,
          1269,
          1317,
          1328,
          1330,
          1334,
          1351,
          1373,
          1375,
          1506,
          1519,
          1521,
          1526,
          1552,
          1555,
          1557,
          1559,
          1568,
          1581,
          1583,
          1588,
          1614,
          1617,
          1619,
          1621,
          1667,
          1673,
          1770,
          1787,
          1790,
          1889
        ]
      },
      {
        "path": "crates/rpc_sdk/tests/cli_owned_certificate.rs",
        "bytes": 11430,
        "lines": 347,
        "sha256": "57440badd8f3bae2ab820f4b6e19ec9794ea260c4d568c0f14635848958ddbf4",
        "added": "1",
        "deleted": "0",
        "coverage": "Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/rpc_sdk/tests/cli_owned_certificate.rs",
        "changedHunkLines": [
          39
        ]
      },
      {
        "path": "crates/rpc_sdk/tests/root_accounts.rs",
        "bytes": 8889,
        "lines": 244,
        "sha256": "d5ef0f998f6de8f9cfce4e97ae3c69b7ef50f4ebbcdfafa0992e1c436af9a29d",
        "added": "244",
        "deleted": "0",
        "coverage": "Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/rpc_sdk/tests/root_accounts.rs",
        "changedHunkLines": [
          1
        ]
      },
      {
        "path": "crates/state_engine/src/codec.rs",
        "bytes": 12230,
        "lines": 375,
        "sha256": "123e8f78ec811f164ae9c9ec3b54548dd26652f00e3b90775f4c8a8e004acd4c",
        "added": "2",
        "deleted": "2",
        "coverage": "File-handle/locking lifetime diff inspection; no independent Linux or crash execution",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/state_engine/src/codec.rs",
        "changedHunkLines": [
          1,
          8,
          117
        ]
      },
      {
        "path": "crates/state_engine/src/migrate.rs",
        "bytes": 6560,
        "lines": 169,
        "sha256": "5f8229cf7cdd6f8ebba2969087cbb876257fef08bb9a79c7f2c8b206fddda271",
        "added": "1",
        "deleted": "2",
        "coverage": "File-handle/locking lifetime diff inspection; no independent Linux or crash execution",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/state_engine/src/migrate.rs",
        "changedHunkLines": [
          67
        ]
      },
      {
        "path": "crates/state_engine/src/pack.rs",
        "bytes": 18603,
        "lines": 530,
        "sha256": "1aa24208aea37e702e7c196586ebee760c3a56e973a037a65bdf66ce5058b2cc",
        "added": "8",
        "deleted": "6",
        "coverage": "File-handle/locking lifetime diff inspection; no independent Linux or crash execution",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/state_engine/src/pack.rs",
        "changedHunkLines": [
          2,
          77,
          82,
          144,
          223,
          428
        ]
      },
      {
        "path": "crates/state_engine/src/resources.rs",
        "bytes": 7675,
        "lines": 233,
        "sha256": "f4e9293c6fd1a708025927bdbb9032ed13dd9ed9d3368cd416938f2d54c621ad",
        "added": "35",
        "deleted": "0",
        "coverage": "File-handle/locking lifetime diff inspection; no independent Linux or crash execution",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/state_engine/src/resources.rs",
        "changedHunkLines": [
          12
        ]
      },
      {
        "path": "crates/state_engine/src/store.rs",
        "bytes": 51213,
        "lines": 1382,
        "sha256": "43a20c15249f4ddc370e3513489b411be0951ad06522d32368d8e37c37f90b9d",
        "added": "65",
        "deleted": "45",
        "coverage": "File-handle/locking lifetime diff inspection; no independent Linux or crash execution",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/state_engine/src/store.rs",
        "changedHunkLines": [
          2,
          19,
          84,
          101,
          155,
          220,
          241,
          243,
          347,
          360,
          365,
          446,
          465,
          502,
          588,
          765,
          884,
          891,
          894,
          921,
          933,
          1068,
          1111,
          1172,
          1306,
          1358
        ]
      },
      {
        "path": "crates/state_engine/src/tree.rs",
        "bytes": 21244,
        "lines": 605,
        "sha256": "e6ddb8fb0ee3246c90a784968f4a1fcd8a619b43511d99b3298d1c8756b7f6d2",
        "added": "8",
        "deleted": "7",
        "coverage": "File-handle/locking lifetime diff inspection; no independent Linux or crash execution",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/state_engine/src/tree.rs",
        "changedHunkLines": [
          2,
          7,
          14,
          19,
          27,
          64,
          96,
          576
        ]
      },
      {
        "path": "crates/storage/src/fastswap_store.rs",
        "bytes": 99569,
        "lines": 2634,
        "sha256": "9c50115f64a986f683b36465dd82b815b9132ef7b9aec2dd6be41373725b1464",
        "added": "9",
        "deleted": "2",
        "coverage": "Ancillary adapter/storage/fixture diff inspection; no independent system-level execution claim",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/storage/src/fastswap_store.rs",
        "changedHunkLines": [
          1400,
          1436,
          1461,
          1912
        ]
      },
      {
        "path": "crates/storage/src/transactional.rs",
        "bytes": 290532,
        "lines": 7390,
        "sha256": "cb398990019854e4da9d0dd6457d9004c552f78325f7d2bb65d62e98d57fded8",
        "added": "1",
        "deleted": "0",
        "coverage": "Ancillary adapter/storage/fixture diff inspection; no independent system-level execution claim",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/storage/src/transactional.rs",
        "changedHunkLines": [
          4858
        ]
      },
      {
        "path": "crates/types/Cargo.toml",
        "bytes": 733,
        "lines": 29,
        "sha256": "771ed9da24dfee6f93acea63267535ba8c09785f150975bb6bea8021113a481d",
        "added": "1",
        "deleted": "0",
        "coverage": "Identity, signing, data-model and compatibility diff inspection; selected native controls",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/types/Cargo.toml",
        "changedHunkLines": [
          14
        ]
      },
      {
        "path": "crates/types/src/account_owned_asset_types.rs",
        "bytes": 174647,
        "lines": 4527,
        "sha256": "046e59841c5bce275b450f91dcbe09cb563e7d20b8a3aa3196d3f788ee71bda7",
        "added": "62",
        "deleted": "2",
        "coverage": "Identity, signing, data-model and compatibility diff inspection; selected native controls",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/types/src/account_owned_asset_types.rs",
        "changedHunkLines": [
          13,
          24,
          52,
          472,
          2852,
          2870
        ]
      },
      {
        "path": "crates/types/src/core_chain.rs",
        "bytes": 59101,
        "lines": 1275,
        "sha256": "a6a8489854c4fe5fa32075a1afdd7342a205d0d65b7fcbdf7a079af2ead231b9",
        "added": "32",
        "deleted": "0",
        "coverage": "Identity, signing, data-model and compatibility diff inspection; selected native controls",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/types/src/core_chain.rs",
        "changedHunkLines": [
          351,
          505,
          532,
          557,
          568,
          1264
        ]
      },
      {
        "path": "crates/types/src/fastpay_recovery_types.rs",
        "bytes": 137291,
        "lines": 3306,
        "sha256": "47a4795d9ef01abbb47a9f9f832281f9d8dbfc16b52600f8643ce7ccc23673fe",
        "added": "32",
        "deleted": "0",
        "coverage": "Identity, signing, data-model and compatibility diff inspection; selected native controls",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/types/src/fastpay_recovery_types.rs",
        "changedHunkLines": [
          59,
          106,
          135,
          938,
          1720,
          1754,
          2291,
          2303
        ]
      },
      {
        "path": "crates/types/src/fastswap_types.rs",
        "bytes": 91765,
        "lines": 2595,
        "sha256": "0099b5c06abdb46c3ca523d0e857569c72aecaf80cc6873b03a831811f373c1a",
        "added": "29",
        "deleted": "0",
        "coverage": "Identity, signing, data-model and compatibility diff inspection; selected native controls",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/types/src/fastswap_types.rs",
        "changedHunkLines": [
          273,
          598,
          623,
          632,
          644,
          664,
          2299
        ]
      },
      {
        "path": "crates/types/src/fx_fix_types.rs",
        "bytes": 14623,
        "lines": 364,
        "sha256": "8ca0b0153c8ca1894cfac0470a2c6a03bdf95055835b0eae1daf555dc602a620",
        "added": "18",
        "deleted": "3",
        "coverage": "Identity, signing, data-model and compatibility diff inspection; selected native controls",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/types/src/fx_fix_types.rs",
        "changedHunkLines": [
          84,
          98,
          260,
          323,
          354
        ]
      },
      {
        "path": "crates/types/src/lib.rs",
        "bytes": 1036,
        "lines": 35,
        "sha256": "c7ccb91d8822dca57367e0a4f033238f98d6782fd9e67b7f3d68136101978ced",
        "added": "2",
        "deleted": "0",
        "coverage": "Identity, signing, data-model and compatibility diff inspection; selected native controls",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/types/src/lib.rs",
        "changedHunkLines": [
          8
        ]
      },
      {
        "path": "crates/types/src/market_nav_asset_types.rs",
        "bytes": 217651,
        "lines": 5382,
        "sha256": "0ea1afc7d6e0e8978eaf9147843c26f5a79b07742719b566c17452e8a845e18b",
        "added": "25",
        "deleted": "0",
        "coverage": "Identity, signing, data-model and compatibility diff inspection; selected native controls",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/types/src/market_nav_asset_types.rs",
        "changedHunkLines": [
          3767,
          4016,
          4079,
          4143,
          4202,
          4266,
          4325,
          5369
        ]
      },
      {
        "path": "crates/types/src/root_accounts.rs",
        "bytes": 2338,
        "lines": 64,
        "sha256": "a498413a17bcc2498377485c4105b865aacb7e89dec68efddd07913e1ec17584",
        "added": "64",
        "deleted": "0",
        "coverage": "Identity, signing, data-model and compatibility diff inspection; selected native controls",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/types/src/root_accounts.rs",
        "changedHunkLines": [
          1
        ]
      },
      {
        "path": "crates/types/src/root_accounts/address.rs",
        "bytes": 3058,
        "lines": 97,
        "sha256": "afa6a98d142816706c7c919e877cd3c3733588771eb166dca018a1e964096ae4",
        "added": "97",
        "deleted": "0",
        "coverage": "Identity, signing, data-model and compatibility diff inspection; selected native controls",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/types/src/root_accounts/address.rs",
        "changedHunkLines": [
          1
        ]
      },
      {
        "path": "crates/types/src/tests.rs",
        "bytes": 184104,
        "lines": 4504,
        "sha256": "356b218a582b72e09e3a0523392c97404d9e6fe13854d806f57f21196f80e922",
        "added": "2",
        "deleted": "0",
        "coverage": "Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/types/src/tests.rs",
        "changedHunkLines": [
          1068
        ]
      },
      {
        "path": "crates/types/src/transactions_mempool_receipts.rs",
        "bytes": 254570,
        "lines": 6574,
        "sha256": "d23acc322863e4f9862202aba989491dd2fc06f12113edd43c75a752567fbed5",
        "added": "260",
        "deleted": "44",
        "coverage": "Identity, signing, data-model and compatibility diff inspection; selected native controls",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/types/src/transactions_mempool_receipts.rs",
        "changedHunkLines": [
          63,
          239,
          248,
          253,
          1022,
          1051,
          1085,
          1159,
          2370,
          2403,
          3803,
          3854,
          3873,
          3915,
          3980,
          4137,
          4311,
          4359,
          4440,
          4451,
          4468,
          4490,
          4508,
          4531,
          4615,
          4800,
          4822,
          4871,
          4880,
          4885,
          4915,
          4968,
          4989,
          5040,
          5046,
          5051,
          5075,
          5081,
          5083,
          5351,
          5360,
          5365,
          5653,
          5662,
          5667,
          5912,
          5921,
          5926,
          6316,
          6337
        ]
      },
      {
        "path": "crates/types/src/transactions_validation_helpers.rs",
        "bytes": 15792,
        "lines": 512,
        "sha256": "0c1ef775fc798f17561d294455569f372e8d4ed86aa37338baafab92a2fda79f",
        "added": "9",
        "deleted": "0",
        "coverage": "Identity, signing, data-model and compatibility diff inspection; selected native controls",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/types/src/transactions_validation_helpers.rs",
        "changedHunkLines": [
          433
        ]
      },
      {
        "path": "docs/integrate/fastpay-for-agents.md",
        "bytes": 13187,
        "lines": 199,
        "sha256": "eb49b674056f6cca5ff7b9832bdcbe071ccb968ba510f2fbb8bf9d221d77e882",
        "added": "23",
        "deleted": "0",
        "coverage": "Documentation/CI contract comparison; author claims kept separate",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/docs/integrate/fastpay-for-agents.md",
        "changedHunkLines": [
          177
        ]
      },
      {
        "path": "docs/status/OPEN-SOURCE-PROOF-PUBLIC-INPUT-INVENTORY-20260716.json",
        "bytes": 86600,
        "lines": 1704,
        "sha256": "abe16d2f56622b50b4a4fc9ae90555e48d9dd48f68a4993d6cdee84db440fad4",
        "added": "4",
        "deleted": "4",
        "coverage": "Documentation/CI contract comparison; author claims kept separate",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/docs/status/OPEN-SOURCE-PROOF-PUBLIC-INPUT-INVENTORY-20260716.json",
        "changedHunkLines": [
          105,
          118,
          122
        ]
      },
      {
        "path": "python/postfiat_rpc/operation_schemas.json",
        "bytes": 31279,
        "lines": 1034,
        "sha256": "81ad0305c471421382f2aaf9b62c355b30c2ebe8ce0cf9995606ada7f82d94ec",
        "added": "20",
        "deleted": "0",
        "coverage": "SDK/client signing, response and schema compatibility tracing; focused native/JS coverage",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/python/postfiat_rpc/operation_schemas.json",
        "changedHunkLines": [
          4,
          15,
          56,
          196,
          221,
          231
        ]
      },
      {
        "path": "scripts/test-appointed-account-kinds",
        "bytes": 2823,
        "lines": 58,
        "sha256": "088c70edd0a4a7d259be2cea671f0d47b28e17f941ac29a25897ed4240186d33",
        "added": "58",
        "deleted": "0",
        "coverage": "Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/scripts/test-appointed-account-kinds",
        "changedHunkLines": [
          1
        ]
      },
      {
        "path": "scripts/test-root-account-wallet-cli",
        "bytes": 7094,
        "lines": 122,
        "sha256": "aaac65de1d9ba75038492244bdde5e3b2a2d9fab4baeccca94e178ed1cbeb54a",
        "added": "122",
        "deleted": "0",
        "coverage": "Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/scripts/test-root-account-wallet-cli",
        "changedHunkLines": [
          1
        ]
      },
      {
        "path": "scripts/test-root-request-size-limits",
        "bytes": 5324,
        "lines": 108,
        "sha256": "3027081c6019b28642b3d42e1025d38feb97e83e50fd0db7401f2c6aa25f909d",
        "added": "108",
        "deleted": "0",
        "coverage": "Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/scripts/test-root-request-size-limits",
        "changedHunkLines": [
          1
        ]
      },
      {
        "path": "third_party/fips204/src/lib.rs",
        "bytes": 36481,
        "lines": 736,
        "sha256": "22d4c473417b1dd9af1ddc0facbc2908b223d3c721a2bea0e7f581f77c92a9c8",
        "added": "4",
        "deleted": "3",
        "coverage": "Identity, signing, data-model and compatibility diff inspection; selected native controls",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/third_party/fips204/src/lib.rs",
        "changedHunkLines": [
          419
        ]
      },
      {
        "path": "third_party/fips205/src/lib.rs",
        "bytes": 53102,
        "lines": 1139,
        "sha256": "5a7fbc718de3369b146f3ae165078ca79b60ff8e0fbb6de623a41499df924968",
        "added": "2",
        "deleted": "1",
        "coverage": "Identity, signing, data-model and compatibility diff inspection; selected native controls",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/third_party/fips205/src/lib.rs",
        "changedHunkLines": [
          437,
          448
        ]
      },
      {
        "path": "tools/x402-facilitator/fastpay-rpc-v2.js",
        "bytes": 16153,
        "lines": 478,
        "sha256": "f76507561a370fba0e5e12c1f7501f3d698b72aef52888b1fed98decb7e453c4",
        "added": "11",
        "deleted": "7",
        "coverage": "SDK/client signing, response and schema compatibility tracing; focused native/JS coverage",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/tools/x402-facilitator/fastpay-rpc-v2.js",
        "changedHunkLines": [
          15,
          145,
          242,
          259,
          262,
          271,
          291,
          426
        ]
      },
      {
        "path": "tools/x402-facilitator/package.json",
        "bytes": 510,
        "lines": 13,
        "sha256": "a4efb22238b5dbfdfe6cbfbc68d6987ed5bf894f98d10438ba0427b3a0b92425",
        "added": "1",
        "deleted": "1",
        "coverage": "SDK/client signing, response and schema compatibility tracing; focused native/JS coverage",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/tools/x402-facilitator/package.json",
        "changedHunkLines": [
          10
        ]
      },
      {
        "path": "tools/x402-facilitator/test_request_size_limits.js",
        "bytes": 1552,
        "lines": 27,
        "sha256": "ad06a1ec1af803b57cd91218678b80f3d3904cdd30cd6c5f72ce22a9569f2eed",
        "added": "27",
        "deleted": "0",
        "coverage": "Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records",
        "sourceUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/tools/x402-facilitator/test_request_size_limits.js",
        "changedHunkLines": [
          1
        ]
      }
    ],
    "additionalDependencyHashes": [
      {
        "path": "crates/rpc_sdk/src/protocol_response_helpers.rs",
        "bytes": 44520,
        "sha256": "c0dd1423ac3f32c56483f1e48c3d2b0406c42ba5cafadb3d28a15f7bfb2161fc"
      },
      {
        "path": "Cargo.toml",
        "bytes": 1966,
        "sha256": "757a530adbb3631aae6bedfa0d689b906cd72caa0d5a528ae706f049b96bf76a"
      },
      {
        "path": "rust-toolchain.toml",
        "bytes": 86,
        "sha256": "24ef3b9d3edbd850aa386cb0a98e10450b0030991a4537cb359f54d49dbbb33a"
      }
    ],
    "coverage": [
      {
        "area": "Stable root identity",
        "path": "crates/types/src/root_accounts/address.rs",
        "line": 37,
        "source": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/types/src/root_accounts/address.rs#L37",
        "evidence": "Canonical address/domain-hash inspection; SDK address integration and native identity controls"
      },
      {
        "area": "Epoch history and permanent index",
        "path": "crates/types/src/account_owned_asset_types.rs",
        "line": 38,
        "source": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/types/src/account_owned_asset_types.rs#L38",
        "evidence": "Exclusive start/end, same-height empty interval, epoch0/MAX and permanent index native assertions"
      },
      {
        "area": "Root edits and replay atomicity",
        "path": "crates/execution/src/root_accounts.rs",
        "line": 2,
        "source": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/root_accounts.rs#L2",
        "evidence": "Root signature/cache, permanent key reuse and guard epoch source trace; original real execution controls"
      },
      {
        "area": "Current signing authorization",
        "path": "crates/execution/src/entrypoints.rs",
        "line": 208,
        "source": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/entrypoints.rs#L208",
        "evidence": "Exact current key/epoch and root/everyday sequence paths; ten negative envelopes and current positive"
      },
      {
        "area": "FastPay current/historical authorization",
        "path": "crates/execution/src/owned_transfer_recovery.rs",
        "line": 201,
        "source": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/owned_transfer_recovery.rs#L201",
        "evidence": "Current vote/cancel versus certified historical order, windows/retirement; 34 native recovery tests"
      },
      {
        "area": "FastPay direct path",
        "path": "crates/execution/src/owned_transfer.rs",
        "line": 1,
        "source": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/owned_transfer.rs#L1",
        "evidence": "Stable object identity, direct/recovery boundaries and guard tracing"
      },
      {
        "area": "FastSwap historical/current signing",
        "path": "crates/execution/src/fastswap.rs",
        "line": 405,
        "source": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/fastswap.rs#L405",
        "evidence": "Certified historical authority gated by certificate path; 6 native root-profile tests"
      },
      {
        "area": "Bridge authorization",
        "path": "crates/execution/src/fastswap_bridge.rs",
        "line": 986,
        "source": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/execution/src/fastswap_bridge.rs#L986",
        "evidence": "Issuer/current appointment, destinations, retry/atomicity; 5 native root-profile tests"
      },
      {
        "area": "Mempool ordering",
        "path": "crates/node/src/mempool_proposals.rs",
        "line": 222,
        "source": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/mempool_proposals.rs#L222",
        "evidence": "Protective-control ordering, bounded capacity and ordinary invalidation source trace only"
      },
      {
        "area": "Pending snapshot",
        "path": "crates/node/src/admission_snapshot.rs",
        "line": 17,
        "source": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/admission_snapshot.rs#L17",
        "evidence": "Pending-view base/version locking and root overlay source trace only"
      },
      {
        "area": "Replay/rollback",
        "path": "crates/node/src/block_replay_wallet.rs",
        "line": 54,
        "source": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/block_replay_wallet.rs#L54",
        "evidence": "Anchor/window filtering and dependent replay source trace only; no node campaign"
      },
      {
        "area": "Node recovery",
        "path": "crates/node/src/fastpay_recovery_node.rs",
        "line": 77,
        "source": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/fastpay_recovery_node.rs#L77",
        "evidence": "Journal/tip/guard handling and reservation source trace; no live network"
      },
      {
        "area": "Offline root and restore",
        "path": "crates/rpc_sdk/src/root_accounts.rs",
        "line": 91,
        "source": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/rpc_sdk/src/root_accounts.rs#L91",
        "evidence": "Domain-bound SLH/HKDF restore, consent and context separation; SDK and original native tests"
      },
      {
        "area": "Offline CLI file handling",
        "path": "crates/rpc_sdk/src/bin/root_account.rs",
        "line": 41,
        "source": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/rpc_sdk/src/bin/root_account.rs#L41",
        "evidence": "Bounded input, private output and atomic non-clobber; 2 SDK integration tests"
      },
      {
        "area": "Everyday SDK",
        "path": "crates/rpc_sdk/src/wallet_sdk.rs",
        "line": 1537,
        "source": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/rpc_sdk/src/wallet_sdk.rs#L1537",
        "evidence": "Epoch-bound ordinary/lane signing and canonical destination tracing"
      },
      {
        "area": "Queries and fee quote",
        "path": "crates/node/src/lifecycle_queries.rs",
        "line": 2730,
        "source": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/lifecycle_queries.rs#L2730",
        "evidence": "Stable owner queries and root sequence/fee source tracing; original SDK response fixtures"
      },
      {
        "area": "Typed fee decoder",
        "path": "crates/rpc_sdk/src/protocol_response_helpers.rs",
        "line": 530,
        "source": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/rpc_sdk/src/protocol_response_helpers.rs#L530",
        "evidence": "Unchanged dependency: BUG1 reproduced through real SDK APIs"
      },
      {
        "area": "Guard response validation",
        "path": "crates/rpc_sdk/src/response_validation.rs",
        "line": 4418,
        "source": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/rpc_sdk/src/response_validation.rs#L4418",
        "evidence": "BUG2 reproduced through real SDK; signer classification and fee exception source-traced"
      },
      {
        "area": "Default profile",
        "path": "crates/types/src/core_chain.rs",
        "line": 354,
        "source": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/types/src/core_chain.rs#L354",
        "evidence": "Opt-in genesis branch and omitted optional fields; feature-disabled types 302 pass/1 ignored"
      },
      {
        "area": "State commitment",
        "path": "crates/node/src/state_commitment.rs",
        "line": 2269,
        "source": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/node/src/state_commitment.rs#L2269",
        "evidence": "Conditional root fields/history/protected fees source trace; no archive replay"
      },
      {
        "area": "Frame sizing",
        "path": "tools/x402-facilitator/test_request_size_limits.js",
        "line": 20,
        "source": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/tools/x402-facilitator/test_request_size_limits.js#L20",
        "evidence": "JS script exit0; root/128-vote and legacy frame boundary assertions"
      },
      {
        "area": "File lock lifetime",
        "path": "crates/state_engine/src/resources.rs",
        "line": 12,
        "source": "https://github.com/postfiatorg/postfiatl1v2/blob/69f7347a5ba39b77a3129b8dae9512f35a35a3a2/crates/state_engine/src/resources.rs#L12",
        "evidence": "RAII store lock diff inspection only; separate keyed-ledger work excluded"
      }
    ],
    "scope": "Complete changed-file inventory and diff-oriented coverage. Depth varies as labeled; focused native execution is not exhaustive manual or runtime validation of every line."
  },
  "files": {
    "original_controls.rs": {
      "content": "// Independent PR556 controls. All fixed entropy is disposable public test material.\nuse postfiat_crypto_provider::{bytes_to_hex, hex_to_bytes, signature};\nuse postfiat_rpc_sdk::root_accounts::{Domain,RootBackup,EverydayBackup,Operation,sign_control,sign_fastpay_guard};\nuse postfiat_types::{*,root_accounts::*};\nuse postfiat_execution::{execute_asset_transaction,execute_transfer,genesis_hash};\nfn day(n:u8)->EverydayBackup {\n let k=signature::keygen_from_seed(EVERYDAY,&[n;32]).unwrap();\n serde_json::from_value(serde_json::json!({\"profile\":1,\"scheme\":EVERYDAY.algorithm_id(),\"seed\":vec![n;32],\"public_hex\":bytes_to_hex(&k.public_key)})).unwrap()\n}\nstruct F { g:Genesis,d:Domain,r:RootBackup,a:EverydayBackup,b:EverydayBackup,l:LedgerState }\nfn fixture()->F {\n let mut g=Genesis::new(\"review556-synthetic\");g.protocol_version=2;g.root_account_hash=Some(ChainHash::Sha3_384);\n let d=Domain{chain_id:g.chain_id.clone(),genesis:hex_to_bytes(&genesis_hash(&g)).unwrap().try_into().unwrap(),protocol_version:2,chain_hash:ChainHash::Sha3_384};\n let r=RootBackup::from_entropy(&d,&[91;32]).unwrap();let a=day(92);let b=day(93);\n let mut l=LedgerState::new(vec![Account::new(r.address.to_string(),100000,None)]);l.everyday_key_owners=Some(Default::default());\n let c=a.consent(&d,r.address,0).unwrap();let tx:SignedAssetTransaction=serde_json::from_slice(&sign_control(&r,&d,Operation::Appoint(c),1,0,500).unwrap()).unwrap();\n assert!(execute_asset_transaction(&g,&mut l,&tx,3).accepted);\n // Fund the protective reserve through the real everyday execution path.\n let op=AssetTransactionOperation::FundProtection(FundProtection{funder:r.address.to_string(),recipient:r.address.to_string(),amount:2000});\n let u=UnsignedAssetTransaction{chain_id:g.chain_id.clone(),genesis_hash:genesis_hash(&g),protocol_version:2,address_namespace:ADDRESS_NAMESPACE.into(),transaction_kind:op.transaction_kind().into(),signature_algorithm_id:EVERYDAY.algorithm_id().into(),source:r.address.to_string(),fee:100,sequence:1,operation:op};\n let signed=SignedAssetTransaction{algorithm_id:EVERYDAY.algorithm_id().into(),public_key_hex:bytes_to_hex(&a.restore().unwrap().public_key),signature_hex:bytes_to_hex(&a.sign(1,&u.signing_bytes()).unwrap()),unsigned:u};\n let funded=execute_asset_transaction(&g,&mut l,&signed,4);assert!(funded.accepted,\"{funded:?}\");assert_eq!(l.account(&r.address.to_string()).unwrap().root_authority.as_ref().unwrap().protection_fees,2000);\n F{g,d,r,a,b,l}\n}\nfn rotate(f:&mut F,height:u64) {\n let c=f.b.consent(&f.d,f.r.address,1).unwrap();let tx=serde_json::from_slice(&sign_control(&f.r,&f.d,Operation::Replace(c),2,1,500).unwrap()).unwrap();\n let rec=execute_asset_transaction(&f.g,&mut f.l,&tx,height);assert!(rec.accepted,\"{rec:?}\");\n}\nfn spend(f:&F,k:&EverydayBackup,epoch:u64)->SignedTransfer {\n let u=UnsignedTransfer{chain_id:f.g.chain_id.clone(),genesis_hash:genesis_hash(&f.g),protocol_version:2,address_namespace:ADDRESS_NAMESPACE.into(),transaction_kind:TRANSFER_TRANSACTION_KIND.into(),signature_algorithm_id:EVERYDAY.algorithm_id().into(),from:f.r.address.to_string(),to:RootAddress([55;32]).to_string(),amount:100,fee:100,sequence:f.l.account(&f.r.address.to_string()).unwrap().sequence+1};\n SignedTransfer{public_key_hex:bytes_to_hex(&k.restore().unwrap().public_key),algorithm_id:EVERYDAY.algorithm_id().into(),signature_hex:bytes_to_hex(&k.sign(epoch,&u.signing_bytes()).unwrap()),unsigned:u}\n}\n#[test] fn epoch_rotation_guard_boundary_and_permanent_identity() {\n let mut f=fixture();rotate(&mut f,10);\n let owner=f.r.address.to_string();let a=f.l.account(&owner).unwrap();let auth=a.root_authority.as_ref().unwrap();\n assert!(auth.epoch_at_start(1,3).is_some());assert!(auth.epoch_at_start(1,9).is_some());assert!(auth.epoch_at_start(1,10).is_none());assert!(auth.epoch_at_start(2,10).is_some());assert!(auth.epoch_at_start(0,3).is_none());assert!(auth.epoch_at_start(u64::MAX,10).is_none());\n let guard=serde_json::from_slice(&sign_fastpay_guard(&f.r,&f.d,2,true,500).unwrap()).unwrap();\n let seq=a.sequence;assert!(execute_asset_transaction(&f.g,&mut f.l,&guard,10).accepted);\n let a=f.l.account(&owner).unwrap();let auth=a.root_authority.as_ref().unwrap();assert_eq!(a.sequence,seq);assert_eq!(auth.epoch,3);\n assert!(auth.epoch_at_start(2,10).is_none(),\"same-height replaced epoch is empty\");assert!(auth.epoch_at_start(3,10).unwrap().guard);\n for (k,e) in [(&f.a,1),(&f.b,3)] {let fp=everyday_key_fingerprint(&k.restore().unwrap().public_key);let row=&f.l.everyday_key_owners.as_ref().unwrap()[&fp];assert_eq!(row.owner,owner);assert_eq!(row.epoch,e);}\n let before=f.l.clone();assert!(!execute_asset_transaction(&f.g,&mut f.l,&guard,11).accepted);assert_eq!(f.l,before);\n println!(\"rotation3->10, exclusive boundary, same-height guard epoch, permanent old/current binding and control replay atomicity passed\");\n}\n#[test] fn rotation_rejects_old_new_wrong_epoch_and_altered_envelopes_atomically() {\n let mut f=fixture();rotate(&mut f,10);let before=f.l.clone();\n let valid=spend(&f,&f.b,2);let mut cases=vec![spend(&f,&f.a,1),spend(&f,&f.a,2),spend(&f,&f.b,1),spend(&f,&f.b,u64::MAX)];\n let mut bad=valid.clone();bad.unsigned.chain_id=\"foreign-chain\".into();cases.push(bad);\n let mut bad=valid.clone();bad.unsigned.genesis_hash=\"aa\".repeat(48);cases.push(bad);\n let mut bad=valid.clone();bad.unsigned.protocol_version+=1;cases.push(bad);\n let mut bad=valid.clone();bad.unsigned.amount+=1;cases.push(bad);\n let mut bad=valid.clone();bad.public_key_hex=bytes_to_hex(&f.a.restore().unwrap().public_key);cases.push(bad);\n let mut bad=valid.clone();bad.signature_hex.replace_range(0..2,\"ff\");cases.push(bad);\n for (i,bad) in cases.iter().enumerate(){assert!(!execute_transfer(&f.g,&mut f.l,bad).accepted,\"negative {i}\");assert_eq!(f.l,before,\"negative {i} changed state\");}\n let positive=execute_transfer(&f.g,&mut f.l,&valid);assert!(positive.accepted,\"{positive:?}\");assert_eq!(f.l.account(&f.r.address.to_string()).unwrap().sequence,2);\n println!(\"10 negative signed-envelope controls unchanged; current key/epoch positive accepted\");\n}\n#[test] fn root_restore_and_consent_domains_are_bound() {\n let f=fixture();for i in 0..4 {let mut d=f.d.clone();match i{0=>d.chain_id.push('x'),1=>d.genesis[0]^=1,2=>d.protocol_version+=1,_=>d.chain_hash=ChainHash::Sha384};assert!(f.r.public_key(&d).is_err());}\n let c=f.b.consent(&f.d,f.r.address,1).unwrap();\n assert!(c.verify_consent(&f.d.chain_id,&bytes_to_hex(&f.d.genesis),2).is_ok());\n for i in 0..3 {let mut c=c.clone();match i{0=>c.account=RootAddress([77;32]).to_string(),1=>c.epoch=2,_=>c.everyday_public_key_base64=f.a.consent(&f.d,f.r.address,1).unwrap().everyday_public_key_base64};assert!(c.verify_consent(&f.d.chain_id,&bytes_to_hex(&f.d.genesis),2).is_err());}\n assert!(sign_control(&f.r,&f.d,Operation::Replace(c.clone()),3,1,500).is_err());assert!(sign_control(&f.r,&f.d,Operation::Appoint(c),1,0,500).is_err());assert!(f.a.sign(0,b\"no appointment\").is_err());\n let pk=f.b.restore().unwrap();let sig=f.b.sign(2,b\"lane-binding\").unwrap();assert!(signature::verify(EVERYDAY,&pk.public_key,&everyday_context(2),b\"lane-binding\",&sig).is_ok());assert!(signature::verify(EVERYDAY,&pk.public_key,&everyday_lane_context(b\"foreign-lane\",2),b\"lane-binding\",&sig).is_err());\n println!(\"4 restore-domain, 3 consent mutation, 3 signer precondition and cross-lane controls passed\");\n}\n#[test] fn previously_appointed_key_cannot_be_reappointed() {\n let mut f=fixture();rotate(&mut f,10);let c=f.a.consent(&f.d,f.r.address,2).unwrap();let tx=serde_json::from_slice(&sign_control(&f.r,&f.d,Operation::Replace(c),3,2,500).unwrap()).unwrap();let before=f.l.clone();assert!(!execute_asset_transaction(&f.g,&mut f.l,&tx,11).accepted);assert_eq!(before,f.l);println!(\"native permanent key reuse rejection is atomic\");\n}\n#[test] fn default_profile_serialization_omits_root_extensions() {\n let g=Genesis::new(\"legacy\");assert!(serde_json::to_value(&g).unwrap().get(\"root_account_hash\").is_none());\n let a=Account::new(\"pfabc\",1,None);assert!(serde_json::to_value(&a).unwrap().get(\"root_authority\").is_none());\n let l=LedgerState::new(vec![a]);assert!(serde_json::to_value(&l).unwrap().get(\"everyday_key_owners\").is_none());\n let object=OwnedObject{id:\"x\".into(),version:1,owner_pubkey_hex:\"00\".into(),owner_address:None,value:1,asset:\"PFT\".into()};assert!(serde_json::to_value(&object).unwrap().get(\"owner_address\").is_none());\n println!(\"legacy genesis/account/ledger/object extension omission passed in feature-enabled build\");\n}\n",
      "sha256": "f38ab0a6b8751f489a78927e0d1bb65324953351037f058784bb252f487a51e9",
      "originalRawSha256": "f38ab0a6b8751f489a78927e0d1bb65324953351037f058784bb252f487a51e9",
      "onlyPathRedactions": false
    },
    "original_controls_initial.rs": {
      "content": "// Independent PR556 controls. All fixed entropy is disposable public test material.\nuse postfiat_crypto_provider::{bytes_to_hex, hex_to_bytes, signature};\nuse postfiat_rpc_sdk::root_accounts::{Domain,RootBackup,EverydayBackup,Operation,sign_control,sign_fastpay_guard};\nuse postfiat_types::{*,root_accounts::*};\nuse postfiat_execution::{execute_asset_transaction,execute_transfer,genesis_hash};\nfn day(n:u8)->EverydayBackup {\n let k=signature::keygen_from_seed(EVERYDAY,&[n;32]).unwrap();\n serde_json::from_value(serde_json::json!({\"profile\":1,\"scheme\":EVERYDAY.algorithm_id(),\"seed\":vec![n;32],\"public_hex\":bytes_to_hex(&k.public_key)})).unwrap()\n}\nstruct F { g:Genesis,d:Domain,r:RootBackup,a:EverydayBackup,b:EverydayBackup,l:LedgerState }\nfn fixture()->F {\n let mut g=Genesis::new(\"review556-synthetic\");g.protocol_version=2;g.root_account_hash=Some(ChainHash::Sha3_384);\n let d=Domain{chain_id:g.chain_id.clone(),genesis:hex_to_bytes(&genesis_hash(&g)).unwrap().try_into().unwrap(),protocol_version:2,chain_hash:ChainHash::Sha3_384};\n let r=RootBackup::from_entropy(&d,&[91;32]).unwrap();let a=day(92);let b=day(93);\n let mut l=LedgerState::new(vec![Account::new(r.address.to_string(),100000,None)]);l.everyday_key_owners=Some(Default::default());\n let c=a.consent(&d,r.address,0).unwrap();let tx:SignedAssetTransaction=serde_json::from_slice(&sign_control(&r,&d,Operation::Appoint(c),1,0,500).unwrap()).unwrap();\n assert!(execute_asset_transaction(&g,&mut l,&tx,3).accepted);\n F{g,d,r,a,b,l}\n}\nfn rotate(f:&mut F,height:u64) {\n let c=f.b.consent(&f.d,f.r.address,1).unwrap();let tx=serde_json::from_slice(&sign_control(&f.r,&f.d,Operation::Replace(c),2,1,500).unwrap()).unwrap();\n let rec=execute_asset_transaction(&f.g,&mut f.l,&tx,height);assert!(rec.accepted,\"{rec:?}\");\n}\nfn spend(f:&F,k:&EverydayBackup,epoch:u64)->SignedTransfer {\n let u=UnsignedTransfer{chain_id:f.g.chain_id.clone(),genesis_hash:genesis_hash(&f.g),protocol_version:2,address_namespace:ADDRESS_NAMESPACE.into(),transaction_kind:TRANSFER_TRANSACTION_KIND.into(),signature_algorithm_id:EVERYDAY.algorithm_id().into(),from:f.r.address.to_string(),to:RootAddress([55;32]).to_string(),amount:5,fee:100,sequence:1};\n SignedTransfer{public_key_hex:bytes_to_hex(&k.restore().unwrap().public_key),algorithm_id:EVERYDAY.algorithm_id().into(),signature_hex:bytes_to_hex(&k.sign(epoch,&u.signing_bytes()).unwrap()),unsigned:u}\n}\n#[test] fn epoch_rotation_guard_boundary_and_permanent_identity() {\n let mut f=fixture();rotate(&mut f,10);\n let owner=f.r.address.to_string();let a=f.l.account(&owner).unwrap();let auth=a.root_authority.as_ref().unwrap();\n assert!(auth.epoch_at_start(1,3).is_some());assert!(auth.epoch_at_start(1,9).is_some());assert!(auth.epoch_at_start(1,10).is_none());assert!(auth.epoch_at_start(2,10).is_some());assert!(auth.epoch_at_start(0,3).is_none());assert!(auth.epoch_at_start(u64::MAX,10).is_none());\n let guard=serde_json::from_slice(&sign_fastpay_guard(&f.r,&f.d,2,true,500).unwrap()).unwrap();\n let seq=a.sequence;assert!(execute_asset_transaction(&f.g,&mut f.l,&guard,10).accepted);\n let a=f.l.account(&owner).unwrap();let auth=a.root_authority.as_ref().unwrap();assert_eq!(a.sequence,seq);assert_eq!(auth.epoch,3);\n assert!(auth.epoch_at_start(2,10).is_none(),\"same-height replaced epoch is empty\");assert!(auth.epoch_at_start(3,10).unwrap().guard);\n for (k,e) in [(&f.a,1),(&f.b,3)] {let fp=everyday_key_fingerprint(&k.restore().unwrap().public_key);let row=&f.l.everyday_key_owners.as_ref().unwrap()[&fp];assert_eq!(row.owner,owner);assert_eq!(row.epoch,e);}\n let before=f.l.clone();assert!(!execute_asset_transaction(&f.g,&mut f.l,&guard,11).accepted);assert_eq!(f.l,before);\n println!(\"rotation3->10, exclusive boundary, same-height guard epoch, permanent old/current binding and control replay atomicity passed\");\n}\n#[test] fn rotation_rejects_old_new_wrong_epoch_and_altered_envelopes_atomically() {\n let mut f=fixture();rotate(&mut f,10);let before=f.l.clone();\n let valid=spend(&f,&f.b,2);let mut cases=vec![spend(&f,&f.a,1),spend(&f,&f.a,2),spend(&f,&f.b,1),spend(&f,&f.b,u64::MAX)];\n let mut bad=valid.clone();bad.unsigned.chain_id=\"foreign-chain\".into();cases.push(bad);\n let mut bad=valid.clone();bad.unsigned.genesis_hash=\"aa\".repeat(48);cases.push(bad);\n let mut bad=valid.clone();bad.unsigned.protocol_version+=1;cases.push(bad);\n let mut bad=valid.clone();bad.unsigned.amount+=1;cases.push(bad);\n let mut bad=valid.clone();bad.public_key_hex=bytes_to_hex(&f.a.restore().unwrap().public_key);cases.push(bad);\n let mut bad=valid.clone();bad.signature_hex.replace_range(0..2,\"ff\");cases.push(bad);\n for (i,bad) in cases.iter().enumerate(){assert!(!execute_transfer(&f.g,&mut f.l,bad).accepted,\"negative {i}\");assert_eq!(f.l,before,\"negative {i} changed state\");}\n assert!(execute_transfer(&f.g,&mut f.l,&valid).accepted);assert_eq!(f.l.account(&f.r.address.to_string()).unwrap().sequence,1);\n println!(\"10 negative signed-envelope controls unchanged; current key/epoch positive accepted\");\n}\n#[test] fn root_restore_and_consent_domains_are_bound() {\n let f=fixture();for i in 0..4 {let mut d=f.d.clone();match i{0=>d.chain_id.push('x'),1=>d.genesis[0]^=1,2=>d.protocol_version+=1,_=>d.chain_hash=ChainHash::Sha384};assert!(f.r.public_key(&d).is_err());}\n let c=f.b.consent(&f.d,f.r.address,1).unwrap();\n assert!(c.verify_consent(&f.d.chain_id,&bytes_to_hex(&f.d.genesis),2).is_ok());\n for i in 0..3 {let mut c=c.clone();match i{0=>c.account=RootAddress([77;32]).to_string(),1=>c.epoch=2,_=>c.everyday_public_key_base64=f.a.consent(&f.d,f.r.address,1).unwrap().everyday_public_key_base64};assert!(c.verify_consent(&f.d.chain_id,&bytes_to_hex(&f.d.genesis),2).is_err());}\n assert!(sign_control(&f.r,&f.d,Operation::Replace(c.clone()),3,1,500).is_err());assert!(sign_control(&f.r,&f.d,Operation::Appoint(c),1,0,500).is_err());assert!(f.a.sign(0,b\"no appointment\").is_err());\n let pk=f.b.restore().unwrap();let sig=f.b.sign(2,b\"lane-binding\").unwrap();assert!(signature::verify(EVERYDAY,&pk.public_key,&everyday_context(2),b\"lane-binding\",&sig).is_ok());assert!(signature::verify(EVERYDAY,&pk.public_key,&everyday_lane_context(b\"foreign-lane\",2),b\"lane-binding\",&sig).is_err());\n println!(\"4 restore-domain, 3 consent mutation, 3 signer precondition and cross-lane controls passed\");\n}\n#[test] fn previously_appointed_key_cannot_be_reappointed() {\n let mut f=fixture();rotate(&mut f,10);let c=f.a.consent(&f.d,f.r.address,2).unwrap();let tx=serde_json::from_slice(&sign_control(&f.r,&f.d,Operation::Replace(c),3,2,500).unwrap()).unwrap();let before=f.l.clone();assert!(!execute_asset_transaction(&f.g,&mut f.l,&tx,11).accepted);assert_eq!(before,f.l);println!(\"native permanent key reuse rejection is atomic\");\n}\n#[test] fn default_profile_serialization_omits_root_extensions() {\n let g=Genesis::new(\"legacy\");assert!(serde_json::to_value(&g).unwrap().get(\"root_account_hash\").is_none());\n let a=Account::new(\"pfabc\",1,None);assert!(serde_json::to_value(&a).unwrap().get(\"root_authority\").is_none());\n let l=LedgerState::new(vec![a]);assert!(serde_json::to_value(&l).unwrap().get(\"everyday_key_owners\").is_none());\n let object=OwnedObject{id:\"x\".into(),version:1,owner_pubkey_hex:\"00\".into(),owner_address:None,value:1,asset:\"PFT\".into()};assert!(serde_json::to_value(&object).unwrap().get(\"owner_address\").is_none());\n println!(\"legacy genesis/account/ledger/object extension omission passed in feature-enabled build\");\n}\n",
      "sha256": "6c4ab9cc368d5eb4a720c73ddca32a62736a1b4f85d87f8399fb6acc74224501",
      "originalRawSha256": "6c4ab9cc368d5eb4a720c73ddca32a62736a1b4f85d87f8399fb6acc74224501",
      "onlyPathRedactions": false
    },
    "original_controls_before_amount_fix.rs": {
      "content": "// Independent PR556 controls. All fixed entropy is disposable public test material.\nuse postfiat_crypto_provider::{bytes_to_hex, hex_to_bytes, signature};\nuse postfiat_rpc_sdk::root_accounts::{Domain,RootBackup,EverydayBackup,Operation,sign_control,sign_fastpay_guard};\nuse postfiat_types::{*,root_accounts::*};\nuse postfiat_execution::{execute_asset_transaction,execute_transfer,genesis_hash};\nfn day(n:u8)->EverydayBackup {\n let k=signature::keygen_from_seed(EVERYDAY,&[n;32]).unwrap();\n serde_json::from_value(serde_json::json!({\"profile\":1,\"scheme\":EVERYDAY.algorithm_id(),\"seed\":vec![n;32],\"public_hex\":bytes_to_hex(&k.public_key)})).unwrap()\n}\nstruct F { g:Genesis,d:Domain,r:RootBackup,a:EverydayBackup,b:EverydayBackup,l:LedgerState }\nfn fixture()->F {\n let mut g=Genesis::new(\"review556-synthetic\");g.protocol_version=2;g.root_account_hash=Some(ChainHash::Sha3_384);\n let d=Domain{chain_id:g.chain_id.clone(),genesis:hex_to_bytes(&genesis_hash(&g)).unwrap().try_into().unwrap(),protocol_version:2,chain_hash:ChainHash::Sha3_384};\n let r=RootBackup::from_entropy(&d,&[91;32]).unwrap();let a=day(92);let b=day(93);\n let mut l=LedgerState::new(vec![Account::new(r.address.to_string(),100000,None)]);l.everyday_key_owners=Some(Default::default());\n let c=a.consent(&d,r.address,0).unwrap();let tx:SignedAssetTransaction=serde_json::from_slice(&sign_control(&r,&d,Operation::Appoint(c),1,0,500).unwrap()).unwrap();\n assert!(execute_asset_transaction(&g,&mut l,&tx,3).accepted);\n // Fund the protective reserve through the real everyday execution path.\n let op=AssetTransactionOperation::FundProtection(FundProtection{funder:r.address.to_string(),recipient:r.address.to_string(),amount:2000});\n let u=UnsignedAssetTransaction{chain_id:g.chain_id.clone(),genesis_hash:genesis_hash(&g),protocol_version:2,address_namespace:ADDRESS_NAMESPACE.into(),transaction_kind:op.transaction_kind().into(),signature_algorithm_id:EVERYDAY.algorithm_id().into(),source:r.address.to_string(),fee:100,sequence:1,operation:op};\n let signed=SignedAssetTransaction{algorithm_id:EVERYDAY.algorithm_id().into(),public_key_hex:bytes_to_hex(&a.restore().unwrap().public_key),signature_hex:bytes_to_hex(&a.sign(1,&u.signing_bytes()).unwrap()),unsigned:u};\n let funded=execute_asset_transaction(&g,&mut l,&signed,4);assert!(funded.accepted,\"{funded:?}\");assert_eq!(l.account(&r.address.to_string()).unwrap().root_authority.as_ref().unwrap().protection_fees,2000);\n F{g,d,r,a,b,l}\n}\nfn rotate(f:&mut F,height:u64) {\n let c=f.b.consent(&f.d,f.r.address,1).unwrap();let tx=serde_json::from_slice(&sign_control(&f.r,&f.d,Operation::Replace(c),2,1,500).unwrap()).unwrap();\n let rec=execute_asset_transaction(&f.g,&mut f.l,&tx,height);assert!(rec.accepted,\"{rec:?}\");\n}\nfn spend(f:&F,k:&EverydayBackup,epoch:u64)->SignedTransfer {\n let u=UnsignedTransfer{chain_id:f.g.chain_id.clone(),genesis_hash:genesis_hash(&f.g),protocol_version:2,address_namespace:ADDRESS_NAMESPACE.into(),transaction_kind:TRANSFER_TRANSACTION_KIND.into(),signature_algorithm_id:EVERYDAY.algorithm_id().into(),from:f.r.address.to_string(),to:RootAddress([55;32]).to_string(),amount:5,fee:100,sequence:f.l.account(&f.r.address.to_string()).unwrap().sequence+1};\n SignedTransfer{public_key_hex:bytes_to_hex(&k.restore().unwrap().public_key),algorithm_id:EVERYDAY.algorithm_id().into(),signature_hex:bytes_to_hex(&k.sign(epoch,&u.signing_bytes()).unwrap()),unsigned:u}\n}\n#[test] fn epoch_rotation_guard_boundary_and_permanent_identity() {\n let mut f=fixture();rotate(&mut f,10);\n let owner=f.r.address.to_string();let a=f.l.account(&owner).unwrap();let auth=a.root_authority.as_ref().unwrap();\n assert!(auth.epoch_at_start(1,3).is_some());assert!(auth.epoch_at_start(1,9).is_some());assert!(auth.epoch_at_start(1,10).is_none());assert!(auth.epoch_at_start(2,10).is_some());assert!(auth.epoch_at_start(0,3).is_none());assert!(auth.epoch_at_start(u64::MAX,10).is_none());\n let guard=serde_json::from_slice(&sign_fastpay_guard(&f.r,&f.d,2,true,500).unwrap()).unwrap();\n let seq=a.sequence;assert!(execute_asset_transaction(&f.g,&mut f.l,&guard,10).accepted);\n let a=f.l.account(&owner).unwrap();let auth=a.root_authority.as_ref().unwrap();assert_eq!(a.sequence,seq);assert_eq!(auth.epoch,3);\n assert!(auth.epoch_at_start(2,10).is_none(),\"same-height replaced epoch is empty\");assert!(auth.epoch_at_start(3,10).unwrap().guard);\n for (k,e) in [(&f.a,1),(&f.b,3)] {let fp=everyday_key_fingerprint(&k.restore().unwrap().public_key);let row=&f.l.everyday_key_owners.as_ref().unwrap()[&fp];assert_eq!(row.owner,owner);assert_eq!(row.epoch,e);}\n let before=f.l.clone();assert!(!execute_asset_transaction(&f.g,&mut f.l,&guard,11).accepted);assert_eq!(f.l,before);\n println!(\"rotation3->10, exclusive boundary, same-height guard epoch, permanent old/current binding and control replay atomicity passed\");\n}\n#[test] fn rotation_rejects_old_new_wrong_epoch_and_altered_envelopes_atomically() {\n let mut f=fixture();rotate(&mut f,10);let before=f.l.clone();\n let valid=spend(&f,&f.b,2);let mut cases=vec![spend(&f,&f.a,1),spend(&f,&f.a,2),spend(&f,&f.b,1),spend(&f,&f.b,u64::MAX)];\n let mut bad=valid.clone();bad.unsigned.chain_id=\"foreign-chain\".into();cases.push(bad);\n let mut bad=valid.clone();bad.unsigned.genesis_hash=\"aa\".repeat(48);cases.push(bad);\n let mut bad=valid.clone();bad.unsigned.protocol_version+=1;cases.push(bad);\n let mut bad=valid.clone();bad.unsigned.amount+=1;cases.push(bad);\n let mut bad=valid.clone();bad.public_key_hex=bytes_to_hex(&f.a.restore().unwrap().public_key);cases.push(bad);\n let mut bad=valid.clone();bad.signature_hex.replace_range(0..2,\"ff\");cases.push(bad);\n for (i,bad) in cases.iter().enumerate(){assert!(!execute_transfer(&f.g,&mut f.l,bad).accepted,\"negative {i}\");assert_eq!(f.l,before,\"negative {i} changed state\");}\n assert!(execute_transfer(&f.g,&mut f.l,&valid).accepted);assert_eq!(f.l.account(&f.r.address.to_string()).unwrap().sequence,2);\n println!(\"10 negative signed-envelope controls unchanged; current key/epoch positive accepted\");\n}\n#[test] fn root_restore_and_consent_domains_are_bound() {\n let f=fixture();for i in 0..4 {let mut d=f.d.clone();match i{0=>d.chain_id.push('x'),1=>d.genesis[0]^=1,2=>d.protocol_version+=1,_=>d.chain_hash=ChainHash::Sha384};assert!(f.r.public_key(&d).is_err());}\n let c=f.b.consent(&f.d,f.r.address,1).unwrap();\n assert!(c.verify_consent(&f.d.chain_id,&bytes_to_hex(&f.d.genesis),2).is_ok());\n for i in 0..3 {let mut c=c.clone();match i{0=>c.account=RootAddress([77;32]).to_string(),1=>c.epoch=2,_=>c.everyday_public_key_base64=f.a.consent(&f.d,f.r.address,1).unwrap().everyday_public_key_base64};assert!(c.verify_consent(&f.d.chain_id,&bytes_to_hex(&f.d.genesis),2).is_err());}\n assert!(sign_control(&f.r,&f.d,Operation::Replace(c.clone()),3,1,500).is_err());assert!(sign_control(&f.r,&f.d,Operation::Appoint(c),1,0,500).is_err());assert!(f.a.sign(0,b\"no appointment\").is_err());\n let pk=f.b.restore().unwrap();let sig=f.b.sign(2,b\"lane-binding\").unwrap();assert!(signature::verify(EVERYDAY,&pk.public_key,&everyday_context(2),b\"lane-binding\",&sig).is_ok());assert!(signature::verify(EVERYDAY,&pk.public_key,&everyday_lane_context(b\"foreign-lane\",2),b\"lane-binding\",&sig).is_err());\n println!(\"4 restore-domain, 3 consent mutation, 3 signer precondition and cross-lane controls passed\");\n}\n#[test] fn previously_appointed_key_cannot_be_reappointed() {\n let mut f=fixture();rotate(&mut f,10);let c=f.a.consent(&f.d,f.r.address,2).unwrap();let tx=serde_json::from_slice(&sign_control(&f.r,&f.d,Operation::Replace(c),3,2,500).unwrap()).unwrap();let before=f.l.clone();assert!(!execute_asset_transaction(&f.g,&mut f.l,&tx,11).accepted);assert_eq!(before,f.l);println!(\"native permanent key reuse rejection is atomic\");\n}\n#[test] fn default_profile_serialization_omits_root_extensions() {\n let g=Genesis::new(\"legacy\");assert!(serde_json::to_value(&g).unwrap().get(\"root_account_hash\").is_none());\n let a=Account::new(\"pfabc\",1,None);assert!(serde_json::to_value(&a).unwrap().get(\"root_authority\").is_none());\n let l=LedgerState::new(vec![a]);assert!(serde_json::to_value(&l).unwrap().get(\"everyday_key_owners\").is_none());\n let object=OwnedObject{id:\"x\".into(),version:1,owner_pubkey_hex:\"00\".into(),owner_address:None,value:1,asset:\"PFT\".into()};assert!(serde_json::to_value(&object).unwrap().get(\"owner_address\").is_none());\n println!(\"legacy genesis/account/ledger/object extension omission passed in feature-enabled build\");\n}\n",
      "sha256": "bf8e40aa671caf8cd74b2ec6d6d71e1eac781c5f7736a282bdca545554e4ba50",
      "originalRawSha256": "bf8e40aa671caf8cd74b2ec6d6d71e1eac781c5f7736a282bdca545554e4ba50",
      "onlyPathRedactions": false
    },
    "sdk_guard_regression.rs": {
      "content": "include!(\"original_controls.rs\");\nfn quote(f:&F,tx:&SignedAssetTransaction)->postfiat_rpc_sdk::RpcResponse {\n postfiat_rpc_sdk::success_response(\"independent-guard-quote\",&serde_json::json!({\"schema\":postfiat_rpc_sdk::ASSET_FEE_QUOTE_SCHEMA,\"transaction_kind\":tx.unsigned.transaction_kind,\"chain_id\":f.g.chain_id,\"genesis_hash\":genesis_hash(&f.g),\"protocol_version\":2,\"source\":f.r.address.to_string(),\"sequence\":tx.unsigned.sequence,\"sequence_source\":\"ledger_mempool\",\"sender_balance\":99500,\"sender_sequence\":0,\"mempool_pending_for_sender\":0,\"base_asset_fee\":128,\"state_expansion_fee\":0,\"minimum_fee\":tx.unsigned.fee,\"account_reserve\":10,\"transfer_fee_byte_quantum\":512,\"transfer_fee_per_quantum\":1,\"asset_weight_bytes\":30000,\"sender_balance_after_fee\":99500,\"sender_meets_reserve_after_fee\":true,\"operation\":serde_json::to_value(&tx.unsigned.operation).unwrap()}),vec![]).unwrap()\n}\n#[test] fn replacement_quote_positive_control(){let f=fixture();let c=f.b.consent(&f.d,f.r.address,1).unwrap();let tx=serde_json::from_slice(&sign_control(&f.r,&f.d,Operation::Replace(c),2,1,0).unwrap()).unwrap();let q=quote(&f,&tx);let result=postfiat_rpc_sdk::decode_asset_fee_quote_summary(&q);assert!(result.is_ok(),\"{result:?}\");println!(\"zero-fee replacement quote accepted by SDK\");}\n#[test] fn guard_quote_should_roundtrip_after_native_acceptance(){let mut f=fixture();let tx=serde_json::from_slice(&sign_fastpay_guard(&f.r,&f.d,1,true,0).unwrap()).unwrap();let q=quote(&f,&tx);let receipt=execute_asset_transaction(&f.g,&mut f.l,&tx,10);assert!(receipt.accepted,\"{receipt:?}\");println!(\"native prepaid guard enable accepted; validating its synthetic response-shaped quote\");let result=postfiat_rpc_sdk::decode_asset_fee_quote_summary(&q);println!(\"SDK result: {result:?}\");assert!(result.is_ok(),\"valid guard quote rejected by SDK: {result:?}\");}\n",
      "sha256": "a5e5de899ee605965af34080bf5cb7541dc2522aa027042f59d0c41e5acc26cc",
      "originalRawSha256": "a5e5de899ee605965af34080bf5cb7541dc2522aa027042f59d0c41e5acc26cc",
      "onlyPathRedactions": false
    },
    "sdk_quote_matrix.rs": {
      "content": "include!(\"original_controls.rs\");\nfn response(kind:&str,op:&AssetTransactionOperation,fee:u64)->postfiat_rpc_sdk::RpcResponse {\n postfiat_rpc_sdk::success_response(\"quote-boundary\",&serde_json::json!({\"schema\":postfiat_rpc_sdk::ASSET_FEE_QUOTE_SCHEMA,\"transaction_kind\":kind,\"chain_id\":\"quote-test\",\"genesis_hash\":\"11\".repeat(48),\"protocol_version\":2,\"source\":RootAddress([44;32]).to_string(),\"sequence\":2,\"sequence_source\":\"ledger_mempool\",\"sender_balance\":100000,\"sender_sequence\":1,\"mempool_pending_for_sender\":0,\"base_asset_fee\":128,\"state_expansion_fee\":0,\"minimum_fee\":fee,\"account_reserve\":10,\"transfer_fee_byte_quantum\":512,\"transfer_fee_per_quantum\":1,\"asset_weight_bytes\":30000,\"sender_balance_after_fee\":100000,\"sender_meets_reserve_after_fee\":true,\"operation\":serde_json::to_value(op).unwrap()}),vec![]).unwrap()\n}\n#[test] fn quote_boundary_matrix_characterizes_two_sdk_gaps() {\n use postfiat_rpc_sdk::{validate_response_kind,decode_asset_fee_quote_summary,RpcResponseKind};\n let d=Domain{chain_id:\"quote-test\".into(),genesis:[17;48],protocol_version:2,chain_hash:ChainHash::Sha3_384};\n let c=day(93).consent(&d,RootAddress([44;32]),1).unwrap();let replacement=AssetTransactionOperation::ReplaceEverydayKey(c);\n let paid=response(\"replace_everyday_key\",&replacement,500);assert!(validate_response_kind(&paid,RpcResponseKind::AssetFeeQuote).is_ok());assert!(decode_asset_fee_quote_summary(&paid).is_ok());println!(\"positive control: paid replacement passes both APIs\");\n let prepaid=response(\"replace_everyday_key\",&replacement,0);assert!(validate_response_kind(&prepaid,RpcResponseKind::AssetFeeQuote).is_ok());let e=decode_asset_fee_quote_summary(&prepaid).unwrap_err();assert!(format!(\"{e:?}\").contains(\"minimum_fee\"));println!(\"BUG1: generic validation accepts prepaid replacement; typed decoding rejects it: {e:?}\");\n let guard=AssetTransactionOperation::SetFastPayGuard(FastPayGuardEdit{account:RootAddress([44;32]).to_string(),epoch:1,enabled:true});\n for fee in [0,500]{let q=response(\"set_fastpay_guard\",&guard,fee);let e=validate_response_kind(&q,RpcResponseKind::AssetFeeQuote).unwrap_err();assert!(format!(\"{e:?}\").contains(\"transaction_kind\"));println!(\"BUG2: guard quote fee={fee} rejected at kind allowlist: {e:?}\");}\n}\n",
      "sha256": "eda2634c4ffcaa0131f4e6316e131bbd764b5485c1a356273a58b04a4d1ed5af",
      "originalRawSha256": "eda2634c4ffcaa0131f4e6316e131bbd764b5485c1a356273a58b04a4d1ed5af",
      "onlyPathRedactions": false
    },
    "source_audit.py": {
      "content": "import hashlib,json,re,subprocess\nfrom pathlib import Path\nR=Path(__file__).resolve().parent; S=R/'source'\nHEAD='69f7347a5ba39b77a3129b8dae9512f35a35a3a2'; BASE='3e0eeaffd1edcbb87d14749c0d1d11904a9c031c'\ndef git(*args): return subprocess.check_output(['git','-C',str(S),*args],text=True)\ndef category(p):\n    if '/tests/' in p or '_tests.rs' in p or '/tests.rs' in p or p.startswith(('scripts/test-','tools/x402-facilitator/test_')): return 'Test/fixture changes: inspect root-profile adaptation; native execution only where explicitly listed in run records'\n    if p.startswith('crates/state_engine/'): return 'File-handle/locking lifetime diff inspection; no independent Linux or crash execution'\n    if p.startswith(('crates/rpc_sdk/','python/','tools/x402')): return 'SDK/client signing, response and schema compatibility tracing; focused native/JS coverage'\n    if p.startswith('crates/node/'): return 'Node orchestration/query/admission/replay source tracing; no full-node execution claim'\n    if p.startswith(('crates/types/','crates/crypto_provider/','third_party/')): return 'Identity, signing, data-model and compatibility diff inspection; selected native controls'\n    if p.startswith('crates/execution/'): return 'Authorization/execution path tracing; native recovery and root-control/fastswap coverage where recorded'\n    if p.startswith(('docs/','.github/')): return 'Documentation/CI contract comparison; author claims kept separate'\n    if p.endswith(('Cargo.toml','Cargo.lock','package.json')): return 'Dependency/feature diff inspection; lock/toolchain compilation evidence'\n    return 'Ancillary adapter/storage/fixture diff inspection; no independent system-level execution claim'\nfiles=[]\nfor row in git('diff','--numstat',BASE,HEAD).splitlines():\n    adds,dels,p=row.split('\\t'); f=S/p; data=f.read_bytes()\n    hunks=re.findall(r'^@@ .*? \\+(\\d+)(?:,\\d+)? @@',git('diff','--unified=0',BASE,HEAD,'--',p),re.M)\n    files.append(dict(path=p,bytes=len(data),lines=len(data.splitlines()),sha256=hashlib.sha256(data).hexdigest(),added=adds,deleted=dels,coverage=category(p),sourceUrl=f'https://github.com/postfiatorg/postfiatl1v2/blob/{HEAD}/{p}',changedHunkLines=[int(x) for x in hunks]))\nassert len(files)==176\nextra=[]\nfor p in ['crates/rpc_sdk/src/protocol_response_helpers.rs','Cargo.toml','rust-toolchain.toml']:\n    data=(S/p).read_bytes();extra.append(dict(path=p,bytes=len(data),sha256=hashlib.sha256(data).hexdigest()))\ntopics=[\n('Stable root identity','crates/types/src/root_accounts/address.rs','impl RootAddress','Canonical address/domain-hash inspection; SDK address integration and native identity controls'),\n('Epoch history and permanent index','crates/types/src/account_owned_asset_types.rs','epoch_at_start','Exclusive start/end, same-height empty interval, epoch0/MAX and permanent index native assertions'),\n('Root edits and replay atomicity','crates/execution/src/root_accounts.rs','pub','Root signature/cache, permanent key reuse and guard epoch source trace; original real execution controls'),\n('Current signing authorization','crates/execution/src/entrypoints.rs','root_authority','Exact current key/epoch and root/everyday sequence paths; ten negative envelopes and current positive'),\n('FastPay current/historical authorization','crates/execution/src/owned_transfer_recovery.rs','epoch_at_start','Current vote/cancel versus certified historical order, windows/retirement; 34 native recovery tests'),\n('FastPay direct path','crates/execution/src/owned_transfer.rs','owner_key_epoch','Stable object identity, direct/recovery boundaries and guard tracing'),\n('FastSwap historical/current signing','crates/execution/src/fastswap.rs','verify_lane_authority','Certified historical authority gated by certificate path; 6 native root-profile tests'),\n('Bridge authorization','crates/execution/src/fastswap_bridge.rs','root_authority','Issuer/current appointment, destinations, retry/atomicity; 5 native root-profile tests'),\n('Mempool ordering','crates/node/src/mempool_proposals.rs','root','Protective-control ordering, bounded capacity and ordinary invalidation source trace only'),\n('Pending snapshot','crates/node/src/admission_snapshot.rs','root','Pending-view base/version locking and root overlay source trace only'),\n('Replay/rollback','crates/node/src/block_replay_wallet.rs','root','Anchor/window filtering and dependent replay source trace only; no node campaign'),\n('Node recovery','crates/node/src/fastpay_recovery_node.rs','root','Journal/tip/guard handling and reservation source trace; no live network'),\n('Offline root and restore','crates/rpc_sdk/src/root_accounts.rs','from_entropy','Domain-bound SLH/HKDF restore, consent and context separation; SDK and original native tests'),\n('Offline CLI file handling','crates/rpc_sdk/src/bin/root_account.rs','persist_noclobber','Bounded input, private output and atomic non-clobber; 2 SDK integration tests'),\n('Everyday SDK','crates/rpc_sdk/src/wallet_sdk.rs','owner_key_epoch','Epoch-bound ordinary/lane signing and canonical destination tracing'),\n('Queries and fee quote','crates/node/src/lifecycle_queries.rs','let prepaid','Stable owner queries and root sequence/fee source tracing; original SDK response fixtures'),\n('Typed fee decoder','crates/rpc_sdk/src/protocol_response_helpers.rs','pub fn decode_asset_fee_quote_summary','Unchanged dependency: BUG1 reproduced through real SDK APIs'),\n('Guard response validation','crates/rpc_sdk/src/response_validation.rs','fn is_supported_asset_transaction_kind','BUG2 reproduced through real SDK; signer classification and fee exception source-traced'),\n('Default profile','crates/types/src/core_chain.rs','root_account_hash','Opt-in genesis branch and omitted optional fields; feature-disabled types 302 pass/1 ignored'),\n('State commitment','crates/node/src/state_commitment.rs','root_authority','Conditional root fields/history/protected fees source trace; no archive replay'),\n('Frame sizing','tools/x402-facilitator/test_request_size_limits.js','root','JS script exit0; root/128-vote and legacy frame boundary assertions'),\n('File lock lifetime','crates/state_engine/src/resources.rs','StoreFile','RAII store lock diff inspection only; separate keyed-ledger work excluded')]\ncoverage=[]\nfor title,p,needle,note in topics:\n    lines=(S/p).read_text().splitlines();matches=[i+1 for i,s in enumerate(lines) if needle in s];line=matches[0] if matches else 1\n    coverage.append(dict(area=title,path=p,line=line,source=f'https://github.com/postfiatorg/postfiatl1v2/blob/{HEAD}/{p}#L{line}',evidence=note))\nresult=dict(head=git('rev-parse','HEAD').strip(),base=BASE,statusPorcelain=git('status','--porcelain'),files=files,additionalDependencyHashes=extra,coverage=coverage,scope='Complete changed-file inventory and diff-oriented coverage. Depth varies as labeled; focused native execution is not exhaustive manual or runtime validation of every line.')\nassert result['head']==HEAD and not result['statusPorcelain']\n(R/'source-audit.json').write_text(json.dumps(result,indent=2)+'\\n')\nprint(json.dumps({'files':len(files),'coverageAreas':len(coverage),'sourceUnchanged':True}))\n",
      "sha256": "682b8386056c7f685a50c9b454bdf3376c4c10f34d5b31e7c2ee0abd20f1c007",
      "originalRawSha256": "682b8386056c7f685a50c9b454bdf3376c4c10f34d5b31e7c2ee0abd20f1c007",
      "onlyPathRedactions": false
    },
    "replay.py": {
      "content": "import argparse,datetime,hashlib,json,os,pathlib,subprocess,sys\np=argparse.ArgumentParser();p.add_argument('--report',type=pathlib.Path,required=True);p.add_argument('--source',type=pathlib.Path,required=True);p.add_argument('--out',type=pathlib.Path,default=pathlib.Path('replay556-output'));p.add_argument('--full',action='store_true');a=p.parse_args()\nS=a.source.resolve();O=a.out.resolve();O.mkdir(parents=True,exist_ok=True)\nassert S!=O and S not in O.parents,'Replay output must be outside reviewed source'\nreport=a.report.read_bytes();b=json.loads(report.decode().split('<!-- BEGIN REPLAY_BUNDLE -->\\n```json\\n',1)[1].split('\\n```\\n<!-- END REPLAY_BUNDLE -->',1)[0])\ndef sha(d):return hashlib.sha256(d).hexdigest()\ndef git(*args):return subprocess.check_output(['git','-C',str(S),*args],text=True).strip()\nassert git('rev-parse','HEAD')==b['head'];assert not git('status','--porcelain'),'Source must be clean'\nfor row in b['sourceAudit']['files']+b['sourceAudit']['additionalDependencyHashes']:assert sha((S/row['path']).read_bytes())==row['sha256'],row['path']\nfor name in ['original_controls.rs','sdk_quote_matrix.rs']:\n    item=b['files'][name];data=item['content'].encode();assert sha(data)==item['sha256'];(O/name).write_bytes(data)\nenv=dict(os.environ);env['PROPTEST_RNG_SEED']='5562026'\nrecords=[]\ndef run(name,args,extra=None):\n    e=dict(env);e.update(extra or {});start=datetime.datetime.now(datetime.timezone.utc).isoformat()\n    r=subprocess.run(args,cwd=S,env=e,stdout=subprocess.PIPE,stderr=subprocess.PIPE)\n    (O/(name+'.stdout')).write_bytes(r.stdout);(O/(name+'.stderr')).write_bytes(r.stderr)\n    rec=dict(name=name,argv=args,startedAt=start,finishedAt=datetime.datetime.now(datetime.timezone.utc).isoformat(),exitCode=r.returncode,stdoutSha256=sha(r.stdout),stderrSha256=sha(r.stderr));records.append(rec);(O/(name+'.json')).write_text(json.dumps(rec,indent=2)+'\\n');print(name,'exit',r.returncode,flush=True)\n    if r.returncode:sys.stdout.buffer.write(r.stdout);sys.stderr.buffer.write(r.stderr);raise SystemExit(r.returncode)\n    return r\nbuild=run('link-artifacts',['cargo','test','--locked','--offline','-p','postfiat-rpc-sdk','--features','new-devnet-accounts','--test','root_accounts','--no-run','--message-format=json'])\nlibs={}\nfor line in build.stdout.decode().splitlines():\n    if not line.startswith('{'):continue\n    v=json.loads(line)\n    if v.get('reason')=='compiler-artifact':\n        for f in v.get('filenames',[]):\n            if f.endswith('.rlib'):libs[v['target']['name']]=f\nargs=['rustc','--edition=2021','--test',str(O/'sdk_quote_matrix.rs'),'-L','dependency='+str(pathlib.Path(libs['postfiat_rpc_sdk']).parent),'-o',str(O/'controls')]\nfor n in ['postfiat_rpc_sdk','postfiat_types','postfiat_execution','postfiat_crypto_provider','serde_json']:args+=['--extern',n+'='+libs[n]]\nrun('compile-original',args);run('original-six',[str(O/'controls'),'--nocapture'])\nif a.full:\n    commands=[('sdk-root',['cargo','test','--locked','--offline','-p','postfiat-rpc-sdk','--features','new-devnet-accounts','--test','root_accounts','--','--nocapture'],{}),('execution-recovery',['cargo','test','--locked','--offline','-p','postfiat-execution','--features','new-devnet-accounts','--lib','owned_transfer_recovery_tests','--','--nocapture'],{}),('fastswap-root',['cargo','test','--locked','--offline','-p','postfiat-execution','--features','new-devnet-accounts','--lib','fastswap::tests','--','--nocapture'],{'PFT_TEST_ROOT_ACCOUNTS':'1'}),('bridge-root',['cargo','test','--locked','--offline','-p','postfiat-execution','--features','new-devnet-accounts','--lib','fastswap_bridge::tests','--','--nocapture'],{'PFT_TEST_ROOT_ACCOUNTS':'1'}),('restore',['cargo','test','--locked','--offline','-p','postfiat-rpc-sdk','--features','new-devnet-accounts','--lib','restore_profile_one_spec_vector','--','--nocapture'],{}),('types-default',['cargo','test','--locked','--offline','-p','postfiat-types','--lib','--','--nocapture'],{}),('x402-frame',['node','tools/x402-facilitator/test_request_size_limits.js'],{})]\n    for n,c,e in commands:run(n,c,e)\nassert not git('status','--porcelain')\nresult=dict(reportSha256=sha(report),head=b['head'],sourceUnchanged=True,verifiedChangedFileHashes=len(b['sourceAudit']['files']),passed=True,originalTests=6,meaning='Five authorization/compatibility controls pass; one diagnostic confirms the two unfixed SDK defects.',runs=records)\n(O/'replay-result.json').write_text(json.dumps(result,indent=2)+'\\n');print(json.dumps({'passed':True,'originalTests':6,'sourceUnchanged':True,'reportSha256':sha(report)}),flush=True)\n",
      "sha256": "2b4307bd1f79b42a65926d90ac250f7de1b9c372f3c1822090d89e6df38bf573",
      "originalRawSha256": "2b4307bd1f79b42a65926d90ac250f7de1b9c372f3c1822090d89e6df38bf573",
      "onlyPathRedactions": false
    },
    "run_native.py": {
      "content": "import subprocess,os,json,hashlib,datetime,sys\nfrom pathlib import Path\nR=Path(__file__).resolve().parent\nS=R/'source'\nlogs=R/'logs';logs.mkdir(exist_ok=True)\nenv=os.environ.copy()\nenv['CARGO_TARGET_DIR']=str(R.parent.parent/'dec06-heartbeat-1038/review568/source/target')\nenv['PROPTEST_RNG_SEED']='5562026'\ndef run(name,args,cwd=S):\n start=datetime.datetime.now(datetime.timezone.utc).isoformat()\n out=logs/(name+'.stdout');err=logs/(name+'.stderr')\n with out.open('wb') as a,err.open('wb') as b: p=subprocess.run(args,cwd=cwd,env=env,stdout=a,stderr=b)\n rec=dict(name=name,argv=args,cwd=str(cwd.relative_to(R)),startedAt=start,finishedAt=datetime.datetime.now(datetime.timezone.utc).isoformat(),exitCode=p.returncode,stdoutSha256=hashlib.sha256(out.read_bytes()).hexdigest(),stderrSha256=hashlib.sha256(err.read_bytes()).hexdigest(),environment={'CARGO_TARGET_DIR':'shared build cache; compilation uses pinned source','PROPTEST_RNG_SEED':env['PROPTEST_RNG_SEED'],'PFT_TEST_ROOT_ACCOUNTS':env.get('PFT_TEST_ROOT_ACCOUNTS')})\n (logs/(name+'.json')).write_text(json.dumps(rec,indent=2)+'\\n'); print(json.dumps(rec),flush=True)\n return p.returncode\nif __name__=='__main__':\n run(sys.argv[1],sys.argv[2:])\n",
      "sha256": "31ec2c08244da8165451c5c722a7fee4597d88589114630c52720f577c1bb522",
      "originalRawSha256": "31ec2c08244da8165451c5c722a7fee4597d88589114630c52720f577c1bb522",
      "onlyPathRedactions": false
    },
    "run_original.py": {
      "content": "import json,sys,os,subprocess,pathlib\nfrom run_native import R,S,run,env\nrecords=[json.loads(x) for x in (R/'logs/root-link-artifacts.stdout').read_text().splitlines() if x.startswith('{')]\nlibs={}\nfor rec in records:\n if rec.get('reason')=='compiler-artifact':\n  for f in rec.get('filenames',[]):\n   if f.endswith('.rlib'):libs[rec['target']['name']]=f\nargs=['rustc','--edition=2021','--test',str(R/'original_controls.rs'),'-L','dependency='+str(pathlib.Path(libs['postfiat_rpc_sdk']).parent),'-o',str(R/'original-controls')]\nfor name in ['postfiat_rpc_sdk','postfiat_types','postfiat_execution','postfiat_crypto_provider','serde_json']:args+=['--extern',name+'='+libs[name]]\nif run('original-compile',args):sys.exit(1)\nsys.exit(run('original-native',[str(R/'original-controls'),'--nocapture']))\n",
      "sha256": "58d4a9b70b92a005b3071e1a8eb056ee33a8e97858c19d19faf258ba92577c73",
      "originalRawSha256": "58d4a9b70b92a005b3071e1a8eb056ee33a8e97858c19d19faf258ba92577c73",
      "onlyPathRedactions": false
    },
    "run_original_final.py": {
      "content": "import json,sys,os,subprocess,pathlib\nfrom run_native import R,S,run,env\nrecords=[json.loads(x) for x in (R/'logs/root-link-artifacts.stdout').read_text().splitlines() if x.startswith('{')]\nlibs={}\nfor rec in records:\n if rec.get('reason')=='compiler-artifact':\n  for f in rec.get('filenames',[]):\n   if f.endswith('.rlib'):libs[rec['target']['name']]=f\nargs=['rustc','--edition=2021','--test',str(R/'original_controls.rs'),'-L','dependency='+str(pathlib.Path(libs['postfiat_rpc_sdk']).parent),'-o',str(R/'original-controls')]\nfor name in ['postfiat_rpc_sdk','postfiat_types','postfiat_execution','postfiat_crypto_provider','serde_json']:args+=['--extern',name+'='+libs[name]]\nif run('original-compile',args):sys.exit(1)\nsys.exit(run('original-native',[str(R/'original-controls'),'--exact','rotation_rejects_old_new_wrong_epoch_and_altered_envelopes_atomically','--nocapture']))\n",
      "sha256": "304217346b673a72eec54cfcf62c98fd2bf987ec55d98788dd76344d17ad8687",
      "originalRawSha256": "304217346b673a72eec54cfcf62c98fd2bf987ec55d98788dd76344d17ad8687",
      "onlyPathRedactions": false
    },
    "run_sdk_guard.py": {
      "content": "import json,sys,os,subprocess,pathlib\nfrom run_native import R,S,run,env\nrecords=[json.loads(x) for x in (R/'logs/root-link-artifacts.stdout').read_text().splitlines() if x.startswith('{')]\nlibs={}\nfor rec in records:\n if rec.get('reason')=='compiler-artifact':\n  for f in rec.get('filenames',[]):\n   if f.endswith('.rlib'):libs[rec['target']['name']]=f\nargs=['rustc','--edition=2021','--test',str(R/'sdk_guard_regression.rs'),'-L','dependency='+str(pathlib.Path(libs['postfiat_rpc_sdk']).parent),'-o',str(R/'sdk-guard-regression')]\nfor name in ['postfiat_rpc_sdk','postfiat_types','postfiat_execution','postfiat_crypto_provider','serde_json']:args+=['--extern',name+'='+libs[name]]\nif run('sdk-guard-compile',args):sys.exit(1)\nrun('sdk-replacement-control',[str(R/'sdk-guard-regression'),'--exact','replacement_quote_positive_control','--nocapture'])\nrun('sdk-guard-regression',[str(R/'sdk-guard-regression'),'--exact','guard_quote_should_roundtrip_after_native_acceptance','--nocapture'])\n",
      "sha256": "558d99e0a856961329ac81dc725ca4bb492a34244364717f4058646ac4054fea",
      "originalRawSha256": "558d99e0a856961329ac81dc725ca4bb492a34244364717f4058646ac4054fea",
      "onlyPathRedactions": false
    },
    "run_sdk_matrix.py": {
      "content": "import json,sys,os,subprocess,pathlib\nfrom run_native import R,S,run,env\nrecords=[json.loads(x) for x in (R/'logs/root-link-artifacts.stdout').read_text().splitlines() if x.startswith('{')]\nlibs={}\nfor rec in records:\n if rec.get('reason')=='compiler-artifact':\n  for f in rec.get('filenames',[]):\n   if f.endswith('.rlib'):libs[rec['target']['name']]=f\nargs=['rustc','--edition=2021','--test',str(R/'sdk_quote_matrix.rs'),'-L','dependency='+str(pathlib.Path(libs['postfiat_rpc_sdk']).parent),'-o',str(R/'sdk-quote-matrix')]\nfor name in ['postfiat_rpc_sdk','postfiat_types','postfiat_execution','postfiat_crypto_provider','serde_json']:args+=['--extern',name+'='+libs[name]]\nif run('sdk-matrix-compile',args):sys.exit(1)\nsys.exit(run('sdk-matrix-native',[str(R/'sdk-quote-matrix'),'--exact','quote_boundary_matrix_characterizes_two_sdk_gaps','--nocapture']))\n",
      "sha256": "4c8bd7b5661d3779f45509e3fd328d7a910a19b3c2a6f39eb798cec95e367ccd",
      "originalRawSha256": "4c8bd7b5661d3779f45509e3fd328d7a910a19b3c2a6f39eb798cec95e367ccd",
      "onlyPathRedactions": false
    },
    "verify_public_review.py": {
      "content": "import datetime,hashlib,json,pathlib,urllib.request\nR=pathlib.Path(__file__).resolve().parent\nurl='https://api.github.com/repos/postfiatorg/postfiatl1v2/pulls/556/reviews/6211320450'\nclass NoRedirect(urllib.request.HTTPRedirectHandler):\n    def redirect_request(self,req,fp,code,msg,headers,newurl):return None\nreq=urllib.request.Request(url,headers={'User-Agent':'PR556-independent-review','Accept':'application/vnd.github+json','Cache-Control':'no-cache'})\nwith urllib.request.build_opener(NoRedirect()).open(req,timeout=30) as res:raw=res.read();status=res.status;actual=res.url\nd=json.loads(raw);body=d['body'];assert status==200 and actual==url\nassert d['state']=='COMMENTED' and d['commit_id']=='69f7347a5ba39b77a3129b8dae9512f35a35a3a2' and d['user']['login']=='citadelculture'\nassert body==(R/'REVIEW.md').read_text()\nproof=dict(observedAt=datetime.datetime.now(datetime.timezone.utc).isoformat(),anonymous=True,authorizationHeaderSent=False,redirectsDisabled=True,httpStatus=status,apiUrl=actual,url=d['html_url'],reviewId=d['id'],state=d['state'],head=d['commit_id'],author=d['user']['login'],body=body,bodyBytes=len(body.encode()),bodySha256=hashlib.sha256(body.encode()).hexdigest())\n(R/'review-anonymous-proof.json').write_text(json.dumps(proof,indent=2)+'\\n')\nprint(json.dumps({k:v for k,v in proof.items() if k!='body'}))\n",
      "sha256": "542e5ae225e5a1e13260108098f67f5b8b4cfe669d58ff7221da0012bcc2de28",
      "originalRawSha256": "542e5ae225e5a1e13260108098f67f5b8b4cfe669d58ff7221da0012bcc2de28",
      "onlyPathRedactions": false
    }
  },
  "localRuns": {
    "bridge-root": {
      "record": {
        "name": "bridge-root",
        "argv": [
          "cargo",
          "test",
          "--locked",
          "--offline",
          "-p",
          "postfiat-execution",
          "--features",
          "new-devnet-accounts",
          "--lib",
          "fastswap_bridge::tests",
          "--",
          "--nocapture"
        ],
        "cwd": "source",
        "startedAt": "2026-12-06T14:45:32.448044+00:00",
        "finishedAt": "2026-12-06T14:45:33.145328+00:00",
        "exitCode": 0,
        "stdoutSha256": "dd043b5eb4304c4184d9512d5564dfede795e391e228d6ad9448ab567797c5e0",
        "stderrSha256": "fa3a0dff253f50f14c901838b427ac04f9c254ddc5247cd4b573df10283b9f59",
        "environment": {
          "CARGO_TARGET_DIR": "shared build cache; compilation uses pinned source",
          "PROPTEST_RNG_SEED": "5562026",
          "PFT_TEST_ROOT_ACCOUNTS": "1"
        }
      },
      "stdout": {
        "content": "\nrunning 5 tests\ntest fastswap_bridge::tests::rejected_or_invalid_deposit_never_mutates_ledger_or_fast_state ... ok\ntest fastswap_bridge::tests::issued_deposit_debits_trustline_credits_reserve_and_imports_once ... ok\ntest fastswap_bridge::tests::exit_loses_cleanly_to_an_existing_swap_reservation ... ok\ntest fastswap_bridge::tests::issuer_controls_follow_the_current_appointment ... ok\ntest fastswap_bridge::tests::certified_exit_redeems_exactly_once_and_preserves_solvency ... ok\n\ntest result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 353 filtered out; finished in 0.30s\n\n",
        "sha256": "dd043b5eb4304c4184d9512d5564dfede795e391e228d6ad9448ab567797c5e0",
        "originalRawSha256": "dd043b5eb4304c4184d9512d5564dfede795e391e228d6ad9448ab567797c5e0",
        "onlyPathRedactions": false
      },
      "stderr": {
        "content": "    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.34s\n     Running unittests src/lib.rs (<CARGO_TARGET_CACHE>/debug/deps/postfiat_execution-a0f4f7ba06ee36aa)\n",
        "sha256": "a50edb08ee48701d8c2d7a70089265db2531fae16e664766b683c805bbf6e5b1",
        "originalRawSha256": "fa3a0dff253f50f14c901838b427ac04f9c254ddc5247cd4b573df10283b9f59",
        "onlyPathRedactions": true
      }
    },
    "execution-recovery": {
      "record": {
        "name": "execution-recovery",
        "argv": [
          "cargo",
          "test",
          "--locked",
          "--offline",
          "-p",
          "postfiat-execution",
          "--features",
          "new-devnet-accounts",
          "--lib",
          "owned_transfer_recovery_tests",
          "--",
          "--nocapture"
        ],
        "cwd": "source",
        "startedAt": "2026-12-06T14:42:41.248499+00:00",
        "finishedAt": "2026-12-06T14:42:49.176598+00:00",
        "exitCode": 0,
        "stdoutSha256": "4400ce937dac94d539720b406964a83ebb538450e385732e138d58e3483f1d45",
        "stderrSha256": "db2bd5c2c503bfeba239cf2ccdf70cf339aabfbf2ae90856f0ba64f7a09cd1d8",
        "environment": {
          "CARGO_TARGET_DIR": "shared build cache; compilation uses pinned source",
          "PROPTEST_RNG_SEED": "5562026"
        }
      },
      "stdout": {
        "content": "\nrunning 34 tests\ntest owned_transfer_recovery_tests::certified_epoch_tests::certified_epoch_reserves_capacity_once_per_obligation ... ok\ntest owned_transfer_recovery_tests::abandoned_lock_cancels_at_boundary_and_delayed_certificate_is_fenced ... ok\ntest owned_transfer_recovery_tests::conflicting_recovery_certificates_halt_without_mutation ... ok\ntest owned_transfer_recovery_tests::fence_status_context_and_encoding_are_distinct_from_every_fastpay_message ... ok\ntest owned_transfer_recovery_tests::complete_certificate_reveal_confirms_after_expiry_and_conserves ... ok\ntest owned_transfer_recovery_tests::certified_epoch_tests::certified_epoch_strict_cutoff ... ok\ntest owned_transfer_recovery_tests::certified_epoch_tests::certified_epoch_guard ... ok\ntest owned_transfer_recovery_tests::certified_epoch_tests::certified_epoch_direct ... ok\ntest owned_transfer_recovery_tests::fence_status_quorum_verifies_real_ml_dsa_signatures_under_its_context ... ok\ntest owned_transfer_recovery_tests::recovery_v2::cancel_attestation_context_and_tag_are_distinct ... ok\ntest owned_transfer_recovery_tests::certified_epoch_tests::certified_epoch_transfer_follows_both_rotated_accounts ... ok\ntest owned_transfer_recovery_tests::certified_epoch_tests::certified_epoch_suite_retirement ... ok\ntest owned_transfer_recovery_tests::certified_epoch_tests::certified_epoch_stalled_order_recovers_with_committee_attestations ... ok\ntest owned_transfer_recovery_tests::fence_status_false_high_observed_height_cannot_blame_honest_terminal_statuses ... ok\ntest owned_transfer_recovery_tests::recovery_v2::requests_without_attestations_keep_their_encoding ... ok\ntest owned_transfer_recovery_tests::governed_committee_rotation_preserves_old_recovery_and_fences_overlap ... ok\ntest owned_transfer_recovery_tests::fence_status_false_low_bound_cannot_turn_honest_history_into_a_veto ... ok\ntest owned_transfer_recovery_tests::recovery_v2::cancel_waits_while_two_committees_can_certify_the_inputs ... ok\ntest owned_transfer_recovery_tests::certified_epoch_tests::certified_epoch_recovery ... ok\ntest owned_transfer_recovery_tests::recovery_v2::decision_requests_and_replays_are_bound_to_the_owner_after_activation ... ok\ntest owned_transfer_recovery_tests::recovery_v2::timing_attack_shadow_cancel_is_refused_after_activation ... ok\ntest owned_transfer_recovery_tests::recovery_v2::honest_cancel_of_unvoted_order_succeeds_with_attestations ... ok\ntest owned_transfer_recovery_tests::fresh_fastpay_orders_and_recovery_requests_follow_the_address_after_rotation ... ok\ntest owned_transfer_recovery_tests::v3_certificate_digest_is_vote_order_independent_and_duplicate_fail_closed ... ok\ntest owned_transfer_recovery_tests::recovery_v2::revealed_certificate_blocks_cross_lock_cancel ... ok\ntest owned_transfer_recovery_tests::fastpay_epoch_two_installed_far_below_deadline_activates_at_previous_end_plus_one ... ok\ntest owned_transfer_recovery_tests::v3_certificate_applies_only_inside_window_with_exact_derived_lock ... ok\ntest owned_transfer_recovery_tests::v3_direct_apply_is_identical_across_honest_validator_tip_heights ... ok\ntest owned_transfer_recovery_tests::v3_tampered_lock_duplicate_vote_and_foreign_epoch_do_not_mutate ... ok\ntest owned_transfer_recovery_tests::v2_installation_rejects_historical_overbound_certificates_atomically ... ok\ntest owned_transfer_recovery_tests::recovery_v2::two_quorum_subsets_deadlock_before_activation_and_confirm_after ... ok\ntest owned_transfer_recovery_tests::recovery_v2::duplicate_reveal_at_full_table ... ok\ntest owned_transfer_recovery_tests::unwrap_certificate_bounds_and_unknown_voters_reject_before_mutation ... ok\ntest owned_transfer_recovery_tests::transfer_certificate_bounds_and_unknown_voters_reject_before_mutation ... ok\n\ntest result: ok. 34 passed; 0 failed; 0 ignored; 0 measured; 324 filtered out; finished in 7.05s\n\n",
        "sha256": "4400ce937dac94d539720b406964a83ebb538450e385732e138d58e3483f1d45",
        "originalRawSha256": "4400ce937dac94d539720b406964a83ebb538450e385732e138d58e3483f1d45",
        "onlyPathRedactions": false
      },
      "stderr": {
        "content": "    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.65s\n     Running unittests src/lib.rs (<CARGO_TARGET_CACHE>/debug/deps/postfiat_execution-a0f4f7ba06ee36aa)\n",
        "sha256": "90f78dba9792d6faa72792f4c98991e0a1adbace3257fd045ff9f15358d503d7",
        "originalRawSha256": "db2bd5c2c503bfeba239cf2ccdf70cf339aabfbf2ae90856f0ba64f7a09cd1d8",
        "onlyPathRedactions": true
      }
    },
    "fastpay-epoch": {
      "record": {
        "name": "fastpay-epoch",
        "argv": [
          "cargo",
          "test",
          "--locked",
          "--offline",
          "-p",
          "postfiat-execution",
          "--features",
          "new-devnet-accounts",
          "fastpay_certificate_bound_tests",
          "--",
          "--nocapture"
        ],
        "cwd": "source",
        "startedAt": "2026-12-06T14:40:26.900771+00:00",
        "finishedAt": "2026-12-06T14:40:59.362949+00:00",
        "exitCode": 0,
        "stdoutSha256": "a35489a2c20959d09121f114985ea98373455eaf5949123c4fc620d095066400",
        "stderrSha256": "089ec3b0ee2439bb103df8d6fb087d9e6dad817728e8ab361d9e9f909a2c1eed",
        "environment": {
          "CARGO_TARGET_DIR": "shared build cache; compilation uses pinned source",
          "PROPTEST_RNG_SEED": "5562026"
        }
      },
      "stdout": {
        "content": "\nrunning 0 tests\n\ntest result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 358 filtered out; finished in 0.00s\n\n\nrunning 0 tests\n\ntest result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 1 filtered out; finished in 0.00s\n\n\nrunning 0 tests\n\ntest result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 1 filtered out; finished in 0.00s\n\n",
        "sha256": "a35489a2c20959d09121f114985ea98373455eaf5949123c4fc620d095066400",
        "originalRawSha256": "a35489a2c20959d09121f114985ea98373455eaf5949123c4fc620d095066400",
        "onlyPathRedactions": false
      },
      "stderr": {
        "content": "   Compiling postfiat-crypto-provider v0.1.0 (<REVIEW_ROOT>/source/crates/crypto_provider)\n   Compiling pfusdc-sol-ingress-program v0.1.0 (<REVIEW_ROOT>/source/programs/pfusdc-sol-ingress)\n   Compiling postfiat-types v0.1.0 (<REVIEW_ROOT>/source/crates/types)\n   Compiling postfiat-nav-reserve-protocol v0.1.0 (<REVIEW_ROOT>/source/crates/nav_reserve_protocol)\n   Compiling postfiat-bridge v0.1.0 (<REVIEW_ROOT>/source/crates/bridge)\n   Compiling postfiat-execution v0.1.0 (<REVIEW_ROOT>/source/crates/execution)\n    Finished `test` profile [unoptimized + debuginfo] target(s) in 31.11s\n     Running unittests src/lib.rs (<CARGO_TARGET_CACHE>/debug/deps/postfiat_execution-a0f4f7ba06ee36aa)\n     Running tests/b23_ingress_cpu_proof.rs (<CARGO_TARGET_CACHE>/debug/deps/b23_ingress_cpu_proof-2f4a477bea54a2ef)\n     Running tests/owned_deposit_object_vector.rs (<CARGO_TARGET_CACHE>/debug/deps/owned_deposit_object_vector-b65410b49b76ddad)\n",
        "sha256": "d265e97ebcb8613bfba18c49ee4abe3fa32292b12395ff7c178910fec418e9df",
        "originalRawSha256": "089ec3b0ee2439bb103df8d6fb087d9e6dad817728e8ab361d9e9f909a2c1eed",
        "onlyPathRedactions": true
      }
    },
    "fastswap-root": {
      "record": {
        "name": "fastswap-root",
        "argv": [
          "cargo",
          "test",
          "--locked",
          "--offline",
          "-p",
          "postfiat-execution",
          "--features",
          "new-devnet-accounts",
          "--lib",
          "fastswap::tests",
          "--",
          "--nocapture"
        ],
        "cwd": "source",
        "startedAt": "2026-12-06T14:45:24.131716+00:00",
        "finishedAt": "2026-12-06T14:45:32.402959+00:00",
        "exitCode": 0,
        "stdoutSha256": "4f6bf89f5c9e2836927569e8aa2952af82d2cc5a90c6f58ebd95e6dd3e3dd656",
        "stderrSha256": "8d0db2f408ab9e0bf1aed8f00174909a62e08c3354f8c6f4e584a18b98444f71",
        "environment": {
          "CARGO_TARGET_DIR": "shared build cache; compilation uses pinned source",
          "PROPTEST_RNG_SEED": "5562026",
          "PFT_TEST_ROOT_ACCOUNTS": "1"
        }
      },
      "stdout": {
        "content": "\nrunning 6 tests\ntest fastswap::tests::authorization_required_asset_accepts_only_exact_live_holder_permit ... ok\ntest fastswap::tests::second_leg_signature_substitution_fails_before_effects ... ok\ntest fastswap::tests::one_reserved_input_rejects_the_complete_swap_without_mutation ... ok\ntest fastswap::tests::conservation_property_holds_across_ten_thousand_amount_splits ... ok\ntest fastswap::tests::quote_ratio_and_expiry_fail_closed ... ok\ntest fastswap::tests::valid_dual_auth_swap_produces_deterministic_conserved_effects ... ok\n\ntest result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 352 filtered out; finished in 7.70s\n\n",
        "sha256": "4f6bf89f5c9e2836927569e8aa2952af82d2cc5a90c6f58ebd95e6dd3e3dd656",
        "originalRawSha256": "4f6bf89f5c9e2836927569e8aa2952af82d2cc5a90c6f58ebd95e6dd3e3dd656",
        "onlyPathRedactions": false
      },
      "stderr": {
        "content": "    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.49s\n     Running unittests src/lib.rs (<CARGO_TARGET_CACHE>/debug/deps/postfiat_execution-a0f4f7ba06ee36aa)\n",
        "sha256": "678f4ffe0bc7daa32e71211dd6bd2f4cb70fd3881b754c6722b70e4072d27825",
        "originalRawSha256": "8d0db2f408ab9e0bf1aed8f00174909a62e08c3354f8c6f4e584a18b98444f71",
        "onlyPathRedactions": true
      }
    },
    "original-compile-funded-fixture": {
      "record": {
        "name": "original-compile",
        "argv": [
          "rustc",
          "--edition=2021",
          "--test",
          "<REVIEW_ROOT>/original_controls.rs",
          "-L",
          "dependency=<CARGO_TARGET_CACHE>/debug/deps",
          "-o",
          "<REVIEW_ROOT>/original-controls",
          "--extern",
          "postfiat_rpc_sdk=<CARGO_TARGET_CACHE>/debug/deps/libpostfiat_rpc_sdk-7adc41a5b63bd0c0.rlib",
          "--extern",
          "postfiat_types=<CARGO_TARGET_CACHE>/debug/deps/libpostfiat_types-2ff96c31e979f86a.rlib",
          "--extern",
          "postfiat_execution=<CARGO_TARGET_CACHE>/debug/deps/libpostfiat_execution-ecdc09ba2599f514.rlib",
          "--extern",
          "postfiat_crypto_provider=<CARGO_TARGET_CACHE>/debug/deps/libpostfiat_crypto_provider-999bd2088ff867cc.rlib",
          "--extern",
          "serde_json=<CARGO_TARGET_CACHE>/debug/deps/libserde_json-7842956103c06b5d.rlib"
        ],
        "cwd": "source",
        "startedAt": "2026-12-06T14:44:55.733916+00:00",
        "finishedAt": "2026-12-06T14:44:57.983601+00:00",
        "exitCode": 0,
        "stdoutSha256": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        "stderrSha256": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        "environment": {
          "CARGO_TARGET_DIR": "shared build cache; compilation uses pinned source",
          "PROPTEST_RNG_SEED": "5562026"
        }
      },
      "stdout": {
        "content": "",
        "sha256": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        "originalRawSha256": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        "onlyPathRedactions": false
      },
      "stderr": {
        "content": "",
        "sha256": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        "originalRawSha256": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        "onlyPathRedactions": false
      }
    },
    "original-compile-initial": {
      "record": {
        "name": "original-compile",
        "argv": [
          "rustc",
          "--edition=2021",
          "--test",
          "<REVIEW_ROOT>/original_controls.rs",
          "-L",
          "dependency=<CARGO_TARGET_CACHE>/debug/deps",
          "-o",
          "<REVIEW_ROOT>/original-controls",
          "--extern",
          "postfiat_rpc_sdk=<CARGO_TARGET_CACHE>/debug/deps/libpostfiat_rpc_sdk-7adc41a5b63bd0c0.rlib",
          "--extern",
          "postfiat_types=<CARGO_TARGET_CACHE>/debug/deps/libpostfiat_types-2ff96c31e979f86a.rlib",
          "--extern",
          "postfiat_execution=<CARGO_TARGET_CACHE>/debug/deps/libpostfiat_execution-ecdc09ba2599f514.rlib",
          "--extern",
          "postfiat_crypto_provider=<CARGO_TARGET_CACHE>/debug/deps/libpostfiat_crypto_provider-999bd2088ff867cc.rlib",
          "--extern",
          "serde_json=<CARGO_TARGET_CACHE>/debug/deps/libserde_json-7842956103c06b5d.rlib"
        ],
        "cwd": "source",
        "startedAt": "2026-12-06T14:42:22.887368+00:00",
        "finishedAt": "2026-12-06T14:42:23.527079+00:00",
        "exitCode": 1,
        "stdoutSha256": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        "stderrSha256": "581e7e8c3ea6f954ac34e22cd5cb2d7018e1f39e10e62487cd10f3d7fa355674",
        "environment": {
          "CARGO_TARGET_DIR": "shared build cache; compilation uses pinned source",
          "PROPTEST_RNG_SEED": "5562026"
        }
      },
      "stdout": {
        "content": "",
        "sha256": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        "originalRawSha256": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        "onlyPathRedactions": false
      },
      "stderr": {
        "content": "error: no rules expected `.`\n --> <REVIEW_ROOT>/original_controls.rs:8:102\n  |\n8 | ...heme\":EVERYDAY.algorithm_id(),\"seed\":[n;32].to_vec(),\"public_hex\":bytes_to_hex(&k.public_key)})).unwrap()\n  |                                               ^ no rules expected this token in macro call\n  |\n  = note: while trying to match end of macro\n\nerror: aborting due to 1 previous error\n\n",
        "sha256": "a55365d54a8c445f593508e02a42ebb2b7b19e8ed9727ba281070fe24d2b6eb6",
        "originalRawSha256": "581e7e8c3ea6f954ac34e22cd5cb2d7018e1f39e10e62487cd10f3d7fa355674",
        "onlyPathRedactions": true
      }
    },
    "original-compile-unfunded-fixture": {
      "record": {
        "name": "original-compile",
        "argv": [
          "rustc",
          "--edition=2021",
          "--test",
          "<REVIEW_ROOT>/original_controls.rs",
          "-L",
          "dependency=<CARGO_TARGET_CACHE>/debug/deps",
          "-o",
          "<REVIEW_ROOT>/original-controls",
          "--extern",
          "postfiat_rpc_sdk=<CARGO_TARGET_CACHE>/debug/deps/libpostfiat_rpc_sdk-7adc41a5b63bd0c0.rlib",
          "--extern",
          "postfiat_types=<CARGO_TARGET_CACHE>/debug/deps/libpostfiat_types-2ff96c31e979f86a.rlib",
          "--extern",
          "postfiat_execution=<CARGO_TARGET_CACHE>/debug/deps/libpostfiat_execution-ecdc09ba2599f514.rlib",
          "--extern",
          "postfiat_crypto_provider=<CARGO_TARGET_CACHE>/debug/deps/libpostfiat_crypto_provider-999bd2088ff867cc.rlib",
          "--extern",
          "serde_json=<CARGO_TARGET_CACHE>/debug/deps/libserde_json-7842956103c06b5d.rlib"
        ],
        "cwd": "source",
        "startedAt": "2026-12-06T14:42:40.005520+00:00",
        "finishedAt": "2026-12-06T14:42:42.517432+00:00",
        "exitCode": 0,
        "stdoutSha256": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        "stderrSha256": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        "environment": {
          "CARGO_TARGET_DIR": "shared build cache; compilation uses pinned source",
          "PROPTEST_RNG_SEED": "5562026"
        }
      },
      "stdout": {
        "content": "",
        "sha256": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        "originalRawSha256": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        "onlyPathRedactions": false
      },
      "stderr": {
        "content": "",
        "sha256": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        "originalRawSha256": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        "onlyPathRedactions": false
      }
    },
    "original-compile": {
      "record": {
        "name": "original-compile",
        "argv": [
          "rustc",
          "--edition=2021",
          "--test",
          "<REVIEW_ROOT>/original_controls.rs",
          "-L",
          "dependency=<CARGO_TARGET_CACHE>/debug/deps",
          "-o",
          "<REVIEW_ROOT>/original-controls",
          "--extern",
          "postfiat_rpc_sdk=<CARGO_TARGET_CACHE>/debug/deps/libpostfiat_rpc_sdk-7adc41a5b63bd0c0.rlib",
          "--extern",
          "postfiat_types=<CARGO_TARGET_CACHE>/debug/deps/libpostfiat_types-2ff96c31e979f86a.rlib",
          "--extern",
          "postfiat_execution=<CARGO_TARGET_CACHE>/debug/deps/libpostfiat_execution-ecdc09ba2599f514.rlib",
          "--extern",
          "postfiat_crypto_provider=<CARGO_TARGET_CACHE>/debug/deps/libpostfiat_crypto_provider-999bd2088ff867cc.rlib",
          "--extern",
          "serde_json=<CARGO_TARGET_CACHE>/debug/deps/libserde_json-7842956103c06b5d.rlib"
        ],
        "cwd": "source",
        "startedAt": "2026-12-06T14:48:14.215804+00:00",
        "finishedAt": "2026-12-06T14:48:15.997284+00:00",
        "exitCode": 0,
        "stdoutSha256": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        "stderrSha256": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        "environment": {
          "CARGO_TARGET_DIR": "shared build cache; compilation uses pinned source",
          "PROPTEST_RNG_SEED": "5562026",
          "PFT_TEST_ROOT_ACCOUNTS": null
        }
      },
      "stdout": {
        "content": "",
        "sha256": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        "originalRawSha256": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        "onlyPathRedactions": false
      },
      "stderr": {
        "content": "",
        "sha256": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        "originalRawSha256": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        "onlyPathRedactions": false
      }
    },
    "original-native-funded-fixture": {
      "record": {
        "name": "original-native",
        "argv": [
          "<REVIEW_ROOT>/original-controls",
          "--nocapture"
        ],
        "cwd": "source",
        "startedAt": "2026-12-06T14:44:57.984284+00:00",
        "finishedAt": "2026-12-06T14:46:47.700986+00:00",
        "exitCode": 101,
        "stdoutSha256": "031ecc23514af6e9d765da122a8cd50bdcdd34b9a7d447266e06e9c3a4f6649e",
        "stderrSha256": "c763a3dcde0224c0052197b25806b01c167358fcdcae9932f4096136869b5bca",
        "environment": {
          "CARGO_TARGET_DIR": "shared build cache; compilation uses pinned source",
          "PROPTEST_RNG_SEED": "5562026"
        }
      },
      "stdout": {
        "content": "\nrunning 5 tests\nlegacy genesis/account/ledger/object extension omission passed in feature-enabled build\ntest default_profile_serialization_omits_root_extensions ... ok\n4 restore-domain, 3 consent mutation, 3 signer precondition and cross-lane controls passed\ntest root_restore_and_consent_domains_are_bound ... ok\ntest epoch_rotation_guard_boundary_and_permanent_identity has been running for over 60 seconds\ntest previously_appointed_key_cannot_be_reappointed has been running for over 60 seconds\ntest rotation_rejects_old_new_wrong_epoch_and_altered_envelopes_atomically has been running for over 60 seconds\ntest rotation_rejects_old_new_wrong_epoch_and_altered_envelopes_atomically ... FAILED\nnative permanent key reuse rejection is atomic\ntest previously_appointed_key_cannot_be_reappointed ... ok\nrotation3->10, exclusive boundary, same-height guard epoch, permanent old/current binding and control replay atomicity passed\ntest epoch_rotation_guard_boundary_and_permanent_identity ... ok\n\nfailures:\n\nfailures:\n    rotation_rejects_old_new_wrong_epoch_and_altered_envelopes_atomically\n\ntest result: FAILED. 4 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 109.30s\n\n",
        "sha256": "031ecc23514af6e9d765da122a8cd50bdcdd34b9a7d447266e06e9c3a4f6649e",
        "originalRawSha256": "031ecc23514af6e9d765da122a8cd50bdcdd34b9a7d447266e06e9c3a4f6649e",
        "onlyPathRedactions": false
      },
      "stderr": {
        "content": "\nthread 'rotation_rejects_old_new_wrong_epoch_and_altered_envelopes_atomically' (9653371) panicked at <REVIEW_ROOT>/original_controls.rs:55:2:\nassertion failed: execute_transfer(&f.g, &mut f.l, &valid).accepted\nnote: run with `RUST_BACKTRACE=1` environment variable to display a backtrace\n",
        "sha256": "433ee332b5eb740a0a35f72be261528b62cc65d74de3c94b83badb49e75ac804",
        "originalRawSha256": "c763a3dcde0224c0052197b25806b01c167358fcdcae9932f4096136869b5bca",
        "onlyPathRedactions": true
      }
    },
    "original-native-unfunded-fixture": {
      "record": {
        "name": "original-native",
        "argv": [
          "<REVIEW_ROOT>/original-controls",
          "--nocapture"
        ],
        "cwd": "source",
        "startedAt": "2026-12-06T14:42:42.518272+00:00",
        "finishedAt": "2026-12-06T14:43:54.968436+00:00",
        "exitCode": 101,
        "stdoutSha256": "d46774a05b8288385f1c9d6bd3291ea59007d9a177daeeb78e0b3b5aee7b3019",
        "stderrSha256": "283afb0ce622760d273660d305cc9df8fcf2f453e96cc9333a2304f6b96000de",
        "environment": {
          "CARGO_TARGET_DIR": "shared build cache; compilation uses pinned source",
          "PROPTEST_RNG_SEED": "5562026"
        }
      },
      "stdout": {
        "content": "\nrunning 5 tests\nlegacy genesis/account/ledger/object extension omission passed in feature-enabled build\ntest default_profile_serialization_omits_root_extensions ... ok\n4 restore-domain, 3 consent mutation, 3 signer precondition and cross-lane controls passed\ntest root_restore_and_consent_domains_are_bound ... ok\ntest epoch_rotation_guard_boundary_and_permanent_identity has been running for over 60 seconds\ntest previously_appointed_key_cannot_be_reappointed has been running for over 60 seconds\ntest rotation_rejects_old_new_wrong_epoch_and_altered_envelopes_atomically has been running for over 60 seconds\ntest epoch_rotation_guard_boundary_and_permanent_identity ... FAILED\ntest rotation_rejects_old_new_wrong_epoch_and_altered_envelopes_atomically ... FAILED\ntest previously_appointed_key_cannot_be_reappointed ... FAILED\n\nfailures:\n\nfailures:\n    epoch_rotation_guard_boundary_and_permanent_identity\n    previously_appointed_key_cannot_be_reappointed\n    rotation_rejects_old_new_wrong_epoch_and_altered_envelopes_atomically\n\ntest result: FAILED. 2 passed; 3 failed; 0 ignored; 0 measured; 0 filtered out; finished in 71.92s\n\n",
        "sha256": "d46774a05b8288385f1c9d6bd3291ea59007d9a177daeeb78e0b3b5aee7b3019",
        "originalRawSha256": "d46774a05b8288385f1c9d6bd3291ea59007d9a177daeeb78e0b3b5aee7b3019",
        "onlyPathRedactions": false
      },
      "stderr": {
        "content": "\nthread 'epoch_rotation_guard_boundary_and_permanent_identity' (9648586) panicked at <REVIEW_ROOT>/original_controls.rs:22:62:\nReceipt { tx_id: \"38367827b36cb10913f1d12fd1bb0a352a6da1c8bc546c4d4b7b9fb396e15f76984d7a14260bd7f9c7e3f05857febf3d\", accepted: false, code: \"insufficient_protection_fees\", message: \"replacement requires a prepaid edit or protected fees\", fee_charged: 0, fee_burned: 0, minimum_fee: 0, account_reserve: 0, state_expansion_fee: 0, nft_issuer_transfer_fee: 0, nft_issuer_transfer_fee_recipient: None, nft_collection_flags: 0, offer_id: None, offer_fills: [], atomic_swap_legs: None, bridge_hold_events: [] }\nnote: run with `RUST_BACKTRACE=1` environment variable to display a backtrace\n\nthread 'rotation_rejects_old_new_wrong_epoch_and_altered_envelopes_atomically' (9648589) panicked at <REVIEW_ROOT>/original_controls.rs:22:62:\nReceipt { tx_id: \"a298f9459ae51273f101f59768dcefd9414372ee9862fb08c3eb71a6f994336f2a5c65a62eaffad7cc6d0c9b3937d78f\", accepted: false, code: \"insufficient_protection_fees\", message: \"replacement requires a prepaid edit or protected fees\", fee_charged: 0, fee_burned: 0, minimum_fee: 0, account_reserve: 0, state_expansion_fee: 0, nft_issuer_transfer_fee: 0, nft_issuer_transfer_fee_recipient: None, nft_collection_flags: 0, offer_id: None, offer_fills: [], atomic_swap_legs: None, bridge_hold_events: [] }\n\nthread 'previously_appointed_key_cannot_be_reappointed' (9648587) panicked at <REVIEW_ROOT>/original_controls.rs:22:62:\nReceipt { tx_id: \"8c14d73523751e7fda1c0c49b705f5d0da128bad5991536948115c72e1d5e098b4c983d82092f5d6b937e5972b211e80\", accepted: false, code: \"insufficient_protection_fees\", message: \"replacement requires a prepaid edit or protected fees\", fee_charged: 0, fee_burned: 0, minimum_fee: 0, account_reserve: 0, state_expansion_fee: 0, nft_issuer_transfer_fee: 0, nft_issuer_transfer_fee_recipient: None, nft_collection_flags: 0, offer_id: None, offer_fills: [], atomic_swap_legs: None, bridge_hold_events: [] }\n",
        "sha256": "29496f5e88d662b4f1b3ee469c569adc9aaf04da86697de1d2362909dbf99d59",
        "originalRawSha256": "283afb0ce622760d273660d305cc9df8fcf2f453e96cc9333a2304f6b96000de",
        "onlyPathRedactions": true
      }
    },
    "original-native": {
      "record": {
        "name": "original-native",
        "argv": [
          "<REVIEW_ROOT>/original-controls",
          "--exact",
          "rotation_rejects_old_new_wrong_epoch_and_altered_envelopes_atomically",
          "--nocapture"
        ],
        "cwd": "source",
        "startedAt": "2026-12-06T14:48:15.998257+00:00",
        "finishedAt": "2026-12-06T14:49:24.922181+00:00",
        "exitCode": 0,
        "stdoutSha256": "69e1e44f3472d4585000b1f7b31420687367ca0e497a7cc083d50f14a1df6821",
        "stderrSha256": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        "environment": {
          "CARGO_TARGET_DIR": "shared build cache; compilation uses pinned source",
          "PROPTEST_RNG_SEED": "5562026",
          "PFT_TEST_ROOT_ACCOUNTS": null
        }
      },
      "stdout": {
        "content": "\nrunning 1 test\ntest rotation_rejects_old_new_wrong_epoch_and_altered_envelopes_atomically has been running for over 60 seconds\n10 negative signed-envelope controls unchanged; current key/epoch positive accepted\ntest rotation_rejects_old_new_wrong_epoch_and_altered_envelopes_atomically ... ok\n\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 4 filtered out; finished in 68.47s\n\n",
        "sha256": "69e1e44f3472d4585000b1f7b31420687367ca0e497a7cc083d50f14a1df6821",
        "originalRawSha256": "69e1e44f3472d4585000b1f7b31420687367ca0e497a7cc083d50f14a1df6821",
        "onlyPathRedactions": false
      },
      "stderr": {
        "content": "",
        "sha256": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        "originalRawSha256": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        "onlyPathRedactions": false
      }
    },
    "root-link-artifacts": {
      "record": {
        "name": "root-link-artifacts",
        "argv": [
          "cargo",
          "test",
          "--locked",
          "--offline",
          "-p",
          "postfiat-rpc-sdk",
          "--features",
          "new-devnet-accounts",
          "--test",
          "root_accounts",
          "--no-run",
          "--message-format=json"
        ],
        "cwd": "source",
        "startedAt": "2026-12-06T14:41:18.044263+00:00",
        "finishedAt": "2026-12-06T14:41:18.519918+00:00",
        "exitCode": 0,
        "stdoutSha256": "32b19a1d406d86f402429e733dfdc023c4c89b8356d30dae395a0760e4c5f712",
        "stderrSha256": "2a1e7751a9f78f5a0940ed0bd1acc47b136658bb21b2c26f86c1766f51062fea",
        "environment": {
          "CARGO_TARGET_DIR": "shared build cache; compilation uses pinned source",
          "PROPTEST_RNG_SEED": "5562026"
        }
      },
      "stdout": {
        "content": "{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#proc-macro2@1.0.107\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/proc-macro2-1.0.107/Cargo.toml\",\"target\":{\"kind\":[\"custom-build\"],\"crate_types\":[\"bin\"],\"name\":\"build-script-build\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/proc-macro2-1.0.107/build.rs\",\"edition\":\"2021\",\"doc\":false,\"doctest\":false,\"test\":false},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":0,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"default\",\"proc-macro\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/build/proc-macro2-d406248217e98c3a/build-script-build\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"build-script-executed\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#proc-macro2@1.0.107\",\"linked_libs\":[],\"linked_paths\":[],\"cfgs\":[\"wrap_proc_macro\",\"proc_macro_span_location\",\"proc_macro_span_file\"],\"env\":[],\"out_dir\":\"<CARGO_TARGET_CACHE>/debug/build/proc-macro2-ca7f1db4fddb9dd0/out\"}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#unicode-ident@1.0.27\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/unicode-ident-1.0.27/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"unicode_ident\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/unicode-ident-1.0.27/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":0,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libunicode_ident-6daec4e1ab6a49c8.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libunicode_ident-6daec4e1ab6a49c8.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#quote@1.0.47\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/quote-1.0.47/Cargo.toml\",\"target\":{\"kind\":[\"custom-build\"],\"crate_types\":[\"bin\"],\"name\":\"build-script-build\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/quote-1.0.47/build.rs\",\"edition\":\"2021\",\"doc\":false,\"doctest\":false,\"test\":false},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":0,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"default\",\"proc-macro\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/build/quote-a730ec9c814b9f2d/build-script-build\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#cfg-if@1.0.5\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/cfg-if-1.0.5/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"cfg_if\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/cfg-if-1.0.5/src/lib.rs\",\"edition\":\"2018\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libcfg_if-b6e488bc1e9b6d40.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libcfg_if-b6e488bc1e9b6d40.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#libc@0.2.191\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/libc-0.2.191/Cargo.toml\",\"target\":{\"kind\":[\"custom-build\"],\"crate_types\":[\"bin\"],\"name\":\"build-script-build\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/libc-0.2.191/build.rs\",\"edition\":\"2021\",\"doc\":false,\"doctest\":false,\"test\":false},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":0,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"default\",\"std\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/build/libc-588533fe9bc54e52/build-script-build\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#serde_core@1.0.229\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/serde_core-1.0.229/Cargo.toml\",\"target\":{\"kind\":[\"custom-build\"],\"crate_types\":[\"bin\"],\"name\":\"build-script-build\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/serde_core-1.0.229/build.rs\",\"edition\":\"2021\",\"doc\":false,\"doctest\":false,\"test\":false},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":0,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"alloc\",\"rc\",\"result\",\"std\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/build/serde_core-3a007133389d8652/build-script-build\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#autocfg@1.5.1\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/autocfg-1.5.1/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"autocfg\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/autocfg-1.5.1/src/lib.rs\",\"edition\":\"2015\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":0,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libautocfg-836b8e3c03ff3cb2.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libautocfg-836b8e3c03ff3cb2.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#serde@1.0.229\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/serde-1.0.229/Cargo.toml\",\"target\":{\"kind\":[\"custom-build\"],\"crate_types\":[\"bin\"],\"name\":\"build-script-build\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/serde-1.0.229/build.rs\",\"edition\":\"2021\",\"doc\":false,\"doctest\":false,\"test\":false},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":0,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"alloc\",\"default\",\"derive\",\"rc\",\"serde_derive\",\"std\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/build/serde-a26b3b8c3e5a2f89/build-script-build\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#zerocopy@0.8.65\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/zerocopy-0.8.65/Cargo.toml\",\"target\":{\"kind\":[\"custom-build\"],\"crate_types\":[\"bin\"],\"name\":\"build-script-build\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/zerocopy-0.8.65/build.rs\",\"edition\":\"2021\",\"doc\":false,\"doctest\":false,\"test\":false},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":0,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"simd\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/build/zerocopy-8d6d30806e5f9760/build-script-build\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#crossbeam-utils@0.8.23\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/crossbeam-utils-0.8.23/Cargo.toml\",\"target\":{\"kind\":[\"custom-build\"],\"crate_types\":[\"bin\"],\"name\":\"build-script-build\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/crossbeam-utils-0.8.23/build.rs\",\"edition\":\"2021\",\"doc\":false,\"doctest\":false,\"test\":false},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":0,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"default\",\"std\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/build/crossbeam-utils-9a4cc8175bb20108/build-script-build\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#proc-macro2@1.0.107\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/proc-macro2-1.0.107/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"proc_macro2\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/proc-macro2-1.0.107/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":0,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"default\",\"proc-macro\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libproc_macro2-008e9864451a25ed.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libproc_macro2-008e9864451a25ed.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"build-script-executed\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#quote@1.0.47\",\"linked_libs\":[],\"linked_paths\":[],\"cfgs\":[],\"env\":[],\"out_dir\":\"<CARGO_TARGET_CACHE>/debug/build/quote-6006dd28adf296c3/out\"}\n{\"reason\":\"build-script-executed\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#libc@0.2.191\",\"linked_libs\":[],\"linked_paths\":[],\"cfgs\":[],\"env\":[],\"out_dir\":\"<CARGO_TARGET_CACHE>/debug/build/libc-f3f2299d426d974a/out\"}\n{\"reason\":\"build-script-executed\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#serde_core@1.0.229\",\"linked_libs\":[],\"linked_paths\":[],\"cfgs\":[],\"env\":[],\"out_dir\":\"<CARGO_TARGET_CACHE>/debug/build/serde_core-5f1a6a6130addff7/out\"}\n{\"reason\":\"build-script-executed\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#serde@1.0.229\",\"linked_libs\":[],\"linked_paths\":[],\"cfgs\":[\"if_docsrs_then_no_serde_core\"],\"env\":[],\"out_dir\":\"<CARGO_TARGET_CACHE>/debug/build/serde-a333548984e16b6e/out\"}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#num-traits@0.2.19\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/num-traits-0.2.19/Cargo.toml\",\"target\":{\"kind\":[\"custom-build\"],\"crate_types\":[\"bin\"],\"name\":\"build-script-build\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/num-traits-0.2.19/build.rs\",\"edition\":\"2021\",\"doc\":false,\"doctest\":false,\"test\":false},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":0,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"default\",\"i128\",\"std\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/build/num-traits-d3db48bac0e87106/build-script-build\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"build-script-executed\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#zerocopy@0.8.65\",\"linked_libs\":[],\"linked_paths\":[],\"cfgs\":[\"no_zerocopy_allocator_api_1_100_0\"],\"env\":[],\"out_dir\":\"<CARGO_TARGET_CACHE>/debug/build/zerocopy-ae6f537fae18e8c2/out\"}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#either@1.19.0\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/either-1.19.0/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"either\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/either-1.19.0/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"std\",\"use_std\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libeither-96fc7ff4594f2e44.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libeither-96fc7ff4594f2e44.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"build-script-executed\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#crossbeam-utils@0.8.23\",\"linked_libs\":[],\"linked_paths\":[],\"cfgs\":[],\"env\":[],\"out_dir\":\"<CARGO_TARGET_CACHE>/debug/build/crossbeam-utils-fb0cc2b02275f32a/out\"}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#once_cell@1.21.4\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/once_cell-1.21.4/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"once_cell\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/once_cell-1.21.4/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"alloc\",\"default\",\"race\",\"std\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libonce_cell-a3c870353a5f2150.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libonce_cell-a3c870353a5f2150.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#quote@1.0.47\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/quote-1.0.47/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"quote\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/quote-1.0.47/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":0,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"default\",\"proc-macro\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libquote-913d1b9a024d9ad0.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libquote-913d1b9a024d9ad0.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#libc@0.2.191\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/libc-0.2.191/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"libc\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/libc-0.2.191/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"default\",\"std\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/liblibc-10adcd5f3a3900f0.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/liblibc-10adcd5f3a3900f0.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#serde_core@1.0.229\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/serde_core-1.0.229/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"serde_core\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/serde_core-1.0.229/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"alloc\",\"rc\",\"result\",\"std\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libserde_core-e0fc7f0931e78286.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libserde_core-e0fc7f0931e78286.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"build-script-executed\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#num-traits@0.2.19\",\"linked_libs\":[],\"linked_paths\":[],\"cfgs\":[\"has_total_cmp\"],\"env\":[],\"out_dir\":\"<CARGO_TARGET_CACHE>/debug/build/num-traits-940c0a82f3d4456b/out\"}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#zerocopy@0.8.65\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/zerocopy-0.8.65/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"zerocopy\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/zerocopy-0.8.65/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"simd\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libzerocopy-fb9d89ce7976d4c6.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libzerocopy-fb9d89ce7976d4c6.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#crossbeam-utils@0.8.23\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/crossbeam-utils-0.8.23/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"crossbeam_utils\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/crossbeam-utils-0.8.23/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"default\",\"std\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libcrossbeam_utils-84a929226f57cf23.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libcrossbeam_utils-84a929226f57cf23.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#crossbeam-epoch@0.9.21\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/crossbeam-epoch-0.9.21/Cargo.toml\",\"target\":{\"kind\":[\"custom-build\"],\"crate_types\":[\"bin\"],\"name\":\"build-script-build\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/crossbeam-epoch-0.9.21/build.rs\",\"edition\":\"2021\",\"doc\":false,\"doctest\":false,\"test\":false},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":0,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"alloc\",\"std\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/build/crossbeam-epoch-7afd01470d517194/build-script-build\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#pin-project-lite@0.2.18\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/pin-project-lite-0.2.18/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"pin_project_lite\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/pin-project-lite-0.2.18/src/lib.rs\",\"edition\":\"2018\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libpin_project_lite-f525e879ca987c5d.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libpin_project_lite-f525e879ca987c5d.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#crossbeam-deque@0.8.8\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/crossbeam-deque-0.8.8/Cargo.toml\",\"target\":{\"kind\":[\"custom-build\"],\"crate_types\":[\"bin\"],\"name\":\"build-script-build\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/crossbeam-deque-0.8.8/build.rs\",\"edition\":\"2021\",\"doc\":false,\"doctest\":false,\"test\":false},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":0,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"default\",\"std\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/build/crossbeam-deque-635149c69cf22909/build-script-build\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#rayon-core@1.13.0\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/rayon-core-1.13.0/Cargo.toml\",\"target\":{\"kind\":[\"custom-build\"],\"crate_types\":[\"bin\"],\"name\":\"build-script-build\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/rayon-core-1.13.0/build.rs\",\"edition\":\"2021\",\"doc\":false,\"doctest\":false,\"test\":false},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":0,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/build/rayon-core-e9eb415110207b2d/build-script-build\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#syn@3.0.10\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/syn-3.0.10/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"syn\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/syn-3.0.10/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":0,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"clone-impls\",\"default\",\"derive\",\"extra-traits\",\"full\",\"parsing\",\"printing\",\"proc-macro\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libsyn-f941204e4fdb591a.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libsyn-f941204e4fdb591a.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#syn@2.0.119\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/syn-2.0.119/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"syn\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/syn-2.0.119/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":0,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"clone-impls\",\"default\",\"derive\",\"extra-traits\",\"full\",\"parsing\",\"printing\",\"proc-macro\",\"visit\",\"visit-mut\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libsyn-b7f2ad870c198259.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libsyn-b7f2ad870c198259.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#getrandom@0.2.17\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/getrandom-0.2.17/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"getrandom\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/getrandom-0.2.17/src/lib.rs\",\"edition\":\"2018\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"std\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libgetrandom-33a0baa808fc559d.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libgetrandom-33a0baa808fc559d.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#num-traits@0.2.19\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/num-traits-0.2.19/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"num_traits\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/num-traits-0.2.19/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"default\",\"i128\",\"std\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libnum_traits-4804c0718ffce6b6.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libnum_traits-4804c0718ffce6b6.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"build-script-executed\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#crossbeam-epoch@0.9.21\",\"linked_libs\":[],\"linked_paths\":[],\"cfgs\":[],\"env\":[],\"out_dir\":\"<CARGO_TARGET_CACHE>/debug/build/crossbeam-epoch-2fe065436430fb76/out\"}\n{\"reason\":\"build-script-executed\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#crossbeam-deque@0.8.8\",\"linked_libs\":[],\"linked_paths\":[],\"cfgs\":[],\"env\":[],\"out_dir\":\"<CARGO_TARGET_CACHE>/debug/build/crossbeam-deque-801f8688871f762f/out\"}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#ppv-lite86@0.2.21\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/ppv-lite86-0.2.21/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"ppv_lite86\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/ppv-lite86-0.2.21/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"simd\",\"std\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libppv_lite86-f088d3ca7cc02326.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libppv_lite86-f088d3ca7cc02326.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"build-script-executed\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#rayon-core@1.13.0\",\"linked_libs\":[],\"linked_paths\":[],\"cfgs\":[],\"env\":[],\"out_dir\":\"<CARGO_TARGET_CACHE>/debug/build/rayon-core-b2dfaf778296f97b/out\"}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#itertools@0.12.1\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/itertools-0.12.1/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"itertools\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/itertools-0.12.1/src/lib.rs\",\"edition\":\"2018\",\"doc\":true,\"doctest\":true,\"test\":false},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"default\",\"use_alloc\",\"use_std\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libitertools-0c4fda41041f3861.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libitertools-0c4fda41041f3861.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#tracing-core@0.1.36\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/tracing-core-0.1.36/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"tracing_core\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/tracing-core-0.1.36/src/lib.rs\",\"edition\":\"2018\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"default\",\"once_cell\",\"std\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libtracing_core-56de2397c979d205.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libtracing_core-56de2397c979d205.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#serde_derive@1.0.229\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/serde_derive-1.0.229/Cargo.toml\",\"target\":{\"kind\":[\"proc-macro\"],\"crate_types\":[\"proc-macro\"],\"name\":\"serde_derive\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/serde_derive-1.0.229/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":0,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"default\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libserde_derive-1b4c7a3d6e75f66c.dylib\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#rand_core@0.6.4\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/rand_core-0.6.4/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"rand_core\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/rand_core-0.6.4/src/lib.rs\",\"edition\":\"2018\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"alloc\",\"getrandom\",\"std\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/librand_core-06655ff9388b768d.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/librand_core-06655ff9388b768d.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#num-integer@0.1.47\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/num-integer-0.1.47/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"num_integer\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/num-integer-0.1.47/src/lib.rs\",\"edition\":\"2018\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"i128\",\"std\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libnum_integer-aff43d01fcce2d6d.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libnum_integer-aff43d01fcce2d6d.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#crossbeam-epoch@0.9.21\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/crossbeam-epoch-0.9.21/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"crossbeam_epoch\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/crossbeam-epoch-0.9.21/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"alloc\",\"std\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libcrossbeam_epoch-f6856cda53e5b3ce.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libcrossbeam_epoch-f6856cda53e5b3ce.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#tracing-attributes@0.1.31\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/tracing-attributes-0.1.31/Cargo.toml\",\"target\":{\"kind\":[\"proc-macro\"],\"crate_types\":[\"proc-macro\"],\"name\":\"tracing_attributes\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/tracing-attributes-0.1.31/src/lib.rs\",\"edition\":\"2018\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":0,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libtracing_attributes-067e28ae1d2eeaa0.dylib\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#typenum@1.20.1\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/typenum-1.20.1/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"typenum\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/typenum-1.20.1/src/lib.rs\",\"edition\":\"2018\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"const-generics\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libtypenum-0e2fdcbae7db4b60.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libtypenum-0e2fdcbae7db4b60.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#version_check@0.9.5\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/version_check-0.9.5/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"version_check\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/version_check-0.9.5/src/lib.rs\",\"edition\":\"2015\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":0,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libversion_check-dfb5db2fd5065e68.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libversion_check-dfb5db2fd5065e68.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#semver@1.0.28\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/semver-1.0.28/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"semver\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/semver-1.0.28/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":0,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"default\",\"std\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libsemver-cfc081e2faf9aab1.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libsemver-cfc081e2faf9aab1.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#itertools@0.14.0\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/itertools-0.14.0/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"itertools\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/itertools-0.14.0/src/lib.rs\",\"edition\":\"2018\",\"doc\":true,\"doctest\":true,\"test\":false},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"default\",\"use_alloc\",\"use_std\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libitertools-94abe3f1f90596fa.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libitertools-94abe3f1f90596fa.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#thiserror@1.0.69\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/thiserror-1.0.69/Cargo.toml\",\"target\":{\"kind\":[\"custom-build\"],\"crate_types\":[\"bin\"],\"name\":\"build-script-build\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/thiserror-1.0.69/build.rs\",\"edition\":\"2021\",\"doc\":false,\"doctest\":false,\"test\":false},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":0,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/build/thiserror-dd6c6de9cd885cba/build-script-build\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#serde@1.0.229\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/serde-1.0.229/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"serde\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/serde-1.0.229/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"alloc\",\"default\",\"derive\",\"rc\",\"serde_derive\",\"std\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libserde-5394e2424c0648b6.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libserde-5394e2424c0648b6.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#rand_chacha@0.3.1\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/rand_chacha-0.3.1/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"rand_chacha\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/rand_chacha-0.3.1/src/lib.rs\",\"edition\":\"2018\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"std\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/librand_chacha-95a0f847ac3ae40b.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/librand_chacha-95a0f847ac3ae40b.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#crossbeam-deque@0.8.8\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/crossbeam-deque-0.8.8/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"crossbeam_deque\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/crossbeam-deque-0.8.8/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"default\",\"std\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libcrossbeam_deque-8b512dc309cbacd9.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libcrossbeam_deque-8b512dc309cbacd9.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#num-bigint@0.4.8\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/num-bigint-0.4.8/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"num_bigint\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/num-bigint-0.4.8/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libnum_bigint-719be91f82f30caa.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libnum_bigint-719be91f82f30caa.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#tracing@0.1.44\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/tracing-0.1.44/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"tracing\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/tracing-0.1.44/src/lib.rs\",\"edition\":\"2018\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"attributes\",\"default\",\"std\",\"tracing-attributes\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libtracing-7f8f6cabeca86ad7.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libtracing-7f8f6cabeca86ad7.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#rustc_version@0.4.1\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/rustc_version-0.4.1/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"rustc_version\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/rustc_version-0.4.1/src/lib.rs\",\"edition\":\"2018\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":0,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/librustc_version-a139a8c51ad2ca08.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/librustc_version-a139a8c51ad2ca08.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"build-script-executed\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#thiserror@1.0.69\",\"linked_libs\":[],\"linked_paths\":[],\"cfgs\":[],\"env\":[],\"out_dir\":\"<CARGO_TARGET_CACHE>/debug/build/thiserror-0131d91ae01a690f/out\"}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#thiserror-impl@1.0.69\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/thiserror-impl-1.0.69/Cargo.toml\",\"target\":{\"kind\":[\"proc-macro\"],\"crate_types\":[\"proc-macro\"],\"name\":\"thiserror_impl\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/thiserror-impl-1.0.69/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":0,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libthiserror_impl-0817e721b2c44332.dylib\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#memchr@2.8.3\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/memchr-2.8.3/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"memchr\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/memchr-2.8.3/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"alloc\",\"default\",\"std\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libmemchr-ea1665cd7294613b.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libmemchr-ea1665cd7294613b.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#spin@0.9.9\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/spin-0.9.9/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"spin\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/spin-0.9.9/src/lib.rs\",\"edition\":\"2015\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"once\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libspin-65bc76559f7ce773.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libspin-65bc76559f7ce773.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#p3-util@0.4.3-succinct\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/p3-util-0.4.3-succinct/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"p3_util\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/p3-util-0.4.3-succinct/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libp3_util-21bded5524d02895.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libp3_util-21bded5524d02895.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#rand@0.8.8\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/rand-0.8.8/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"rand\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/rand-0.8.8/src/lib.rs\",\"edition\":\"2018\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"alloc\",\"default\",\"getrandom\",\"libc\",\"min_const_gen\",\"rand_chacha\",\"std\",\"std_rng\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/librand-8a3b842276d62017.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/librand-8a3b842276d62017.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#rayon-core@1.13.0\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/rayon-core-1.13.0/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"rayon_core\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/rayon-core-1.13.0/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/librayon_core-6b9542ca7749c4e9.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/librayon_core-6b9542ca7749c4e9.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#gcd@2.3.0\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/gcd-2.3.0/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"gcd\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/gcd-2.3.0/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libgcd-62c132cd3c69a64f.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libgcd-62c132cd3c69a64f.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#lazy_static@1.5.1\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/lazy_static-1.5.1/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"lazy_static\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/lazy_static-1.5.1/src/lib.rs\",\"edition\":\"2015\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"spin\",\"spin_no_std\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/liblazy_static-9b30b04f4f4c7bb0.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/liblazy_static-9b30b04f4f4c7bb0.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#thiserror@1.0.69\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/thiserror-1.0.69/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"thiserror\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/thiserror-1.0.69/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libthiserror-1f4eedd9f9979f06.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libthiserror-1f4eedd9f9979f06.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#generic-array@0.14.7\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/generic-array-0.14.7/Cargo.toml\",\"target\":{\"kind\":[\"custom-build\"],\"crate_types\":[\"bin\"],\"name\":\"build-script-build\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/generic-array-0.14.7/build.rs\",\"edition\":\"2015\",\"doc\":false,\"doctest\":false,\"test\":false},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":0,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"more_lengths\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/build/generic-array-77a2005f66ca44d9/build-script-build\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#num-bigint@0.3.3\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/num-bigint-0.3.3/Cargo.toml\",\"target\":{\"kind\":[\"custom-build\"],\"crate_types\":[\"bin\"],\"name\":\"build-script-build\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/num-bigint-0.3.3/build.rs\",\"edition\":\"2018\",\"doc\":false,\"doctest\":false,\"test\":false},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":0,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"default\",\"std\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/build/num-bigint-9abe27224becbd03/build-script-build\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#syn@1.0.109\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/syn-1.0.109/Cargo.toml\",\"target\":{\"kind\":[\"custom-build\"],\"crate_types\":[\"bin\"],\"name\":\"build-script-build\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/syn-1.0.109/build.rs\",\"edition\":\"2018\",\"doc\":false,\"doctest\":false,\"test\":false},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":0,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"clone-impls\",\"default\",\"derive\",\"fold\",\"full\",\"parsing\",\"printing\",\"proc-macro\",\"quote\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/build/syn-69b8dd54044ae05a/build-script-build\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#num-integer@0.1.47\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/num-integer-0.1.47/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"num_integer\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/num-integer-0.1.47/src/lib.rs\",\"edition\":\"2018\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":0,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"default\",\"i128\",\"std\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libnum_integer-5f716de97af480ce.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libnum_integer-5f716de97af480ce.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#rayon@1.12.0\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/rayon-1.12.0/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"rayon\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/rayon-1.12.0/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/librayon-8e033222f36647e5.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/librayon-8e033222f36647e5.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#p3-field@0.4.3-succinct\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/p3-field-0.4.3-succinct/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"p3_field\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/p3-field-0.4.3-succinct/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libp3_field-277e48f80f1f3be3.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libp3_field-277e48f80f1f3be3.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"build-script-executed\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#syn@1.0.109\",\"linked_libs\":[],\"linked_paths\":[],\"cfgs\":[\"syn_disable_nightly_tests\"],\"env\":[],\"out_dir\":\"<CARGO_TARGET_CACHE>/debug/build/syn-0f2541437b0308c8/out\"}\n{\"reason\":\"build-script-executed\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#generic-array@0.14.7\",\"linked_libs\":[],\"linked_paths\":[],\"cfgs\":[\"relaxed_coherence\"],\"env\":[],\"out_dir\":\"<CARGO_TARGET_CACHE>/debug/build/generic-array-eda20d214e6692fc/out\"}\n{\"reason\":\"build-script-executed\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#num-bigint@0.3.3\",\"linked_libs\":[],\"linked_paths\":[],\"cfgs\":[\"u64_digit\",\"has_try_from\"],\"env\":[],\"out_dir\":\"<CARGO_TARGET_CACHE>/debug/build/num-bigint-d6ffaae55dac879f/out\"}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#radium@0.7.0\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/radium-0.7.0/Cargo.toml\",\"target\":{\"kind\":[\"custom-build\"],\"crate_types\":[\"bin\"],\"name\":\"build-script-build\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/radium-0.7.0/build.rs\",\"edition\":\"2018\",\"doc\":false,\"doctest\":false,\"test\":false},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":0,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/build/radium-5dec1a226ede09c4/build-script-build\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#tap@1.0.1\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/tap-1.0.1/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"tap\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/tap-1.0.1/src/lib.rs\",\"edition\":\"2015\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libtap-17c4b2430ff92877.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libtap-17c4b2430ff92877.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#arrayvec@0.7.8\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/arrayvec-0.7.8/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"arrayvec\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/arrayvec-0.7.8/src/lib.rs\",\"edition\":\"2018\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"default\",\"std\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libarrayvec-b0840d04ab4dc3aa.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libarrayvec-b0840d04ab4dc3aa.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#futures-sink@0.3.34\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/futures-sink-0.3.34/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"futures_sink\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/futures-sink-0.3.34/src/lib.rs\",\"edition\":\"2018\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"alloc\",\"std\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libfutures_sink-51940dde7b781e4d.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libfutures_sink-51940dde7b781e4d.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#futures-core@0.3.34\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/futures-core-0.3.34/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"futures_core\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/futures-core-0.3.34/src/lib.rs\",\"edition\":\"2018\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"alloc\",\"std\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libfutures_core-cc1c9b1e719812d2.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libfutures_core-cc1c9b1e719812d2.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#p3-maybe-rayon@0.4.3-succinct\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/p3-maybe-rayon-0.4.3-succinct/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"p3_maybe_rayon\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/p3-maybe-rayon-0.4.3-succinct/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"parallel\",\"rayon\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libp3_maybe_rayon-5fb28186ea004044.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libp3_maybe_rayon-5fb28186ea004044.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#p3-symmetric@0.4.3-succinct\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/p3-symmetric-0.4.3-succinct/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"p3_symmetric\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/p3-symmetric-0.4.3-succinct/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libp3_symmetric-5395254e824246f8.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libp3_symmetric-5395254e824246f8.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#slop-algebra@6.10.0\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/slop-algebra-6.10.0/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"slop_algebra\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/slop-algebra-6.10.0/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libslop_algebra-85fff449740de4a0.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libslop_algebra-85fff449740de4a0.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"build-script-executed\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#radium@0.7.0\",\"linked_libs\":[],\"linked_paths\":[],\"cfgs\":[\"radium_atomic_8\",\"radium_atomic_16\",\"radium_atomic_32\",\"radium_atomic_64\",\"radium_atomic_ptr\"],\"env\":[],\"out_dir\":\"<CARGO_TARGET_CACHE>/debug/build/radium-e3ab8de5e90d3df5/out\"}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#num-bigint@0.3.3\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/num-bigint-0.3.3/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"num_bigint\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/num-bigint-0.3.3/src/lib.rs\",\"edition\":\"2018\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":0,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"default\",\"std\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libnum_bigint-92767b422867218c.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libnum_bigint-92767b422867218c.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#syn@1.0.109\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/syn-1.0.109/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"syn\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/syn-1.0.109/src/lib.rs\",\"edition\":\"2018\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":0,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"clone-impls\",\"default\",\"derive\",\"fold\",\"full\",\"parsing\",\"printing\",\"proc-macro\",\"quote\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libsyn-2b5e24d5c94ac630.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libsyn-2b5e24d5c94ac630.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#generic-array@0.14.7\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/generic-array-0.14.7/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"generic_array\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/generic-array-0.14.7/src/lib.rs\",\"edition\":\"2015\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"more_lengths\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libgeneric_array-f91f0da59d02d3a3.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libgeneric_array-f91f0da59d02d3a3.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#wyz@0.5.1\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/wyz-0.5.1/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"wyz\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/wyz-0.5.1/src/lib.rs\",\"edition\":\"2018\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libwyz-a8d435fd230154f0.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libwyz-a8d435fd230154f0.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#subtle@2.6.1\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/subtle-2.6.1/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"subtle\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/subtle-2.6.1/src/lib.rs\",\"edition\":\"2018\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"i128\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libsubtle-a33e985d1442f5de.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libsubtle-a33e985d1442f5de.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#strength_reduce@0.2.4\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/strength_reduce-0.2.4/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"strength_reduce\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/strength_reduce-0.2.4/src/lib.rs\",\"edition\":\"2015\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libstrength_reduce-2c83b30cd941c748.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libstrength_reduce-2c83b30cd941c748.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#p3-matrix@0.4.3-succinct\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/p3-matrix-0.4.3-succinct/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"p3_matrix\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/p3-matrix-0.4.3-succinct/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libp3_matrix-85b5f2f4bb92570d.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libp3_matrix-85b5f2f4bb92570d.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#p3-challenger@0.4.3-succinct\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/p3-challenger-0.4.3-succinct/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"p3_challenger\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/p3-challenger-0.4.3-succinct/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libp3_challenger-c0ca58ad40e25050.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libp3_challenger-c0ca58ad40e25050.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#slop-symmetric@6.10.0\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/slop-symmetric-6.10.0/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"slop_symmetric\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/slop-symmetric-6.10.0/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libslop_symmetric-c2ad724a745be433.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libslop_symmetric-c2ad724a745be433.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#radium@0.7.0\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/radium-0.7.0/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"radium\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/radium-0.7.0/src/lib.rs\",\"edition\":\"2018\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libradium-86d615846b7d40e3.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libradium-86d615846b7d40e3.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#slop-alloc@6.10.0\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/slop-alloc-6.10.0/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"slop_alloc\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/slop-alloc-6.10.0/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libslop_alloc-9a717e7c7c447cc1.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libslop_alloc-9a717e7c7c447cc1.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#addchain@0.2.2\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/addchain-0.2.2/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"addchain\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/addchain-0.2.2/src/lib.rs\",\"edition\":\"2018\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":0,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libaddchain-8b5d72cd279c499a.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libaddchain-8b5d72cd279c499a.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#regex-syntax@0.8.12\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/regex-syntax-0.8.12/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"regex_syntax\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/regex-syntax-0.8.12/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"std\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libregex_syntax-71bb505ae29365e3.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libregex_syntax-71bb505ae29365e3.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#byteorder@1.5.0\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/byteorder-1.5.0/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"byteorder\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/byteorder-1.5.0/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"i128\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libbyteorder-345d3804eab8353d.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libbyteorder-345d3804eab8353d.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#funty@2.0.0\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/funty-2.0.0/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"funty\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/funty-2.0.0/src/lib.rs\",\"edition\":\"2018\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libfunty-8e3a6480e7247606.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libfunty-8e3a6480e7247606.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#block-buffer@0.10.4\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/block-buffer-0.10.4/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"block_buffer\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/block-buffer-0.10.4/src/lib.rs\",\"edition\":\"2018\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libblock_buffer-f6f7c41ae9d085a2.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libblock_buffer-f6f7c41ae9d085a2.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#p3-dft@0.4.3-succinct\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/p3-dft-0.4.3-succinct/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"p3_dft\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/p3-dft-0.4.3-succinct/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libp3_dft-0f4015e6c95d131b.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libp3_dft-0f4015e6c95d131b.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#p3-commit@0.4.3-succinct\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/p3-commit-0.4.3-succinct/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"p3_commit\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/p3-commit-0.4.3-succinct/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libp3_commit-912f4e5e5d4802fb.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libp3_commit-912f4e5e5d4802fb.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#slop-challenger@6.10.0\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/slop-challenger-6.10.0/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"slop_challenger\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/slop-challenger-6.10.0/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libslop_challenger-424cd31d939ac4c3.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libslop_challenger-424cd31d939ac4c3.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#regex-automata@0.4.19\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/regex-automata-0.4.19/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"regex_automata\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/regex-automata-0.4.19/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"alloc\",\"dfa-build\",\"dfa-search\",\"nfa-thompson\",\"std\",\"syntax\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libregex_automata-fd72e599a5f4d0f3.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libregex_automata-fd72e599a5f4d0f3.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#slop-matrix@6.10.0\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/slop-matrix-6.10.0/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"slop_matrix\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/slop-matrix-6.10.0/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libslop_matrix-98f1587a9220a7ec.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libslop_matrix-98f1587a9220a7ec.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#ff_derive@0.13.1\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/ff_derive-0.13.1/Cargo.toml\",\"target\":{\"kind\":[\"proc-macro\"],\"crate_types\":[\"proc-macro\"],\"name\":\"ff_derive\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/ff_derive-0.13.1/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":0,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"bits\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libff_derive-eac701175800e0cc.dylib\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#bitvec@1.1.1\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/bitvec-1.1.1/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"bitvec\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/bitvec-1.1.1/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libbitvec-c30cf1c76491f5f1.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libbitvec-c30cf1c76491f5f1.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#transpose@0.2.3\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/transpose-0.2.3/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"transpose\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/transpose-0.2.3/src/lib.rs\",\"edition\":\"2015\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libtranspose-5a63e4e8657117d2.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libtranspose-5a63e4e8657117d2.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#crypto-common@0.1.7\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/crypto-common-0.1.7/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"crypto_common\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/crypto-common-0.1.7/src/lib.rs\",\"edition\":\"2018\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"std\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libcrypto_common-12b0bbe581cb7a73.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libcrypto_common-12b0bbe581cb7a73.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#futures-channel@0.3.34\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/futures-channel-0.3.34/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"futures_channel\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/futures-channel-0.3.34/src/lib.rs\",\"edition\":\"2018\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"alloc\",\"futures-sink\",\"sink\",\"std\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libfutures_channel-424f6b029a80e5f4.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libfutures_channel-424f6b029a80e5f4.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#p3-mds@0.4.3-succinct\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/p3-mds-0.4.3-succinct/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"p3_mds\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/p3-mds-0.4.3-succinct/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libp3_mds-f334d065d1bafe3e.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libp3_mds-f334d065d1bafe3e.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#p3-baby-bear@0.4.3-succinct\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/p3-baby-bear-0.4.3-succinct/Cargo.toml\",\"target\":{\"kind\":[\"custom-build\"],\"crate_types\":[\"bin\"],\"name\":\"build-script-build\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/p3-baby-bear-0.4.3-succinct/build.rs\",\"edition\":\"2021\",\"doc\":false,\"doctest\":false,\"test\":false},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":0,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/build/p3-baby-bear-31eebf5b6401b88b/build-script-build\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#p3-koala-bear@0.4.3-succinct\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/p3-koala-bear-0.4.3-succinct/Cargo.toml\",\"target\":{\"kind\":[\"custom-build\"],\"crate_types\":[\"bin\"],\"name\":\"build-script-build\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/p3-koala-bear-0.4.3-succinct/build.rs\",\"edition\":\"2021\",\"doc\":false,\"doctest\":false,\"test\":false},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":0,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/build/p3-koala-bear-d0b302043ba8e8ca/build-script-build\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#zeroize_derive@1.5.0\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/zeroize_derive-1.5.0/Cargo.toml\",\"target\":{\"kind\":[\"proc-macro\"],\"crate_types\":[\"proc-macro\"],\"name\":\"zeroize_derive\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/zeroize_derive-1.5.0/src/lib.rs\",\"edition\":\"2024\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":0,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libzeroize_derive-8cf4cd5f00f46b02.dylib\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#futures-macro@0.3.34\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/futures-macro-0.3.34/Cargo.toml\",\"target\":{\"kind\":[\"proc-macro\"],\"crate_types\":[\"proc-macro\"],\"name\":\"futures_macro\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/futures-macro-0.3.34/src/lib.rs\",\"edition\":\"2018\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":0,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libfutures_macro-183eaca6059eabc9.dylib\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#derive-where@1.7.0\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/derive-where-1.7.0/Cargo.toml\",\"target\":{\"kind\":[\"proc-macro\"],\"crate_types\":[\"proc-macro\"],\"name\":\"derive_where\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/derive-where-1.7.0/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":0,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"serde\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libderive_where-8a92290c42a01459.dylib\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#cpufeatures@0.2.17\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/cpufeatures-0.2.17/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"cpufeatures\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/cpufeatures-0.2.17/src/lib.rs\",\"edition\":\"2018\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libcpufeatures-e45d777f351d899c.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libcpufeatures-e45d777f351d899c.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#slab@0.4.12\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/slab-0.4.12/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"slab\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/slab-0.4.12/src/lib.rs\",\"edition\":\"2018\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"std\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libslab-f84ccea408b4a9f3.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libslab-f84ccea408b4a9f3.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#futures-io@0.3.34\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/futures-io-0.3.34/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"futures_io\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/futures-io-0.3.34/src/lib.rs\",\"edition\":\"2018\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"std\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libfutures_io-fbc582ad4645f673.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libfutures_io-fbc582ad4645f673.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#futures-task@0.3.34\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/futures-task-0.3.34/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"futures_task\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/futures-task-0.3.34/src/lib.rs\",\"edition\":\"2018\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"alloc\",\"std\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libfutures_task-f65ca05fc4490a26.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libfutures_task-f65ca05fc4490a26.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#p3-poseidon2@0.4.3-succinct\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/p3-poseidon2-0.4.3-succinct/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"p3_poseidon2\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/p3-poseidon2-0.4.3-succinct/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libp3_poseidon2-523c8fb136313637.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libp3_poseidon2-523c8fb136313637.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#log@0.4.35\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/log-0.4.35/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"log\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/log-0.4.35/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"alloc\",\"std\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/liblog-c71da6d452145022.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/liblog-c71da6d452145022.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"build-script-executed\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#p3-koala-bear@0.4.3-succinct\",\"linked_libs\":[],\"linked_paths\":[],\"cfgs\":[\"rustc_version_1_89_or_later\"],\"env\":[],\"out_dir\":\"<CARGO_TARGET_CACHE>/debug/build/p3-koala-bear-2816d559d490fbac/out\"}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#zeroize@1.9.2\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/zeroize-1.9.2/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"zeroize\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/zeroize-1.9.2/src/lib.rs\",\"edition\":\"2024\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"alloc\",\"default\",\"zeroize_derive\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libzeroize-ce2ca1ee9b57befd.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libzeroize-ce2ca1ee9b57befd.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"build-script-executed\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#p3-baby-bear@0.4.3-succinct\",\"linked_libs\":[],\"linked_paths\":[],\"cfgs\":[\"rustc_version_1_89_or_later\"],\"env\":[],\"out_dir\":\"<CARGO_TARGET_CACHE>/debug/build/p3-baby-bear-5fdd729f7bba4f2a/out\"}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#slop-tensor@6.10.0\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/slop-tensor-6.10.0/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"slop_tensor\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/slop-tensor-6.10.0/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libslop_tensor-321a6fc5d38af9a8.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libslop_tensor-321a6fc5d38af9a8.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#futures-util@0.3.34\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/futures-util-0.3.34/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"futures_util\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/futures-util-0.3.34/src/lib.rs\",\"edition\":\"2018\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"alloc\",\"async-await\",\"async-await-macro\",\"channel\",\"futures-channel\",\"futures-io\",\"futures-macro\",\"futures-sink\",\"io\",\"memchr\",\"sink\",\"slab\",\"std\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libfutures_util-4097beef27a26cee.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libfutures_util-4097beef27a26cee.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#digest@0.10.7\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/digest-0.10.7/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"digest\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/digest-0.10.7/src/lib.rs\",\"edition\":\"2018\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"alloc\",\"block-buffer\",\"core-api\",\"default\",\"std\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libdigest-3ebcfeda9a1a7c90.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libdigest-3ebcfeda9a1a7c90.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#ff@0.13.1\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/ff-0.13.1/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"ff\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/ff-0.13.1/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"alloc\",\"bits\",\"bitvec\",\"byteorder\",\"default\",\"derive\",\"derive_bits\",\"ff_derive\",\"std\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libff-e4aa289cc741886e.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libff-e4aa289cc741886e.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#matchers@0.2.0\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/matchers-0.2.0/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"matchers\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/matchers-0.2.0/src/lib.rs\",\"edition\":\"2018\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libmatchers-17bee3759b9774c1.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libmatchers-17bee3759b9774c1.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#slop-poseidon2@6.10.0\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/slop-poseidon2-6.10.0/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"slop_poseidon2\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/slop-poseidon2-6.10.0/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libslop_poseidon2-d3fe62e7529adf93.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libslop_poseidon2-d3fe62e7529adf93.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#tracing-log@0.2.0\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/tracing-log-0.2.0/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"tracing_log\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/tracing-log-0.2.0/src/lib.rs\",\"edition\":\"2018\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"log-tracer\",\"std\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libtracing_log-331bd2418e66dae3.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libtracing_log-331bd2418e66dae3.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#sharded-slab@0.1.7\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/sharded-slab-0.1.7/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"sharded_slab\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/sharded-slab-0.1.7/src/lib.rs\",\"edition\":\"2018\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libsharded_slab-a9c4cb5fd64fa075.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libsharded_slab-a9c4cb5fd64fa075.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#smallvec@1.16.6\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/smallvec-1.16.6/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"smallvec\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/smallvec-1.16.6/src/lib.rs\",\"edition\":\"2018\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"const_generics\",\"const_new\",\"serde\",\"union\",\"write\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libsmallvec-ffa56ef465f13915.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libsmallvec-ffa56ef465f13915.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#thread_local@1.1.10\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/thread_local-1.1.10/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"thread_local\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/thread_local-1.1.10/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libthread_local-8776ae3b83ad616f.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libthread_local-8776ae3b83ad616f.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#nu-ansi-term@0.50.3\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/nu-ansi-term-0.50.3/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"nu_ansi_term\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/nu-ansi-term-0.50.3/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"default\",\"std\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libnu_ansi_term-a3713aee01eba823.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libnu_ansi_term-a3713aee01eba823.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#p3-baby-bear@0.4.3-succinct\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/p3-baby-bear-0.4.3-succinct/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"p3_baby_bear\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/p3-baby-bear-0.4.3-succinct/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libp3_baby_bear-bf5347388fc109f6.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libp3_baby_bear-bf5347388fc109f6.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#futures-executor@0.3.34\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/futures-executor-0.3.34/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"futures_executor\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/futures-executor-0.3.34/src/lib.rs\",\"edition\":\"2018\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"std\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libfutures_executor-7894155d93413215.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libfutures_executor-7894155d93413215.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#p3-koala-bear@0.4.3-succinct\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/p3-koala-bear-0.4.3-succinct/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"p3_koala_bear\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/p3-koala-bear-0.4.3-succinct/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libp3_koala_bear-59b51bb7cce5e486.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libp3_koala_bear-59b51bb7cce5e486.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#p3-bn254-fr@0.4.3-succinct\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/p3-bn254-fr-0.4.3-succinct/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"p3_bn254_fr\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/p3-bn254-fr-0.4.3-succinct/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libp3_bn254_fr-c3d8ac2136a908e7.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libp3_bn254_fr-c3d8ac2136a908e7.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#tracing-subscriber@0.3.23\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/tracing-subscriber-0.3.23/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"tracing_subscriber\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/tracing-subscriber-0.3.23/src/lib.rs\",\"edition\":\"2018\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"alloc\",\"ansi\",\"default\",\"env-filter\",\"fmt\",\"matchers\",\"nu-ansi-term\",\"once_cell\",\"registry\",\"sharded-slab\",\"smallvec\",\"std\",\"thread_local\",\"tracing\",\"tracing-log\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libtracing_subscriber-e72d1601a842660e.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libtracing_subscriber-e72d1601a842660e.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#slop-commit@6.10.0\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/slop-commit-6.10.0/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"slop_commit\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/slop-commit-6.10.0/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libslop_commit-b105a4dabda35f80.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libslop_commit-b105a4dabda35f80.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#pin-project-internal@1.1.13\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/pin-project-internal-1.1.13/Cargo.toml\",\"target\":{\"kind\":[\"proc-macro\"],\"crate_types\":[\"proc-macro\"],\"name\":\"pin_project_internal\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/pin-project-internal-1.1.13/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":0,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libpin_project_internal-05c6f8a9e3ccd570.dylib\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#crossbeam-channel@0.5.17\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/crossbeam-channel-0.5.17/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"crossbeam_channel\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/crossbeam-channel-0.5.17/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"std\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libcrossbeam_channel-3280e25dcb8bbbca.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libcrossbeam_channel-3280e25dcb8bbbca.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#crossbeam-queue@0.3.14\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/crossbeam-queue-0.3.14/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"crossbeam_queue\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/crossbeam-queue-0.3.14/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"alloc\",\"std\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libcrossbeam_queue-c3d90a51f0c3741c.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libcrossbeam_queue-c3d90a51f0c3741c.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#ansi_term@0.12.1\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/ansi_term-0.12.1/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"ansi_term\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/ansi_term-0.12.1/src/lib.rs\",\"edition\":\"2015\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libansi_term-10dfafa8dd61b2e6.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libansi_term-10dfafa8dd61b2e6.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#slop-koala-bear@6.10.0\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/slop-koala-bear-6.10.0/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"slop_koala_bear\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/slop-koala-bear-6.10.0/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libslop_koala_bear-604994cd52a4505b.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libslop_koala_bear-604994cd52a4505b.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#slop-bn254@6.10.0\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/slop-bn254-6.10.0/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"slop_bn254\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/slop-bn254-6.10.0/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libslop_bn254-cb72dcd41fe5a7ad.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libslop_bn254-cb72dcd41fe5a7ad.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#futures@0.3.34\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/futures-0.3.34/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"futures\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/futures-0.3.34/src/lib.rs\",\"edition\":\"2018\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"alloc\",\"async-await\",\"default\",\"executor\",\"futures-executor\",\"std\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libfutures-af1241a2a98ce199.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libfutures-af1241a2a98ce199.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#slop-baby-bear@6.10.0\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/slop-baby-bear-6.10.0/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"slop_baby_bear\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/slop-baby-bear-6.10.0/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libslop_baby_bear-b93a76231748012d.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libslop_baby_bear-b93a76231748012d.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#pin-project@1.1.13\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/pin-project-1.1.13/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"pin_project\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/pin-project-1.1.13/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libpin_project-39540ba0ba5c3dd9.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libpin_project-39540ba0ba5c3dd9.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#tracing-forest@0.1.6\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/tracing-forest-0.1.6/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"tracing_forest\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/tracing-forest-0.1.6/src/lib.rs\",\"edition\":\"2018\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"ansi\",\"ansi_term\",\"default\",\"smallvec\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libtracing_forest-be1b0243e23adc17.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libtracing_forest-be1b0243e23adc17.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#crossbeam@0.8.5\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/crossbeam-0.8.5/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"crossbeam\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/crossbeam-0.8.5/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"alloc\",\"crossbeam-channel\",\"crossbeam-deque\",\"crossbeam-epoch\",\"crossbeam-queue\",\"default\",\"std\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libcrossbeam-39203de4f5c956c5.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libcrossbeam-39203de4f5c956c5.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#sha2@0.10.9\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/sha2-0.10.9/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"sha2\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/sha2-0.10.9/src/lib.rs\",\"edition\":\"2018\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"default\",\"std\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libsha2-13e3d0bd843ddf6b.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libsha2-13e3d0bd843ddf6b.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#hybrid-array@0.4.15\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/hybrid-array-0.4.15/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"hybrid_array\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/hybrid-array-0.4.15/src/lib.rs\",\"edition\":\"2024\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libhybrid_array-0e5e798f6f65d1f9.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libhybrid_array-0e5e798f6f65d1f9.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#tokio@1.54.1\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.54.1/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"tokio\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.54.1/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"rt\",\"sync\",\"time\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libtokio-909f6efd95c0c330.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libtokio-909f6efd95c0c330.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#num_cpus@1.17.0\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/num_cpus-1.17.0/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"num_cpus\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/num_cpus-1.17.0/src/lib.rs\",\"edition\":\"2015\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libnum_cpus-f1ad9a09eb1a1447.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libnum_cpus-f1ad9a09eb1a1447.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#p3-merkle-tree@0.4.3-succinct\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/p3-merkle-tree-0.4.3-succinct/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"p3_merkle_tree\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/p3-merkle-tree-0.4.3-succinct/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libp3_merkle_tree-7d833863e06bb3d8.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libp3_merkle_tree-7d833863e06bb3d8.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#p3-interpolation@0.4.3-succinct\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/p3-interpolation-0.4.3-succinct/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"p3_interpolation\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/p3-interpolation-0.4.3-succinct/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libp3_interpolation-d8c3e743810c42a1.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libp3_interpolation-d8c3e743810c42a1.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#slop-primitives@6.10.0\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/slop-primitives-6.10.0/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"slop_primitives\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/slop-primitives-6.10.0/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libslop_primitives-35da6b57de8a4e6d.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libslop_primitives-35da6b57de8a4e6d.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#slop-futures@6.10.0\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/slop-futures-6.10.0/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"slop_futures\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/slop-futures-6.10.0/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libslop_futures-ca6f6cba7b4e7601.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libslop_futures-ca6f6cba7b4e7601.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#slop-multilinear@6.10.0\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/slop-multilinear-6.10.0/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"slop_multilinear\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/slop-multilinear-6.10.0/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libslop_multilinear-4bc5fc62a12dec03.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libslop_multilinear-4bc5fc62a12dec03.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#slop-utils@6.10.0\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/slop-utils-6.10.0/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"slop_utils\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/slop-utils-6.10.0/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libslop_utils-a632c2e14da45d15.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libslop_utils-a632c2e14da45d15.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#cmov@0.5.4\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/cmov-0.5.4/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"cmov\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/cmov-0.5.4/src/lib.rs\",\"edition\":\"2024\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libcmov-0d4b13307c0180c0.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libcmov-0d4b13307c0180c0.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#block-buffer@0.12.1\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/block-buffer-0.12.1/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"block_buffer\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/block-buffer-0.12.1/src/lib.rs\",\"edition\":\"2024\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"zeroize\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libblock_buffer-b7ce76cfcede19d1.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libblock_buffer-b7ce76cfcede19d1.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#p3-fri@0.4.3-succinct\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/p3-fri-0.4.3-succinct/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"p3_fri\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/p3-fri-0.4.3-succinct/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libp3_fri-4d6c90eb5682c08d.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libp3_fri-4d6c90eb5682c08d.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#crypto-common@0.2.2\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/crypto-common-0.2.2/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"crypto_common\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/crypto-common-0.2.2/src/lib.rs\",\"edition\":\"2024\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libcrypto_common-4d648ee8bfced092.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libcrypto_common-4d648ee8bfced092.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#bytemuck_derive@1.12.1\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/bytemuck_derive-1.12.1/Cargo.toml\",\"target\":{\"kind\":[\"proc-macro\"],\"crate_types\":[\"proc-macro\"],\"name\":\"bytemuck_derive\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/bytemuck_derive-1.12.1/src/lib.rs\",\"edition\":\"2018\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":0,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libbytemuck_derive-a638b24c6257cf2f.dylib\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#const-oid@0.10.3\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/const-oid-0.10.3/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"const_oid\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/const-oid-0.10.3/src/lib.rs\",\"edition\":\"2024\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libconst_oid-159d5a2132f99b39.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libconst_oid-159d5a2132f99b39.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#find-msvc-tools@0.1.15\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/find-msvc-tools-0.1.15/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"find_msvc_tools\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/find-msvc-tools-0.1.15/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":0,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libfind_msvc_tools-12a808f9bd907d9e.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libfind_msvc_tools-12a808f9bd907d9e.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#ctutils@0.4.8\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/ctutils-0.4.8/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"ctutils\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/ctutils-0.4.8/src/lib.rs\",\"edition\":\"2024\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libctutils-eada94e2b7a25edf.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libctutils-eada94e2b7a25edf.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#slop-merkle-tree@6.10.0\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/slop-merkle-tree-6.10.0/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"slop_merkle_tree\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/slop-merkle-tree-6.10.0/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libslop_merkle_tree-e52732916346121c.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libslop_merkle_tree-e52732916346121c.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#shlex@2.0.1\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/shlex-2.0.1/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"shlex\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/shlex-2.0.1/src/lib.rs\",\"edition\":\"2018\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":0,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"default\",\"std\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libshlex-f9994ad8dc0f0a1d.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libshlex-f9994ad8dc0f0a1d.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#bytemuck@1.25.2\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/bytemuck-1.25.2/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"bytemuck\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/bytemuck-1.25.2/src/lib.rs\",\"edition\":\"2018\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"bytemuck_derive\",\"derive\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libbytemuck-1fefc6fbe2203689.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libbytemuck-1fefc6fbe2203689.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#slop-fri@6.10.0\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/slop-fri-6.10.0/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"slop_fri\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/slop-fri-6.10.0/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libslop_fri-ec51ae8dc5683970.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libslop_fri-ec51ae8dc5683970.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#slop-dft@6.10.0\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/slop-dft-6.10.0/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"slop_dft\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/slop-dft-6.10.0/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libslop_dft-59c6a0964da38ae8.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libslop_dft-59c6a0964da38ae8.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#ahash@0.8.12\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/ahash-0.8.12/Cargo.toml\",\"target\":{\"kind\":[\"custom-build\"],\"crate_types\":[\"bin\"],\"name\":\"build-script-build\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/ahash-0.8.12/build.rs\",\"edition\":\"2018\",\"doc\":false,\"doctest\":false,\"test\":false},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":0,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/build/ahash-b58ed7985fa25d96/build-script-build\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#keccak@0.1.6\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/keccak-0.1.6/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"keccak\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/keccak-0.1.6/src/lib.rs\",\"edition\":\"2018\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libkeccak-12c4e1b8c443b296.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libkeccak-12c4e1b8c443b296.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#p3-air@0.4.3-succinct\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/p3-air-0.4.3-succinct/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"p3_air\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/p3-air-0.4.3-succinct/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libp3_air-14d0ffe3a708caca.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libp3_air-14d0ffe3a708caca.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#cpufeatures@0.3.1\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/cpufeatures-0.3.1/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"cpufeatures\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/cpufeatures-0.3.1/src/lib.rs\",\"edition\":\"2024\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libcpufeatures-6c39ed088a8ec3e5.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libcpufeatures-6c39ed088a8ec3e5.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#slop-basefold@6.10.0\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/slop-basefold-6.10.0/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"slop_basefold\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/slop-basefold-6.10.0/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libslop_basefold-5c2986c423c2289b.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libslop_basefold-5c2986c423c2289b.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#cc@1.11.3\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/cc-1.11.3/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"cc\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/cc-1.11.3/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":0,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libcc-b014e9db19f1a9a0.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libcc-b014e9db19f1a9a0.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#digest@0.11.3\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/digest-0.11.3/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"digest\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/digest-0.11.3/src/lib.rs\",\"edition\":\"2024\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"alloc\",\"block-api\",\"default\",\"mac\",\"oid\",\"zeroize\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libdigest-d10408145cf6f813.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libdigest-d10408145cf6f813.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"build-script-executed\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#ahash@0.8.12\",\"linked_libs\":[],\"linked_paths\":[],\"cfgs\":[\"folded_multiply\"],\"env\":[],\"out_dir\":\"<CARGO_TARGET_CACHE>/debug/build/ahash-d5d2748bcf948acb/out\"}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#sha3@0.10.9\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/sha3-0.10.9/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"sha3\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/sha3-0.10.9/src/lib.rs\",\"edition\":\"2018\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"zeroize\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libsha3-cdd7b9a2f6065750.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libsha3-cdd7b9a2f6065750.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#slop-sumcheck@6.10.0\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/slop-sumcheck-6.10.0/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"slop_sumcheck\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/slop-sumcheck-6.10.0/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libslop_sumcheck-be17a1d1338872a2.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libslop_sumcheck-be17a1d1338872a2.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#constant_time_eq@0.4.2\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/constant_time_eq-0.4.2/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"constant_time_eq\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/constant_time_eq-0.4.2/src/lib.rs\",\"edition\":\"2024\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libconstant_time_eq-543e562dd55bf52d.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libconstant_time_eq-543e562dd55bf52d.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#simd-adler32@0.3.10\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/simd-adler32-0.3.10/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"simd_adler32\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/simd-adler32-0.3.10/src/lib.rs\",\"edition\":\"2018\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libsimd_adler32-3e4ffb923bf7531c.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libsimd_adler32-3e4ffb923bf7531c.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#heck@0.5.0\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/heck-0.5.0/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"heck\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/heck-0.5.0/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":0,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libheck-8d88815e63637fb1.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libheck-8d88815e63637fb1.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#adler2@2.0.1\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/adler2-2.0.1/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"adler2\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/adler2-2.0.1/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libadler2-c49499412e382432.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libadler2-c49499412e382432.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#blake3@1.8.7\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/blake3-1.8.7/Cargo.toml\",\"target\":{\"kind\":[\"custom-build\"],\"crate_types\":[\"bin\"],\"name\":\"build-script-build\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/blake3-1.8.7/build.rs\",\"edition\":\"2024\",\"doc\":false,\"doctest\":false,\"test\":false},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":0,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/build/blake3-02dec68fa6041929/build-script-build\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#slop-basefold-prover@6.10.0\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/slop-basefold-prover-6.10.0/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"slop_basefold_prover\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/slop-basefold-prover-6.10.0/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libslop_basefold_prover-2e1973c608d47692.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libslop_basefold_prover-2e1973c608d47692.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#ahash@0.8.12\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/ahash-0.8.12/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"ahash\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/ahash-0.8.12/src/lib.rs\",\"edition\":\"2018\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libahash-c9fdc3d9524d1281.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libahash-c9fdc3d9524d1281.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#allocator-api2@0.2.21\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/allocator-api2-0.2.21/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"allocator_api2\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/allocator-api2-0.2.21/src/lib.rs\",\"edition\":\"2018\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"alloc\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/liballocator_api2-50ed25a2d1de2714.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/liballocator_api2-50ed25a2d1de2714.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#zmij@1.0.23\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/zmij-1.0.23/Cargo.toml\",\"target\":{\"kind\":[\"custom-build\"],\"crate_types\":[\"bin\"],\"name\":\"build-script-build\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/zmij-1.0.23/build.rs\",\"edition\":\"2021\",\"doc\":false,\"doctest\":false,\"test\":false},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":0,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/build/zmij-ee17e24483305832/build-script-build\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#strum_macros@0.27.2\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/strum_macros-0.27.2/Cargo.toml\",\"target\":{\"kind\":[\"proc-macro\"],\"crate_types\":[\"proc-macro\"],\"name\":\"strum_macros\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/strum_macros-0.27.2/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":0,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libstrum_macros-615f0cb9968eaf65.dylib\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#miniz_oxide@0.9.1\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/miniz_oxide-0.9.1/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"miniz_oxide\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/miniz_oxide-0.9.1/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"default\",\"simd\",\"simd-adler32\",\"with-alloc\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libminiz_oxide-7c9cea884207fd19.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libminiz_oxide-7c9cea884207fd19.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#keccak@0.2.2\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/keccak-0.2.2/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"keccak\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/keccak-0.2.2/src/lib.rs\",\"edition\":\"2024\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libkeccak-4b4565f220c90c60.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libkeccak-4b4565f220c90c60.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#safe_arch@0.7.4\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/safe_arch-0.7.4/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"safe_arch\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/safe_arch-0.7.4/src/lib.rs\",\"edition\":\"2018\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"bytemuck\",\"default\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libsafe_arch-337576d1b67696a0.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libsafe_arch-337576d1b67696a0.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#p3-uni-stark@0.4.3-succinct\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/p3-uni-stark-0.4.3-succinct/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"p3_uni_stark\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/p3-uni-stark-0.4.3-succinct/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libp3_uni_stark-11c5d9dc13464350.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libp3_uni_stark-11c5d9dc13464350.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"build-script-executed\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#blake3@1.8.7\",\"linked_libs\":[\"static=blake3_neon\"],\"linked_paths\":[\"native=<CARGO_TARGET_CACHE>/debug/build/blake3-af9d9b6149d40da3/out\"],\"cfgs\":[\"blake3_neon\"],\"env\":[],\"out_dir\":\"<CARGO_TARGET_CACHE>/debug/build/blake3-af9d9b6149d40da3/out\"}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#slop-stacked@6.10.0\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/slop-stacked-6.10.0/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"slop_stacked\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/slop-stacked-6.10.0/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libslop_stacked-008079494c9f76e5.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libslop_stacked-008079494c9f76e5.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"build-script-executed\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#zmij@1.0.23\",\"linked_libs\":[],\"linked_paths\":[],\"cfgs\":[],\"env\":[],\"out_dir\":\"<CARGO_TARGET_CACHE>/debug/build/zmij-04a6b9172e333b49/out\"}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#hashbrown@0.14.5\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/hashbrown-0.14.5/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"hashbrown\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/hashbrown-0.14.5/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"ahash\",\"allocator-api2\",\"default\",\"inline-more\",\"serde\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libhashbrown-66def668771e7c4f.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libhashbrown-66def668771e7c4f.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#bincode@1.3.3\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/bincode-1.3.3/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"bincode\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/bincode-1.3.3/src/lib.rs\",\"edition\":\"2015\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libbincode-b394f6111c2828f5.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libbincode-b394f6111c2828f5.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#deepsize_derive2@0.1.0\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/deepsize_derive2-0.1.0/Cargo.toml\",\"target\":{\"kind\":[\"proc-macro\"],\"crate_types\":[\"proc-macro\"],\"name\":\"deepsize_derive2\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/deepsize_derive2-0.1.0/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":0,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libdeepsize_derive2-18cd7566dbdacd4d.dylib\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#struct-reflection-derive@0.1.0\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/struct-reflection-derive-0.1.0/Cargo.toml\",\"target\":{\"kind\":[\"proc-macro\"],\"crate_types\":[\"proc-macro\"],\"name\":\"struct_reflection_derive\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/struct-reflection-derive-0.1.0/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":0,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libstruct_reflection_derive-857665f54d5dc59a.dylib\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#hex@0.4.3\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/hex-0.4.3/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"hex\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/hex-0.4.3/src/lib.rs\",\"edition\":\"2018\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"alloc\",\"default\",\"std\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libhex-a36e081a1c27dff6.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libhex-a36e081a1c27dff6.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#serde_json@1.0.154\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/serde_json-1.0.154/Cargo.toml\",\"target\":{\"kind\":[\"custom-build\"],\"crate_types\":[\"bin\"],\"name\":\"build-script-build\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/serde_json-1.0.154/build.rs\",\"edition\":\"2021\",\"doc\":false,\"doctest\":false,\"test\":false},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":0,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"default\",\"std\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/build/serde_json-19f32700db63d7fa/build-script-build\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#range-set-blaze@0.1.16\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/range-set-blaze-0.1.16/Cargo.toml\",\"target\":{\"kind\":[\"custom-build\"],\"crate_types\":[\"bin\"],\"name\":\"build-script-build\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/range-set-blaze-0.1.16/build.rs\",\"edition\":\"2021\",\"doc\":false,\"doctest\":false,\"test\":false},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":0,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"default\",\"itertools\",\"num-integer\",\"num-traits\",\"std\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/build/range-set-blaze-b384bf0ac013612a/build-script-build\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#blake3@1.8.7\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/blake3-1.8.7/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"blake3\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/blake3-1.8.7/src/lib.rs\",\"edition\":\"2024\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libblake3-ebfcd58377f616e8.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libblake3-ebfcd58377f616e8.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#slop-jagged@6.10.0\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/slop-jagged-6.10.0/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"slop_jagged\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/slop-jagged-6.10.0/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libslop_jagged-b1d3f4e001e927ed.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libslop_jagged-b1d3f4e001e927ed.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#elf@0.7.4\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/elf-0.7.4/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"elf\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/elf-0.7.4/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"default\",\"std\",\"to_str\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libelf-afdb1bfa1c8e1559.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libelf-afdb1bfa1c8e1559.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#gimli@0.34.0\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/gimli-0.34.0/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"gimli\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/gimli-0.34.0/src/lib.rs\",\"edition\":\"2024\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"read\",\"read-core\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libgimli-5d056a89957a0a00.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libgimli-5d056a89957a0a00.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#rand_core@0.9.5\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/rand_core-0.9.5/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"rand_core\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/rand_core-0.9.5/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/librand_core-70fda16213081e84.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/librand_core-70fda16213081e84.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#bs58@0.5.1\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/bs58-0.5.1/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"bs58\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/bs58-0.5.1/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":0,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"alloc\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libbs58-e86815ae1aaccced.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libbs58-e86815ae1aaccced.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#deepsize2@0.1.0\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/deepsize2-0.1.0/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"deepsize2\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/deepsize2-0.1.0/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"default\",\"derive\",\"hashbrown\",\"std\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libdeepsize2-770138067400a59c.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libdeepsize2-770138067400a59c.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"build-script-executed\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#serde_json@1.0.154\",\"linked_libs\":[],\"linked_paths\":[],\"cfgs\":[\"fast_arithmetic=\\\"64\\\"\"],\"env\":[],\"out_dir\":\"<CARGO_TARGET_CACHE>/debug/build/serde_json-fd138b2fa1381de6/out\"}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#zmij@1.0.23\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/zmij-1.0.23/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"zmij\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/zmij-1.0.23/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libzmij-93188a36ad03fe0b.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libzmij-93188a36ad03fe0b.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"build-script-executed\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#range-set-blaze@0.1.16\",\"linked_libs\":[],\"linked_paths\":[],\"cfgs\":[],\"env\":[],\"out_dir\":\"<CARGO_TARGET_CACHE>/debug/build/range-set-blaze-eaa15f1603d4fc84/out\"}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#addr2line@0.27.1\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/addr2line-0.27.1/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"addr2line\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/addr2line-0.27.1/src/lib.rs\",\"edition\":\"2018\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libaddr2line-a2b18fe566787464.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libaddr2line-a2b18fe566787464.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#solana-sdk-macro@3.0.1\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/solana-sdk-macro-3.0.1/Cargo.toml\",\"target\":{\"kind\":[\"proc-macro\"],\"crate_types\":[\"proc-macro\"],\"name\":\"solana_sdk_macro\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/solana-sdk-macro-3.0.1/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":0,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libsolana_sdk_macro-74cbea6c0f792f4d.dylib\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#sp1-primitives@6.10.0\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/sp1-primitives-6.10.0/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"sp1_primitives\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/sp1-primitives-6.10.0/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libsp1_primitives-ffab397b48e686e9.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libsp1_primitives-ffab397b48e686e9.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#rand_xoshiro@0.7.0\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/rand_xoshiro-0.7.0/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"rand_xoshiro\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/rand_xoshiro-0.7.0/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/librand_xoshiro-253318bbac91069a.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/librand_xoshiro-253318bbac91069a.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#slop-whir@6.10.0\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/slop-whir-6.10.0/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"slop_whir\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/slop-whir-6.10.0/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libslop_whir-21184112dcddd828.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libslop_whir-21184112dcddd828.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#struct-reflection@0.1.0\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/struct-reflection-0.1.0/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"struct_reflection\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/struct-reflection-0.1.0/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libstruct_reflection-6f2e4f6c07d2f494.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libstruct_reflection-6f2e4f6c07d2f494.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#sha3@0.11.0\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/sha3-0.11.0/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"sha3\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/sha3-0.11.0/src/lib.rs\",\"edition\":\"2024\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"alloc\",\"default\",\"oid\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libsha3-2d5c587caa014d1c.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libsha3-2d5c587caa014d1c.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#strum@0.27.2\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/strum-0.27.2/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"strum\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/strum-0.27.2/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"default\",\"derive\",\"std\",\"strum_macros\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libstrum-98026395cdf4917e.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libstrum-98026395cdf4917e.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#wide@0.7.33\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/wide-0.7.33/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"wide\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/wide-0.7.33/src/lib.rs\",\"edition\":\"2018\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"default\",\"std\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libwide-6650d8d23adb22be.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libwide-6650d8d23adb22be.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#slop-uni-stark@6.10.0\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/slop-uni-stark-6.10.0/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"slop_uni_stark\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/slop-uni-stark-6.10.0/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libslop_uni_stark-8852d8231fd0b962.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libslop_uni_stark-8852d8231fd0b962.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"path+file://<REVIEW_ROOT>/source/third_party/fips204#0.4.6\",\"manifest_path\":\"<REVIEW_ROOT>/source/third_party/fips204/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"fips204\",\"src_path\":\"<REVIEW_ROOT>/source/third_party/fips204/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"default\",\"default-rng\",\"ml-dsa-44\",\"ml-dsa-65\",\"ml-dsa-87\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libfips204-dec831a885669eed.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libfips204-dec831a885669eed.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"path+file://<REVIEW_ROOT>/source/third_party/fips205#0.5.0\",\"manifest_path\":\"<REVIEW_ROOT>/source/third_party/fips205/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"fips205\",\"src_path\":\"<REVIEW_ROOT>/source/third_party/fips205/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"default-rng\",\"slh-dsa-sha2-256s\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libfips205-58fa95c993c950ab.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libfips205-58fa95c993c950ab.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#slop-air@6.10.0\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/slop-air-6.10.0/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"slop_air\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/slop-air-6.10.0/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libslop_air-b16a467de7d06d20.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libslop_air-b16a467de7d06d20.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#sp1-derive@6.10.0\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/sp1-derive-6.10.0/Cargo.toml\",\"target\":{\"kind\":[\"proc-macro\"],\"crate_types\":[\"proc-macro\"],\"name\":\"sp1_derive\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/sp1-derive-6.10.0/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":0,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libsp1_derive-956a5a74d4b436b2.dylib\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#rayon-scan@0.1.1\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/rayon-scan-0.1.1/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"rayon_scan\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/rayon-scan-0.1.1/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"default\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/librayon_scan-81e96aadceb8cc16.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/librayon_scan-81e96aadceb8cc16.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#object@0.40.0\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/object-0.40.0/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"object\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/object-0.40.0/src/lib.rs\",\"edition\":\"2024\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"archive\",\"coff\",\"elf\",\"macho\",\"pe\",\"read_core\",\"unaligned\",\"xcoff\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libobject-6348341862e73ca0.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libobject-6348341862e73ca0.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#equivalent@1.0.3\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/equivalent-1.0.3/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"equivalent\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/equivalent-1.0.3/src/lib.rs\",\"edition\":\"2015\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libequivalent-33eaab76ede6daa8.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libequivalent-33eaab76ede6daa8.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#itoa@1.0.19\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/itoa-1.0.19/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"itoa\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/itoa-1.0.19/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libitoa-0ddb477db11b4eb3.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libitoa-0ddb477db11b4eb3.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#imbl-sized-chunks@0.2.0\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/imbl-sized-chunks-0.2.0/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"imbl_sized_chunks\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/imbl-sized-chunks-0.2.0/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"default\",\"std\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libimbl_sized_chunks-5725d9c993a70965.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libimbl_sized_chunks-5725d9c993a70965.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#rustc-demangle@0.1.28\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/rustc-demangle-0.1.28/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"rustc_demangle\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/rustc-demangle-0.1.28/src/lib.rs\",\"edition\":\"2015\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/librustc_demangle-a6ed3448600ddd5b.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/librustc_demangle-a6ed3448600ddd5b.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#half@1.8.3\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/half-1.8.3/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"half\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/half-1.8.3/src/lib.rs\",\"edition\":\"2018\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libhalf-4ef50199716aaa59.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libhalf-4ef50199716aaa59.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#gen_ops@0.4.0\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/gen_ops-0.4.0/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"gen_ops\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/gen_ops-0.4.0/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libgen_ops-92eed0d5a53e674b.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libgen_ops-92eed0d5a53e674b.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#crunchy@0.2.4\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/crunchy-0.2.4/Cargo.toml\",\"target\":{\"kind\":[\"custom-build\"],\"crate_types\":[\"bin\"],\"name\":\"build-script-build\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/crunchy-0.2.4/build.rs\",\"edition\":\"2021\",\"doc\":false,\"doctest\":false,\"test\":false},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":0,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"default\",\"limit_128\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/build/crunchy-af79c3f6843a3e6c/build-script-build\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#arrayref@0.3.9\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/arrayref-0.3.9/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"arrayref\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/arrayref-0.3.9/src/lib.rs\",\"edition\":\"2015\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libarrayref-5145b6021e7ee6fc.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libarrayref-5145b6021e7ee6fc.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#archery@1.2.3\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/archery-1.2.3/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"archery\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/archery-1.2.3/src/lib.rs\",\"edition\":\"2024\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libarchery-fabac33404ee2c55.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libarchery-fabac33404ee2c55.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#thousands@0.2.0\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/thousands-0.2.0/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"thousands\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/thousands-0.2.0/src/lib.rs\",\"edition\":\"2015\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libthousands-59e33c9a227985a9.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libthousands-59e33c9a227985a9.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#backtrace@0.3.77\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/backtrace-0.3.77/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"backtrace\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/backtrace-0.3.77/src/lib.rs\",\"edition\":\"2024\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"default\",\"serde\",\"std\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libbacktrace-88820f2fb099dd58.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libbacktrace-88820f2fb099dd58.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"path+file://<REVIEW_ROOT>/source/crates/crypto_provider#postfiat-crypto-provider@0.1.0\",\"manifest_path\":\"<REVIEW_ROOT>/source/crates/crypto_provider/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"postfiat_crypto_provider\",\"src_path\":\"<REVIEW_ROOT>/source/crates/crypto_provider/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"new-devnet-accounts\",\"slh-sha2\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libpostfiat_crypto_provider-999bd2088ff867cc.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libpostfiat_crypto_provider-999bd2088ff867cc.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#serde_json@1.0.154\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/serde_json-1.0.154/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"serde_json\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/serde_json-1.0.154/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"default\",\"std\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libserde_json-7842956103c06b5d.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libserde_json-7842956103c06b5d.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#solana-epoch-schedule@3.4.0\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/solana-epoch-schedule-3.4.0/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"solana_epoch_schedule\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/solana-epoch-schedule-3.4.0/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libsolana_epoch_schedule-a15640fd5b61724b.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libsolana_epoch_schedule-a15640fd5b61724b.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"build-script-executed\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#crunchy@0.2.4\",\"linked_libs\":[],\"linked_paths\":[],\"cfgs\":[],\"env\":[[\"CRUNCHY_LIB_SUFFIX\",\"/lib.rs\"]],\"out_dir\":\"<CARGO_TARGET_CACHE>/debug/build/crunchy-9985b45f7bf6850c/out\"}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#range-set-blaze@0.1.16\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/range-set-blaze-0.1.16/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"range_set_blaze\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/range-set-blaze-0.1.16/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"default\",\"itertools\",\"num-integer\",\"num-traits\",\"std\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/librange_set_blaze-bb60a142d4de60b1.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/librange_set_blaze-bb60a142d4de60b1.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#imbl@7.0.2\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/imbl-7.0.2/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"imbl\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/imbl-7.0.2/src/lib.rs\",\"edition\":\"2018\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libimbl-9a04fb17ffc64896.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libimbl-9a04fb17ffc64896.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#serde_cbor@0.11.2\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/serde_cbor-0.11.2/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"serde_cbor\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/serde_cbor-0.11.2/src/lib.rs\",\"edition\":\"2018\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"default\",\"std\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libserde_cbor-0ea141f650a5f24e.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libserde_cbor-0ea141f650a5f24e.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#sp1-hypercube@6.10.0\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/sp1-hypercube-6.10.0/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"sp1_hypercube\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/sp1-hypercube-6.10.0/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libsp1_hypercube-a26ea2b66e529787.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libsp1_hypercube-a26ea2b66e529787.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#slop-maybe-rayon@6.10.0\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/slop-maybe-rayon-6.10.0/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"slop_maybe_rayon\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/slop-maybe-rayon-6.10.0/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libslop_maybe_rayon-0f4ca869c12bf660.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libslop_maybe_rayon-0f4ca869c12bf660.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#thiserror@2.0.21\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/thiserror-2.0.21/Cargo.toml\",\"target\":{\"kind\":[\"custom-build\"],\"crate_types\":[\"bin\"],\"name\":\"build-script-build\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/thiserror-2.0.21/build.rs\",\"edition\":\"2021\",\"doc\":false,\"doctest\":false,\"test\":false},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":0,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/build/thiserror-54e7850beae6ceae/build-script-build\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#static_assertions@1.1.0\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/static_assertions-1.1.0/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"static_assertions\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/static_assertions-1.1.0/src/lib.rs\",\"edition\":\"2015\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libstatic_assertions-5bf839194a2cc470.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libstatic_assertions-5bf839194a2cc470.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#base64@0.22.1\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/base64-0.22.1/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"base64\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/base64-0.22.1/src/lib.rs\",\"edition\":\"2018\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"alloc\",\"default\",\"std\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libbase64-f87e431b22978310.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libbase64-f87e431b22978310.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#curve25519-dalek@4.1.3\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/curve25519-dalek-4.1.3/Cargo.toml\",\"target\":{\"kind\":[\"custom-build\"],\"crate_types\":[\"bin\"],\"name\":\"build-script-build\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/curve25519-dalek-4.1.3/build.rs\",\"edition\":\"2021\",\"doc\":false,\"doctest\":false,\"test\":false},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":0,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/build/curve25519-dalek-2b743c3b5df26772/build-script-build\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#crunchy@0.2.4\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/crunchy-0.2.4/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"crunchy\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/crunchy-0.2.4/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"default\",\"limit_128\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libcrunchy-4a5cb4c996905006.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libcrunchy-4a5cb4c996905006.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#sp1-recursion-executor@6.10.0\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/sp1-recursion-executor-6.10.0/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"sp1_recursion_executor\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/sp1-recursion-executor-6.10.0/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"program_validation\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libsp1_recursion_executor-1c11c00444fd86aa.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libsp1_recursion_executor-1c11c00444fd86aa.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"build-script-executed\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#thiserror@2.0.21\",\"linked_libs\":[],\"linked_paths\":[],\"cfgs\":[],\"env\":[],\"out_dir\":\"<CARGO_TARGET_CACHE>/debug/build/thiserror-50efca8bd64f8490/out\"}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"path+file://<REVIEW_ROOT>/source/crates/types#postfiat-types@0.1.0\",\"manifest_path\":\"<REVIEW_ROOT>/source/crates/types/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"postfiat_types\",\"src_path\":\"<REVIEW_ROOT>/source/crates/types/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"new-devnet-accounts\",\"test-second-release\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libpostfiat_types-2ff96c31e979f86a.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libpostfiat_types-2ff96c31e979f86a.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#thiserror-impl@2.0.21\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/thiserror-impl-2.0.21/Cargo.toml\",\"target\":{\"kind\":[\"proc-macro\"],\"crate_types\":[\"proc-macro\"],\"name\":\"thiserror_impl\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/thiserror-impl-2.0.21/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":0,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libthiserror_impl-ec14326a796d5a13.dylib\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#rustc-hex@2.1.0\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/rustc-hex-2.1.0/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"rustc_hex\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/rustc-hex-2.1.0/src/lib.rs\",\"edition\":\"2018\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/librustc_hex-b8a3ce4a95aa2b88.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/librustc_hex-b8a3ce4a95aa2b88.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#crc32fast@1.5.5\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/crc32fast-1.5.5/Cargo.toml\",\"target\":{\"kind\":[\"custom-build\"],\"crate_types\":[\"bin\"],\"name\":\"build-script-build\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/crc32fast-1.5.5/build.rs\",\"edition\":\"2021\",\"doc\":false,\"doctest\":false,\"test\":false},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":0,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"std\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/build/crc32fast-45d2826c00b2345b/build-script-build\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#getrandom@0.4.3\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/getrandom-0.4.3/Cargo.toml\",\"target\":{\"kind\":[\"custom-build\"],\"crate_types\":[\"bin\"],\"name\":\"build-script-build\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/getrandom-0.4.3/build.rs\",\"edition\":\"2024\",\"doc\":false,\"doctest\":false,\"test\":false},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":0,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/build/getrandom-401c50181efe151f/build-script-build\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#rustix@1.1.6\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/rustix-1.1.6/Cargo.toml\",\"target\":{\"kind\":[\"custom-build\"],\"crate_types\":[\"bin\"],\"name\":\"build-script-build\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/rustix-1.1.6/build.rs\",\"edition\":\"2021\",\"doc\":false,\"doctest\":false,\"test\":false},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":0,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"alloc\",\"default\",\"fs\",\"std\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/build/rustix-1c9772b2f464e921/build-script-build\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"build-script-executed\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#curve25519-dalek@4.1.3\",\"linked_libs\":[],\"linked_paths\":[],\"cfgs\":[\"curve25519_dalek_bits=\\\"64\\\"\",\"curve25519_dalek_backend=\\\"serial\\\"\"],\"env\":[],\"out_dir\":\"<CARGO_TARGET_CACHE>/debug/build/curve25519-dalek-3abe5eb9eae29985/out\"}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#substrate-bn-succinct-rs@0.6.1\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/substrate-bn-succinct-rs-0.6.1/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"substrate_bn_succinct_rs\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/substrate-bn-succinct-rs-0.6.1/src/lib.rs\",\"edition\":\"2018\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"default\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libsubstrate_bn_succinct_rs-f46d40756a604017.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libsubstrate_bn_succinct_rs-f46d40756a604017.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"build-script-executed\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#crc32fast@1.5.5\",\"linked_libs\":[],\"linked_paths\":[],\"cfgs\":[\"stable_arm_crc32_intrinsics\",\"stable_vpclmulqdq\"],\"env\":[],\"out_dir\":\"<CARGO_TARGET_CACHE>/debug/build/crc32fast-afc0a8694e35c89c/out\"}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#thiserror@2.0.21\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/thiserror-2.0.21/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"thiserror\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/thiserror-2.0.21/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libthiserror-3ea37fe0963720b5.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libthiserror-3ea37fe0963720b5.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#sp1-recursion-machine@6.10.0\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/sp1-recursion-machine-6.10.0/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"sp1_recursion_machine\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/sp1-recursion-machine-6.10.0/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libsp1_recursion_machine-074312ee203c2372.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libsp1_recursion_machine-074312ee203c2372.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"build-script-executed\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#getrandom@0.4.3\",\"linked_libs\":[],\"linked_paths\":[],\"cfgs\":[],\"env\":[],\"out_dir\":\"<CARGO_TARGET_CACHE>/debug/build/getrandom-5e488b0141de1b63/out\"}\n{\"reason\":\"build-script-executed\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#rustix@1.1.6\",\"linked_libs\":[],\"linked_paths\":[],\"cfgs\":[\"lower_upper_exp_for_non_zero\",\"rustc_diagnostics\",\"libc\",\"apple\",\"bsd\"],\"env\":[],\"out_dir\":\"<CARGO_TARGET_CACHE>/debug/build/rustix-ca1b5670b9710c22/out\"}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#errno@0.3.15\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/errno-0.3.15/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"errno\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/errno-0.3.15/src/lib.rs\",\"edition\":\"2018\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"std\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/liberrno-8b0b0d3d507e6847.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/liberrno-8b0b0d3d507e6847.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#bitflags@2.13.2\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/bitflags-2.13.2/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"bitflags\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/bitflags-2.13.2/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"std\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libbitflags-b22c84a9b31d04f4.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libbitflags-b22c84a9b31d04f4.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"path+file://<REVIEW_ROOT>/source/crates/bridge#postfiat-bridge@0.1.0\",\"manifest_path\":\"<REVIEW_ROOT>/source/crates/bridge/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"postfiat_bridge\",\"src_path\":\"<REVIEW_ROOT>/source/crates/bridge/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libpostfiat_bridge-47ff0365091000a8.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libpostfiat_bridge-47ff0365091000a8.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"path+file://<REVIEW_ROOT>/source/crates/nav_reserve_protocol#postfiat-nav-reserve-protocol@0.1.0\",\"manifest_path\":\"<REVIEW_ROOT>/source/crates/nav_reserve_protocol/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"postfiat_nav_reserve_protocol\",\"src_path\":\"<REVIEW_ROOT>/source/crates/nav_reserve_protocol/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libpostfiat_nav_reserve_protocol-bb30e57bc22f9579.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libpostfiat_nav_reserve_protocol-bb30e57bc22f9579.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#crc32fast@1.5.5\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/crc32fast-1.5.5/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"crc32fast\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/crc32fast-1.5.5/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"std\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libcrc32fast-db09e2655614bc89.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libcrc32fast-db09e2655614bc89.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#rustix@1.1.6\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/rustix-1.1.6/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"rustix\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/rustix-1.1.6/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"alloc\",\"default\",\"fs\",\"std\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/librustix-623ba747a58db143.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/librustix-623ba747a58db143.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#getrandom@0.4.3\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/getrandom-0.4.3/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"getrandom\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/getrandom-0.4.3/src/lib.rs\",\"edition\":\"2024\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libgetrandom-c1816304bdc56d50.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libgetrandom-c1816304bdc56d50.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#sp1-verifier@6.10.0\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/sp1-verifier-6.10.0/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"sp1_verifier\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/sp1-verifier-6.10.0/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"default\",\"full\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libsp1_verifier-df94f5cb4171eff6.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libsp1_verifier-df94f5cb4171eff6.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#curve25519-dalek@4.1.3\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/curve25519-dalek-4.1.3/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"curve25519_dalek\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/curve25519-dalek-4.1.3/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libcurve25519_dalek-67fd02a8ba9fa0f7.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libcurve25519_dalek-67fd02a8ba9fa0f7.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#hmac@0.13.0\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/hmac-0.13.0/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"hmac\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/hmac-0.13.0/src/lib.rs\",\"edition\":\"2024\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libhmac-84c08c18665766fb.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libhmac-84c08c18665766fb.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#fastrand@2.5.0\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/fastrand-2.5.0/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"fastrand\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/fastrand-2.5.0/src/lib.rs\",\"edition\":\"2018\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"alloc\",\"default\",\"std\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libfastrand-a71c58c804778d90.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libfastrand-a71c58c804778d90.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#sha2@0.11.3\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/sha2-0.11.3/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"sha2\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/sha2-0.11.3/src/lib.rs\",\"edition\":\"2024\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"alloc\",\"default\",\"oid\",\"zeroize\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libsha2-587fc3e8373f7216.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libsha2-587fc3e8373f7216.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#hkdf@0.13.0\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/hkdf-0.13.0/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"hkdf\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/hkdf-0.13.0/src/lib.rs\",\"edition\":\"2024\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libhkdf-e4220032ccc3203a.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libhkdf-e4220032ccc3203a.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#tempfile@3.27.0\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/tempfile-3.27.0/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"tempfile\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/tempfile-3.27.0/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"default\",\"getrandom\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libtempfile-dbb0428d4f0c19e1.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libtempfile-dbb0428d4f0c19e1.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"path+file://<REVIEW_ROOT>/source/crates/execution#postfiat-execution@0.1.0\",\"manifest_path\":\"<REVIEW_ROOT>/source/crates/execution/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"postfiat_execution\",\"src_path\":\"<REVIEW_ROOT>/source/crates/execution/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"new-devnet-accounts\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libpostfiat_execution-ecdc09ba2599f514.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libpostfiat_execution-ecdc09ba2599f514.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"registry+https://github.com/rust-lang/crates.io-index#flate2@1.1.11\",\"manifest_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/flate2-1.1.11/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"flate2\",\"src_path\":\"<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/flate2-1.1.11/src/lib.rs\",\"edition\":\"2018\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"any_impl\",\"default\",\"miniz_oxide\",\"runtime_detection\",\"rust_backend\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libflate2-8df9ea2d400a3996.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libflate2-8df9ea2d400a3996.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"path+file://<REVIEW_ROOT>/source/crates/rpc_sdk#postfiat-rpc-sdk@0.1.0\",\"manifest_path\":\"<REVIEW_ROOT>/source/crates/rpc_sdk/Cargo.toml\",\"target\":{\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"name\":\"postfiat_rpc_sdk\",\"src_path\":\"<REVIEW_ROOT>/source/crates/rpc_sdk/src/lib.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":true,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"new-devnet-accounts\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/libpostfiat_rpc_sdk-7adc41a5b63bd0c0.rlib\",\"<CARGO_TARGET_CACHE>/debug/deps/libpostfiat_rpc_sdk-7adc41a5b63bd0c0.rmeta\"],\"executable\":null,\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"path+file://<REVIEW_ROOT>/source/crates/rpc_sdk#postfiat-rpc-sdk@0.1.0\",\"manifest_path\":\"<REVIEW_ROOT>/source/crates/rpc_sdk/Cargo.toml\",\"target\":{\"kind\":[\"test\"],\"crate_types\":[\"bin\"],\"name\":\"root_accounts\",\"src_path\":\"<REVIEW_ROOT>/source/crates/rpc_sdk/tests/root_accounts.rs\",\"edition\":\"2021\",\"doc\":false,\"doctest\":false,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":true},\"features\":[\"new-devnet-accounts\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/deps/root_accounts-967210f6e1735e54\"],\"executable\":\"<CARGO_TARGET_CACHE>/debug/deps/root_accounts-967210f6e1735e54\",\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"path+file://<REVIEW_ROOT>/source/crates/rpc_sdk#postfiat-rpc-sdk@0.1.0\",\"manifest_path\":\"<REVIEW_ROOT>/source/crates/rpc_sdk/Cargo.toml\",\"target\":{\"kind\":[\"bin\"],\"crate_types\":[\"bin\"],\"name\":\"postfiat-root-account\",\"src_path\":\"<REVIEW_ROOT>/source/crates/rpc_sdk/src/bin/root_account.rs\",\"edition\":\"2021\",\"required-features\":[\"new-devnet-accounts\"],\"doc\":true,\"doctest\":false,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"new-devnet-accounts\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/postfiat-root-account\"],\"executable\":\"<CARGO_TARGET_CACHE>/debug/postfiat-root-account\",\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"path+file://<REVIEW_ROOT>/source/crates/rpc_sdk#postfiat-rpc-sdk@0.1.0\",\"manifest_path\":\"<REVIEW_ROOT>/source/crates/rpc_sdk/Cargo.toml\",\"target\":{\"kind\":[\"bin\"],\"crate_types\":[\"bin\"],\"name\":\"fastswap_wallet_service\",\"src_path\":\"<REVIEW_ROOT>/source/crates/rpc_sdk/src/bin/fastswap_wallet_service.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":false,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"new-devnet-accounts\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/fastswap_wallet_service\"],\"executable\":\"<CARGO_TARGET_CACHE>/debug/fastswap_wallet_service\",\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"path+file://<REVIEW_ROOT>/source/crates/rpc_sdk#postfiat-rpc-sdk@0.1.0\",\"manifest_path\":\"<REVIEW_ROOT>/source/crates/rpc_sdk/Cargo.toml\",\"target\":{\"kind\":[\"bin\"],\"crate_types\":[\"bin\"],\"name\":\"postfiat-rpc-sdk\",\"src_path\":\"<REVIEW_ROOT>/source/crates/rpc_sdk/src/main.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":false,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"new-devnet-accounts\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/postfiat-rpc-sdk\"],\"executable\":\"<CARGO_TARGET_CACHE>/debug/postfiat-rpc-sdk\",\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"path+file://<REVIEW_ROOT>/source/crates/rpc_sdk#postfiat-rpc-sdk@0.1.0\",\"manifest_path\":\"<REVIEW_ROOT>/source/crates/rpc_sdk/Cargo.toml\",\"target\":{\"kind\":[\"bin\"],\"crate_types\":[\"bin\"],\"name\":\"fastswap_live_driver\",\"src_path\":\"<REVIEW_ROOT>/source/crates/rpc_sdk/src/bin/fastswap_live_driver.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":false,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"new-devnet-accounts\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/fastswap_live_driver\"],\"executable\":\"<CARGO_TARGET_CACHE>/debug/fastswap_live_driver\",\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"path+file://<REVIEW_ROOT>/source/crates/rpc_sdk#postfiat-rpc-sdk@0.1.0\",\"manifest_path\":\"<REVIEW_ROOT>/source/crates/rpc_sdk/Cargo.toml\",\"target\":{\"kind\":[\"bin\"],\"crate_types\":[\"bin\"],\"name\":\"fastswap_reconcile_session\",\"src_path\":\"<REVIEW_ROOT>/source/crates/rpc_sdk/src/bin/fastswap_reconcile_session.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":false,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"new-devnet-accounts\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/fastswap_reconcile_session\"],\"executable\":\"<CARGO_TARGET_CACHE>/debug/fastswap_reconcile_session\",\"fresh\":true}\n{\"reason\":\"compiler-artifact\",\"package_id\":\"path+file://<REVIEW_ROOT>/source/crates/rpc_sdk#postfiat-rpc-sdk@0.1.0\",\"manifest_path\":\"<REVIEW_ROOT>/source/crates/rpc_sdk/Cargo.toml\",\"target\":{\"kind\":[\"bin\"],\"crate_types\":[\"bin\"],\"name\":\"fastswap_wan_bench\",\"src_path\":\"<REVIEW_ROOT>/source/crates/rpc_sdk/src/bin/fastswap_wan_bench.rs\",\"edition\":\"2021\",\"doc\":true,\"doctest\":false,\"test\":true},\"profile\":{\"opt_level\":\"0\",\"debuginfo\":2,\"debug_assertions\":true,\"overflow_checks\":true,\"test\":false},\"features\":[\"new-devnet-accounts\"],\"filenames\":[\"<CARGO_TARGET_CACHE>/debug/fastswap_wan_bench\"],\"executable\":\"<CARGO_TARGET_CACHE>/debug/fastswap_wan_bench\",\"fresh\":true}\n{\"reason\":\"build-finished\",\"success\":true}\n",
        "sha256": "ce12262d4aeef947d0ffbdaf2a7b4a2cd13106ff0806fb6859f9753699b08918",
        "originalRawSha256": "32b19a1d406d86f402429e733dfdc023c4c89b8356d30dae395a0760e4c5f712",
        "onlyPathRedactions": true
      },
      "stderr": {
        "content": "    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.42s\n",
        "sha256": "2a1e7751a9f78f5a0940ed0bd1acc47b136658bb21b2c26f86c1766f51062fea",
        "originalRawSha256": "2a1e7751a9f78f5a0940ed0bd1acc47b136658bb21b2c26f86c1766f51062fea",
        "onlyPathRedactions": false
      }
    },
    "root-types": {
      "record": {
        "name": "root-types",
        "argv": [
          "cargo",
          "test",
          "--locked",
          "--offline",
          "-p",
          "postfiat-types",
          "--features",
          "new-devnet-accounts",
          "root_account",
          "--",
          "--nocapture"
        ],
        "cwd": "source",
        "startedAt": "2026-12-06T14:36:03.992170+00:00",
        "finishedAt": "2026-12-06T14:36:31.955783+00:00",
        "exitCode": 0,
        "stdoutSha256": "25c557249dced863396523860746620a061cb94412eea8eedc69f8e1de1cb875",
        "stderrSha256": "a4131f842fc4315d4bb6c7c4647cd691b97c23f65f688b4b03dff6e153873910",
        "environment": {
          "CARGO_TARGET_DIR": "shared build cache; compilation uses pinned source",
          "PROPTEST_RNG_SEED": "5562026"
        }
      },
      "stdout": {
        "content": "\nrunning 0 tests\n\ntest result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 302 filtered out; finished in 0.00s\n\n",
        "sha256": "25c557249dced863396523860746620a061cb94412eea8eedc69f8e1de1cb875",
        "originalRawSha256": "25c557249dced863396523860746620a061cb94412eea8eedc69f8e1de1cb875",
        "onlyPathRedactions": false
      },
      "stderr": {
        "content": "   Compiling fips205 v0.5.0 (<REVIEW_ROOT>/source/third_party/fips205)\n   Compiling fips204 v0.4.6 (<REVIEW_ROOT>/source/third_party/fips204)\n   Compiling postfiat-crypto-provider v0.1.0 (<REVIEW_ROOT>/source/crates/crypto_provider)\n   Compiling postfiat-types v0.1.0 (<REVIEW_ROOT>/source/crates/types)\n    Finished `test` profile [unoptimized + debuginfo] target(s) in 27.25s\n     Running unittests src/lib.rs (<CARGO_TARGET_CACHE>/debug/deps/postfiat_types-db59730d249e90fc)\n",
        "sha256": "d8e76d82f7b2fbb1346d1e2a6b61ec770341a1e0a7472c06985eec987bff29fc",
        "originalRawSha256": "a4131f842fc4315d4bb6c7c4647cd691b97c23f65f688b4b03dff6e153873910",
        "onlyPathRedactions": true
      }
    },
    "sdk-guard-compile": {
      "record": {
        "name": "sdk-guard-compile",
        "argv": [
          "rustc",
          "--edition=2021",
          "--test",
          "<REVIEW_ROOT>/sdk_guard_regression.rs",
          "-L",
          "dependency=<CARGO_TARGET_CACHE>/debug/deps",
          "-o",
          "<REVIEW_ROOT>/sdk-guard-regression",
          "--extern",
          "postfiat_rpc_sdk=<CARGO_TARGET_CACHE>/debug/deps/libpostfiat_rpc_sdk-7adc41a5b63bd0c0.rlib",
          "--extern",
          "postfiat_types=<CARGO_TARGET_CACHE>/debug/deps/libpostfiat_types-2ff96c31e979f86a.rlib",
          "--extern",
          "postfiat_execution=<CARGO_TARGET_CACHE>/debug/deps/libpostfiat_execution-ecdc09ba2599f514.rlib",
          "--extern",
          "postfiat_crypto_provider=<CARGO_TARGET_CACHE>/debug/deps/libpostfiat_crypto_provider-999bd2088ff867cc.rlib",
          "--extern",
          "serde_json=<CARGO_TARGET_CACHE>/debug/deps/libserde_json-7842956103c06b5d.rlib"
        ],
        "cwd": "source",
        "startedAt": "2026-12-06T14:44:10.676993+00:00",
        "finishedAt": "2026-12-06T14:44:12.096824+00:00",
        "exitCode": 0,
        "stdoutSha256": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        "stderrSha256": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        "environment": {
          "CARGO_TARGET_DIR": "shared build cache; compilation uses pinned source",
          "PROPTEST_RNG_SEED": "5562026"
        }
      },
      "stdout": {
        "content": "",
        "sha256": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        "originalRawSha256": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        "onlyPathRedactions": false
      },
      "stderr": {
        "content": "",
        "sha256": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        "originalRawSha256": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        "onlyPathRedactions": false
      }
    },
    "sdk-guard-regression": {
      "record": {
        "name": "sdk-guard-regression",
        "argv": [
          "<REVIEW_ROOT>/sdk-guard-regression",
          "--exact",
          "guard_quote_should_roundtrip_after_native_acceptance",
          "--nocapture"
        ],
        "cwd": "source",
        "startedAt": "2026-12-06T14:45:25.286310+00:00",
        "finishedAt": "2026-12-06T14:46:38.654604+00:00",
        "exitCode": 101,
        "stdoutSha256": "06466b0107f17e004c63655b416585e841207a2d5653aed332e4e3ef539995c2",
        "stderrSha256": "27f3215827df466ca36cdf95ccc7ba1d4bd77f7f2dd50992d285a0da171e5d6f",
        "environment": {
          "CARGO_TARGET_DIR": "shared build cache; compilation uses pinned source",
          "PROPTEST_RNG_SEED": "5562026"
        }
      },
      "stdout": {
        "content": "\nrunning 1 test\ntest guard_quote_should_roundtrip_after_native_acceptance has been running for over 60 seconds\nnative prepaid guard enable accepted; validating its synthetic response-shaped quote\nSDK result: Err(InvalidResult { field: \"transaction_kind\", message: \"expected supported asset transaction kind\" })\ntest guard_quote_should_roundtrip_after_native_acceptance ... FAILED\n\nfailures:\n\nfailures:\n    guard_quote_should_roundtrip_after_native_acceptance\n\ntest result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 6 filtered out; finished in 73.36s\n\n",
        "sha256": "06466b0107f17e004c63655b416585e841207a2d5653aed332e4e3ef539995c2",
        "originalRawSha256": "06466b0107f17e004c63655b416585e841207a2d5653aed332e4e3ef539995c2",
        "onlyPathRedactions": false
      },
      "stderr": {
        "content": "\nthread 'guard_quote_should_roundtrip_after_native_acceptance' (9654247) panicked at <REVIEW_ROOT>/sdk_guard_regression.rs:6:492:\nvalid guard quote rejected by SDK: Err(InvalidResult { field: \"transaction_kind\", message: \"expected supported asset transaction kind\" })\nnote: run with `RUST_BACKTRACE=1` environment variable to display a backtrace\n",
        "sha256": "c8d0f575a5a7f66993ca760f5aafce67ef322b535ebf69d2936ee8fbcad9aab7",
        "originalRawSha256": "27f3215827df466ca36cdf95ccc7ba1d4bd77f7f2dd50992d285a0da171e5d6f",
        "onlyPathRedactions": true
      }
    },
    "sdk-matrix-compile": {
      "record": {
        "name": "sdk-matrix-compile",
        "argv": [
          "rustc",
          "--edition=2021",
          "--test",
          "<REVIEW_ROOT>/sdk_quote_matrix.rs",
          "-L",
          "dependency=<CARGO_TARGET_CACHE>/debug/deps",
          "-o",
          "<REVIEW_ROOT>/sdk-quote-matrix",
          "--extern",
          "postfiat_rpc_sdk=<CARGO_TARGET_CACHE>/debug/deps/libpostfiat_rpc_sdk-7adc41a5b63bd0c0.rlib",
          "--extern",
          "postfiat_types=<CARGO_TARGET_CACHE>/debug/deps/libpostfiat_types-2ff96c31e979f86a.rlib",
          "--extern",
          "postfiat_execution=<CARGO_TARGET_CACHE>/debug/deps/libpostfiat_execution-ecdc09ba2599f514.rlib",
          "--extern",
          "postfiat_crypto_provider=<CARGO_TARGET_CACHE>/debug/deps/libpostfiat_crypto_provider-999bd2088ff867cc.rlib",
          "--extern",
          "serde_json=<CARGO_TARGET_CACHE>/debug/deps/libserde_json-7842956103c06b5d.rlib"
        ],
        "cwd": "source",
        "startedAt": "2026-12-06T14:47:09.446096+00:00",
        "finishedAt": "2026-12-06T14:47:11.578329+00:00",
        "exitCode": 0,
        "stdoutSha256": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        "stderrSha256": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        "environment": {
          "CARGO_TARGET_DIR": "shared build cache; compilation uses pinned source",
          "PROPTEST_RNG_SEED": "5562026",
          "PFT_TEST_ROOT_ACCOUNTS": null
        }
      },
      "stdout": {
        "content": "",
        "sha256": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        "originalRawSha256": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        "onlyPathRedactions": false
      },
      "stderr": {
        "content": "",
        "sha256": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        "originalRawSha256": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        "onlyPathRedactions": false
      }
    },
    "sdk-matrix-native": {
      "record": {
        "name": "sdk-matrix-native",
        "argv": [
          "<REVIEW_ROOT>/sdk-quote-matrix",
          "--exact",
          "quote_boundary_matrix_characterizes_two_sdk_gaps",
          "--nocapture"
        ],
        "cwd": "source",
        "startedAt": "2026-12-06T14:47:11.579082+00:00",
        "finishedAt": "2026-12-06T14:47:12.107399+00:00",
        "exitCode": 0,
        "stdoutSha256": "51d9649a00c75921cd3c85d3e2edac1b813585e79d4ee6392c462789662be0b1",
        "stderrSha256": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        "environment": {
          "CARGO_TARGET_DIR": "shared build cache; compilation uses pinned source",
          "PROPTEST_RNG_SEED": "5562026",
          "PFT_TEST_ROOT_ACCOUNTS": null
        }
      },
      "stdout": {
        "content": "\nrunning 1 test\npositive control: paid replacement passes both APIs\nBUG1: generic validation accepts prepaid replacement; typed decoding rejects it: InvalidResult { field: \"minimum_fee\", message: \"expected nonzero unsigned integer value\" }\nBUG2: guard quote fee=0 rejected at kind allowlist: InvalidResult { field: \"transaction_kind\", message: \"expected supported asset transaction kind\" }\nBUG2: guard quote fee=500 rejected at kind allowlist: InvalidResult { field: \"transaction_kind\", message: \"expected supported asset transaction kind\" }\ntest quote_boundary_matrix_characterizes_two_sdk_gaps ... ok\n\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 5 filtered out; finished in 0.05s\n\n",
        "sha256": "51d9649a00c75921cd3c85d3e2edac1b813585e79d4ee6392c462789662be0b1",
        "originalRawSha256": "51d9649a00c75921cd3c85d3e2edac1b813585e79d4ee6392c462789662be0b1",
        "onlyPathRedactions": false
      },
      "stderr": {
        "content": "",
        "sha256": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        "originalRawSha256": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        "onlyPathRedactions": false
      }
    },
    "sdk-replacement-control": {
      "record": {
        "name": "sdk-replacement-control",
        "argv": [
          "<REVIEW_ROOT>/sdk-guard-regression",
          "--exact",
          "replacement_quote_positive_control",
          "--nocapture"
        ],
        "cwd": "source",
        "startedAt": "2026-12-06T14:44:12.097519+00:00",
        "finishedAt": "2026-12-06T14:45:25.285460+00:00",
        "exitCode": 101,
        "stdoutSha256": "5593356890320fd549d788f5c7acc105a763e144c9540b1618e5b17de5e17d5c",
        "stderrSha256": "419e8264863271c691ae22df48ca789b49e02baaad0fb0353c5f27d813ff9af7",
        "environment": {
          "CARGO_TARGET_DIR": "shared build cache; compilation uses pinned source",
          "PROPTEST_RNG_SEED": "5562026"
        }
      },
      "stdout": {
        "content": "\nrunning 1 test\ntest replacement_quote_positive_control has been running for over 60 seconds\ntest replacement_quote_positive_control ... FAILED\n\nfailures:\n\nfailures:\n    replacement_quote_positive_control\n\ntest result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 6 filtered out; finished in 72.67s\n\n",
        "sha256": "5593356890320fd549d788f5c7acc105a763e144c9540b1618e5b17de5e17d5c",
        "originalRawSha256": "5593356890320fd549d788f5c7acc105a763e144c9540b1618e5b17de5e17d5c",
        "onlyPathRedactions": false
      },
      "stderr": {
        "content": "\nthread 'replacement_quote_positive_control' (9652363) panicked at <REVIEW_ROOT>/sdk_guard_regression.rs:5:298:\nErr(InvalidResult { field: \"minimum_fee\", message: \"expected nonzero unsigned integer value\" })\nnote: run with `RUST_BACKTRACE=1` environment variable to display a backtrace\n",
        "sha256": "78dbc7c684da60116f8022821ca1f79f3894845d15c769b89e0711a9d4e6b7c0",
        "originalRawSha256": "419e8264863271c691ae22df48ca789b49e02baaad0fb0353c5f27d813ff9af7",
        "onlyPathRedactions": true
      }
    },
    "sdk-restore-vector": {
      "record": {
        "name": "sdk-restore-vector",
        "argv": [
          "cargo",
          "test",
          "--locked",
          "--offline",
          "-p",
          "postfiat-rpc-sdk",
          "--features",
          "new-devnet-accounts",
          "--lib",
          "restore_profile_one_spec_vector",
          "--",
          "--nocapture"
        ],
        "cwd": "source",
        "startedAt": "2026-12-06T14:45:07.870935+00:00",
        "finishedAt": "2026-12-06T14:45:18.464797+00:00",
        "exitCode": 0,
        "stdoutSha256": "c27d322ffa9bacbb3cf11503cc30fb3796be20d4daacd95f1535d14278138314",
        "stderrSha256": "85cf2ba51ca449e5a3a0f142b2ec480c459804ecd03f9a70bab172f9650bba00",
        "environment": {
          "CARGO_TARGET_DIR": "shared build cache; compilation uses pinned source",
          "PROPTEST_RNG_SEED": "5562026"
        }
      },
      "stdout": {
        "content": "\nrunning 1 test\ntest root_accounts::tests::restore_profile_one_spec_vector ... ok\n\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 237 filtered out; finished in 0.00s\n\n",
        "sha256": "c27d322ffa9bacbb3cf11503cc30fb3796be20d4daacd95f1535d14278138314",
        "originalRawSha256": "c27d322ffa9bacbb3cf11503cc30fb3796be20d4daacd95f1535d14278138314",
        "onlyPathRedactions": false
      },
      "stderr": {
        "content": "   Compiling postfiat-rpc-sdk v0.1.0 (<REVIEW_ROOT>/source/crates/rpc_sdk)\n    Finished `test` profile [unoptimized + debuginfo] target(s) in 9.97s\n     Running unittests src/lib.rs (<CARGO_TARGET_CACHE>/debug/deps/postfiat_rpc_sdk-fea2f3dbeef46d2c)\n",
        "sha256": "61571ab6aa33173185c0ec8ec13481dbfa2d68f12b8c7b8bea8e0bcbc303d527",
        "originalRawSha256": "85cf2ba51ca449e5a3a0f142b2ec480c459804ecd03f9a70bab172f9650bba00",
        "onlyPathRedactions": true
      }
    },
    "sdk-root-integration-fetched": {
      "record": {
        "name": "sdk-root-integration-fetched",
        "argv": [
          "cargo",
          "test",
          "--locked",
          "-p",
          "postfiat-rpc-sdk",
          "--features",
          "new-devnet-accounts",
          "--test",
          "root_accounts",
          "--",
          "--nocapture"
        ],
        "cwd": "source",
        "startedAt": "2026-12-06T14:37:05.331899+00:00",
        "finishedAt": "2026-12-06T14:38:49.411768+00:00",
        "exitCode": 0,
        "stdoutSha256": "0c63bc0b86914bb271bbf3336a8b7903a1402e2186ab54eddce852a5232b64c0",
        "stderrSha256": "94e0e5afc18406df0b1d6b51981529df03ca0242a4b45032c6d74af4addb140d",
        "environment": {
          "CARGO_TARGET_DIR": "shared build cache; compilation uses pinned source",
          "PROPTEST_RNG_SEED": "5562026"
        }
      },
      "stdout": {
        "content": "\nrunning 2 tests\ntest spec_address_vectors_and_strict_text ... ok\ntest offline_cli_emits_verifiable_controls_and_restores_public_key has been running for over 60 seconds\ntest offline_cli_emits_verifiable_controls_and_restores_public_key ... ok\n\ntest result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 74.71s\n\n",
        "sha256": "0c63bc0b86914bb271bbf3336a8b7903a1402e2186ab54eddce852a5232b64c0",
        "originalRawSha256": "0c63bc0b86914bb271bbf3336a8b7903a1402e2186ab54eddce852a5232b64c0",
        "onlyPathRedactions": false
      },
      "stderr": {
        "content": " Downloading crates ...\n  Downloaded sha2 v0.11.3\n  Downloaded ctutils v0.4.8\n   Compiling cmov v0.5.4\n   Compiling block-buffer v0.12.1\n   Compiling simd-adler32 v0.3.10\n   Compiling fips204 v0.4.6 (<REVIEW_ROOT>/source/third_party/fips204)\n   Compiling fips205 v0.5.0 (<REVIEW_ROOT>/source/third_party/fips205)\n   Compiling crc32fast v1.5.5\n   Compiling tempfile v3.27.0\n   Compiling miniz_oxide v0.9.1\n   Compiling ctutils v0.4.8\n   Compiling digest v0.11.3\n   Compiling sha3 v0.11.0\n   Compiling hmac v0.13.0\n   Compiling sha2 v0.11.3\n   Compiling backtrace v0.3.77\n   Compiling hkdf v0.13.0\n   Compiling flate2 v1.1.11\n   Compiling postfiat-crypto-provider v0.1.0 (<REVIEW_ROOT>/source/crates/crypto_provider)\n   Compiling postfiat-types v0.1.0 (<REVIEW_ROOT>/source/crates/types)\n   Compiling sp1-recursion-executor v6.10.0\n   Compiling sp1-recursion-machine v6.10.0\n   Compiling sp1-verifier v6.10.0\n   Compiling postfiat-bridge v0.1.0 (<REVIEW_ROOT>/source/crates/bridge)\n   Compiling postfiat-nav-reserve-protocol v0.1.0 (<REVIEW_ROOT>/source/crates/nav_reserve_protocol)\n   Compiling postfiat-execution v0.1.0 (<REVIEW_ROOT>/source/crates/execution)\n   Compiling postfiat-rpc-sdk v0.1.0 (<REVIEW_ROOT>/source/crates/rpc_sdk)\n    Finished `test` profile [unoptimized + debuginfo] target(s) in 28.71s\n     Running tests/root_accounts.rs (<CARGO_TARGET_CACHE>/debug/deps/root_accounts-967210f6e1735e54)\n",
        "sha256": "009c8127e88eb28fa1093dfca772468ae2f380fc2d91dbb99774b20b0209a826",
        "originalRawSha256": "94e0e5afc18406df0b1d6b51981529df03ca0242a4b45032c6d74af4addb140d",
        "onlyPathRedactions": true
      }
    },
    "sdk-root-integration": {
      "record": {
        "name": "sdk-root-integration",
        "argv": [
          "cargo",
          "test",
          "--locked",
          "--offline",
          "-p",
          "postfiat-rpc-sdk",
          "--features",
          "new-devnet-accounts",
          "--test",
          "root_accounts",
          "--",
          "--nocapture"
        ],
        "cwd": "source",
        "startedAt": "2026-12-06T14:36:53.578534+00:00",
        "finishedAt": "2026-12-06T14:36:53.856621+00:00",
        "exitCode": 101,
        "stdoutSha256": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        "stderrSha256": "44d8a95f997193d16c8d27bd47850aee21d7aee24122a58882aad6cb43c14838",
        "environment": {
          "CARGO_TARGET_DIR": "shared build cache; compilation uses pinned source",
          "PROPTEST_RNG_SEED": "5562026"
        }
      },
      "stdout": {
        "content": "",
        "sha256": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        "originalRawSha256": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        "onlyPathRedactions": false
      },
      "stderr": {
        "content": "error: failed to download `cmov v0.5.4`\n\nCaused by:\n  unable to get packages from source\n\nCaused by:\n  failed to unpack package `cmov v0.5.4`\n\nCaused by:\n  failed to create directory `<CARGO_HOME>/registry/src/index.crates.io-1949cf8c6b5b557f/cmov-0.5.4`\n\nCaused by:\n  Operation not permitted (os error 1)\n",
        "sha256": "8321809e814680d8c81ada1cde8e58b2c3bfa0e07d0d536bd24f62aaf3b5f4a8",
        "originalRawSha256": "44d8a95f997193d16c8d27bd47850aee21d7aee24122a58882aad6cb43c14838",
        "onlyPathRedactions": true
      }
    },
    "types-default": {
      "record": {
        "name": "types-default",
        "argv": [
          "cargo",
          "test",
          "--locked",
          "--offline",
          "-p",
          "postfiat-types",
          "--lib",
          "--",
          "--nocapture"
        ],
        "cwd": "source",
        "startedAt": "2026-12-06T14:43:27.699612+00:00",
        "finishedAt": "2026-12-06T14:43:57.189659+00:00",
        "exitCode": 0,
        "stdoutSha256": "fcc76219890a27c2c0afdd6bd529f7525557fa8a8b9aac7fdadae151550566a8",
        "stderrSha256": "ab54d109760d29143e9c31007ba1080f48aa8fed1c789b5536da029c809a2ff7",
        "environment": {
          "CARGO_TARGET_DIR": "shared build cache; compilation uses pinned source",
          "PROPTEST_RNG_SEED": "5562026"
        }
      },
      "stdout": {
        "content": "\nrunning 303 tests\ntest compact_vote::tests::archived_block_records_reencode_byte_for_byte ... ignored, requires the archived legacy snapshot blocks.json\ntest compact_vote::tests::scheme_and_kind_tags_are_the_spec_table ... ok\ntest compact_vote::tests::a_set_with_mixed_tags_round_trips ... ok\ntest compact_vote::tests::refusals_checked_on_values_also_hold_on_bytes ... ok\ntest compact_vote::tests::duplicate_and_unordered_signers_are_refused ... ok\ntest compact_vote::tests::non_canonical_base64_is_refused ... ok\ntest compact_vote::tests::golden_vote_set_bytes ... ok\ntest compact_vote::tests::signers_outside_the_committee_are_refused ... ok\ntest compact_vote::tests::unknown_scheme_tags_are_refused ... ok\ntest compact_vote::tests::genesis_compact_activation_requires_consensus_v2 ... ok\ntest compact_vote::tests::wrong_lengths_are_refused ... ok\ntest fastpay_committee_health_review_365_tests::health_error_report_is_critical ... ok\ntest compact_vote::tests::slh_dsa_tags_decode_with_their_length ... ok\ntest fastpay_committee_health_review_365_tests::review_bad_intermediate_epoch_is_critical_before_it_starts ... ok\ntest fastpay_committee_health_review_365_tests::review_admitted_removed_and_small_committees ... ok\ntest fastpay_committee_health_review_365_tests::review_future_stalled_epoch_is_critical ... ok\ntest fastpay_committee_health_review_365_tests::review_last_block_of_window_with_no_successor_is_critical ... ok\ntest fastpay_committee_health_review_365_tests::review_small_committees_are_critical ... ok\ntest default_ledger_ignores_appointment_index ... ok\ntest fastpay_committee_health_review_365_tests::review_gap_before_next_epoch_is_named ... ok\ntest fastpay_recovery_type_tests::fence_status_encoding_matches_the_python_vector ... ok\ntest fastpay_recovery_type_tests::capabilities_require_the_exact_committee_quorum ... ok\ntest fastpay_recovery_type_tests::fence_status_encoding_is_tagged_and_binds_every_field ... ok\ntest fastpay_recovery_type_tests::fence_status_quorum_agrees_across_original_block_and_checkpoint_heights ... ok\ntest fastpay_recovery_type_tests::confirmed_version_fence_commitment_binds_retained_certificate ... ok\ntest fastpay_recovery_type_tests::fence_status_minority_contradiction_is_reported_not_a_veto ... ok\ntest fastpay_recovery_type_tests::fence_status_quorum_reports_each_faulty_status_beside_the_quorum ... ok\ntest fastpay_recovery_type_tests::fence_status_quorum_is_the_committees_own_quorum ... ok\ntest fastpay_recovery_type_tests::lock_id_commits_every_recovery_and_value_field ... ok\ntest fastpay_recovery_type_tests::historical_v1_committee_root_and_state_bytes_remain_stable ... ok\ntest fastpay_recovery_type_tests::policy_and_fence_fail_closed_on_unbounded_or_nonmonotonic_state ... ok\ntest fastpay_recovery_type_tests::recovery_committee_root_binds_both_admission_heights ... ok\ntest fastpay_recovery_type_tests::recovery_reveal_certificate_mutation_property_changes_committed_bytes ... ok\ntest fastpay_recovery_type_tests::recovery_reveal_commitment_binds_retained_certificate_signatures ... ok\ntest fastpay_recovery_type_tests::v2_retained_votes_accept_historical_order_and_reject_duplicates ... ok\ntest fastswap_types_tests::duplicate_or_unsorted_inputs_fail_closed ... ok\ntest fastswap_types_tests::committee_domain_requires_exact_bft_quorum_for_every_supported_size ... ok\ntest fastswap_types_tests::intent_encoding_is_canonical_and_rejects_trailing_bytes ... ok\ntest fastswap_types_tests::fastswap_intent_conformance_vector_is_frozen ... ok\ntest fastswap_types_tests::owned_deposit_encoding_binds_every_authorization_and_economic_field ... ok\ntest compact_vote::tests::vote_sets_round_trip_through_bytes_and_base64 ... ok\ntest fastswap_types_tests::intent_hash_changes_for_every_economic_domain_class ... ok\ntest nav_reserve_public_values_tests::nav_reserve_public_values_v1_rejects_bad_time_sources_and_hex ... ok\ntest nav_reserve_public_values_tests::nav_reserve_public_values_v1_rejects_inconsistent_totals ... ok\ntest nav_reserve_public_values_tests::nav_reserve_valuation_unit_id_is_domain_separated ... ok\ntest nav_reserve_public_values_tests::nav_reserve_public_values_v1_rejects_malformed_lengths_and_magic ... ok\ntest nav_reserve_public_values_tests::nav_reserve_public_values_v1_round_trip_is_exact_and_canonical ... ok\ntest pfusdc_bonded_accounting_tests::age_release_keeps_exposure_charged_and_requires_governed_enablement ... ok\ntest pfusdc_bonded_accounting_tests::campaign_enforces_replay_cap_and_escrow ... ok\ntest pfusdc_bonded_accounting_tests::deposit_key_is_independent_of_route_and_recipient ... ok\ntest pfusdc_bonded_accounting_tests::confirmation_releases_exposure_once ... ok\ntest shielded_bridge_governance_tests::asset_orchard_egress_policy_records_round_trip_through_governance_kinds ... ok\ntest shielded_bridge_governance_tests::atomic_swap_governance_is_backward_compatible_latest_wins_and_pause_round_trips ... ok\ntest pfusdc_bonded_accounting_tests::replay_only_incremental_age_release_skips_prior_release_and_requires_new_escrow ... ok\ntest shielded_bridge_governance_tests::bridge_verification_activation_height_derives_from_committed_amendment_log ... ok\ntest shielded_bridge_governance_tests::cap_amendment_without_an_activation_record_is_skipped_not_dated_at_genesis ... ok\ntest shielded_bridge_governance_tests::committee_amendment_without_an_activation_record_is_skipped_not_dated_at_genesis ... ok\ntest pfusdc_bonded_accounting_tests::reversion_pauses_and_does_not_restore_capacity ... ok\ntest shielded_bridge_governance_tests::orchard_aware_bridge_claim_activation_height_is_independent_and_latest_wins ... ok\ntest shielded_bridge_governance_tests::orchard_pool_pause_defaults_off_and_round_trips_only_when_active ... ok\ntest shielded_bridge_governance_tests::pfusdc_source_series_activation_height_is_independent_and_latest_wins ... ok\ntest shielded_bridge_governance_tests::recipient_format_activation_is_absent_for_legacy_and_cannot_be_postponed ... ok\ntest shielded_bridge_governance_tests::rejected_tx_fee_and_require_memo_activation_heights_are_independent_and_latest_wins ... ok\ntest shielded_bridge_governance_tests::replicated_state_v2_activation_is_absent_for_legacy_and_irreversible_once_scheduled ... ok\ntest shielded_bridge_governance_tests::shielded_atomic_batch_activation_is_absent_for_legacy_and_cannot_be_postponed ... ok\ntest shielded_bridge_governance_tests::shielded_atomic_batch_encoding_preserves_legacy_shape_and_binds_atomic_mode ... ok\ntest shielded_bridge_governance_tests::v2_execution_gates_ignore_the_original_kinds ... ok\ntest shielded_bridge_governance_tests::vault_bridge_route_profile_rejects_retired_vault_and_expiry_errors ... ok\ntest standalone_withdrawal_attestation_uses_the_profile_signature_cap ... ok\ntest tests::a_chain_with_the_wan_id_and_another_genesis_never_activates_the_second_release ... ok\ntest shielded_bridge_governance_tests::governed_vault_bridge_route_policy_selection_fails_closed_on_ambiguity ... ok\ntest tests::a_pinned_beacon_anchor_is_covered_by_the_state_commitment ... ok\ntest shielded_bridge_governance_tests::governed_vault_bridge_route_requires_exact_latest_active_profile ... ok\ntest tests::an_unpinned_beacon_anchor_does_not_change_the_replicated_encoding ... ok\ntest tests::arc_ingress_public_values_decode_the_live_corrected_deposit ... ok\ntest tests::arc_finality_state_advances_once_and_rejects_replay_or_wrong_route ... ok\ntest tests::arc_route_activation_binds_profile_bootstrap_and_runtime_code ... ok\ntest tests::arc_route_v1_authorization_is_replay_only_and_keeps_historical_record_bytes ... ok\ntest tests::arbitrum_confirmed_and_bonded_backing_share_one_route_across_six_replicas ... ok\ntest tests::asset_definition_and_trustline_validate_deterministic_ids ... ok\ntest tests::asset_transaction_create_signing_bytes_are_canonical ... ok\ntest fastpay_recovery_type_tests::recovery_committee_admission_window_property_changes_root_and_rejects_stale_root ... ok\ntest tests::asset_transaction_validation_covers_all_asset_operations ... ok\ntest tests::atomic_settlement_template_rejects_non_reciprocal_or_non_swap_legs ... ok\ntest tests::atomic_settlement_template_id_is_symmetric_and_builds_escrow_creates ... ok\ntest tests::atomic_swap_batch_and_mempool_bind_both_owner_sequences ... ok\ntest tests::atomic_swap_batch_fields_preserve_legacy_json_when_empty ... ok\ntest tests::atomic_swap_validation_rejects_malformed_fields ... ok\ntest tests::atomic_swap_validation_rejects_structural_malleability ... ok\ntest tests::beacon_anchor_accepts_a_proof_that_starts_at_the_anchor_and_advances_it ... ok\ntest tests::beacon_anchor_rejects_a_proof_for_another_route ... ok\ntest tests::atomic_swap_signing_and_tx_id_preimages_are_golden ... ok\ntest tests::beacon_anchor_rejects_a_starting_slot_that_is_not_the_pinned_one ... ok\ntest tests::beacon_anchor_rejects_replayed_or_rewound_finality ... ok\ntest tests::beacon_anchor_rejects_an_invented_starting_state ... ok\ntest tests::bridge_exit_merkle_root_is_ordered_bounded_and_has_fixed_empty_value ... ok\ntest tests::cap_amendment_for_a_lane_genesis_does_not_configure_is_refused ... ok\ntest tests::cap_amendment_names_its_proposal_slot ... ok\ntest tests::cap_amendment_needs_the_registry_threshold_of_the_active_set ... ok\ntest tests::cap_table_halts_a_lane_it_cannot_hold ... ok\ntest tests::bridge_exit_leaf_is_canonical_and_every_money_field_is_bound ... ok\ntest tests::cap_table_refuses_more_lanes_than_it_holds - should panic ... ok\ntest tests::arc_route_activation_rejects_each_unsigned_bootstrap_trust_change ... ok\ntest tests::changing_a_multiplier_changes_the_policy_hash ... ok\ntest tests::committee_move_holds_from_the_block_after_it_commits ... ok\ntest tests::committee_rule_selects_the_committee_by_epoch_and_binding ... ok\ntest tests::committee_move_needs_the_registry_threshold_and_its_proposal_slot ... ok\ntest tests::consensus_v2_timeout_qc_merge_activation_height_sources ... ok\ntest tests::deployed_devnet_genesis_bytes_and_hash_are_unchanged ... ok\ntest tests::escrow_transaction_create_signing_bytes_are_canonical ... ok\ntest tests::escrow_id_and_state_validate_deterministic_ids ... ok\ntest tests::bridge_exit_merkle_proof_binds_leaf_position_and_every_sibling ... ok\ntest tests::escrow_indexes_group_deterministically_by_owner_recipient_condition_and_expiry ... ok\ntest tests::escrow_transaction_validation_covers_all_operations ... ok\ntest tests::ethereum_sepolia_p0_route_profile_binds_manifest_program_and_domain ... ok\ntest tests::ethereum_ingress_public_values_are_canonical_and_source_kind_is_proof_native ... ok\ntest tests::external_lane_commitment_changes_with_exported_atoms_only ... ok\ntest tests::ethereum_route_backing_is_route_indexed_and_six_replica_deterministic ... ok\ntest tests::ethereum_redemption_packet_bytes_are_unchanged_by_the_solana_exit ... ok\ntest tests::external_lane_export_of_exactly_released_minus_exported_is_accepted ... ok\ntest tests::external_lane_export_of_u64_max_is_refused_without_overflow ... ok\ntest tests::external_lane_export_one_atom_above_released_minus_exported_is_refused ... ok\ntest tests::external_lane_export_maps_to_every_egress_public_value ... ok\ntest tests::external_lane_export_operation_validates_its_shape ... ok\ntest tests::external_lane_export_packet_matches_the_shared_vectors ... ok\ntest tests::external_lane_export_packets_prune_and_bound_like_release_records ... ok\ntest tests::external_lane_export_public_values_match_the_foundry_fixture ... ok\ntest tests::external_lane_export_root_activation_reads_genesis_then_governance ... ok\ntest tests::external_lane_export_public_values_refuse_what_the_lane_did_not_export ... ok\ntest tests::external_lane_export_proof_relabelled_index_keeps_the_replay_commitments ... ok\ntest tests::external_lane_export_root_proof_refuses_an_index_at_or_above_the_leaf_count ... ok\ntest compact_vote::tests::the_largest_committee_decodes ... ok\ntest tests::external_lane_export_root_matches_the_shared_vectors ... ok\ntest tests::external_lane_export_with_an_exhausted_nonce_is_refused ... ok\ntest tests::external_lane_export_with_no_releases_yet_is_refused ... ok\ntest fastpay_recovery_type_tests::fence_status_shared_acceptance_vectors ... ok\ntest tests::external_lane_exported_above_released_is_a_corrupt_state ... ok\ntest tests::external_lane_policy_reads_an_absent_export_switch_as_false ... ok\ntest tests::external_lane_recorded_exports_refuse_a_nonce_past_u64_max ... ok\ntest tests::external_lane_export_vectors_carry_execution_transaction_ids ... ok\ntest tests::external_lane_recorded_exports_refuse_a_saturated_count_with_one_packet ... ok\ntest tests::external_lane_commitment_is_independent_of_release_records ... ok\ntest tests::external_lane_record_refuses_exports_genesis_did_not_enable_and_tampered_packets ... ok\ntest tests::external_lane_recorded_window_above_cap_is_refused ... ok\ntest tests::external_lane_release_below_the_recorded_window_is_refused ... ok\ntest tests::external_lane_recorded_exports_refuse_a_pruned_lane_without_packets ... ok\ntest tests::external_lane_release_credits_the_lane_record_once ... ok\ntest tests::external_lane_release_after_a_full_cycle_has_the_right_remainder ... ok\ntest tests::external_lane_release_of_zero_atoms_is_refused_before_a_release_can_prune_it ... ok\ntest tests::external_lane_release_history_root_binds_every_record ... ok\ntest tests::external_lane_release_refuses_amount_past_window_cap_without_mutation ... ok\ntest tests::external_lane_lock_release_matches_the_foundry_fixture ... ok\ntest tests::external_lane_release_keeps_the_open_window_records ... ok\ntest tests::external_lane_release_refuses_past_the_record_ceiling_without_mutation ... ok\ntest tests::external_lane_release_operation_validates_its_lock_key ... ok\ntest tests::external_lane_release_prunes_records_behind_the_finalized_height_at_the_boundary ... ok\ntest tests::external_lane_release_rejects_amount_above_lane_remainder ... ok\ntest tests::external_lane_state_rejects_release_above_reserve ... ok\ntest tests::external_lane_route_profile_and_asset_id_match_the_shared_vectors ... ok\ntest tests::external_lane_route_profile_validates_before_hashing ... ok\ntest tests::external_lane_state_requires_release_fields_to_match_recorded_releases ... ok\ntest tests::external_lane_window_cap_rounds_down ... ok\ntest tests::external_lane_route_profile_and_asset_id_bind_each_genesis_field ... ok\ntest tests::genesis_accepts_the_smallest_lane_whose_window_cap_rounds_to_one_atom ... ok\ntest tests::fastswap_hash48_newtypes_round_trip_json_and_cbor ... ok\ntest tests::genesis_bridge_verification_activation_height_is_backward_compatible ... ok\ntest tests::genesis_external_lane_policy_requires_proof_policy_pins ... ok\ntest tests::external_lane_verifier_pins_come_from_one_genesis ... ok\ntest tests::genesis_external_lane_source_must_be_base_mainnet_or_sepolia ... ok\ntest tests::genesis_external_lane_reserves_the_configured_amount ... ok\ntest tests::genesis_faucet_holds_supply_minus_lanes ... ok\ntest tests::genesis_from_json_rejects_trailing_numeric_garbage ... ok\ntest tests::genesis_refuses_a_lane_whose_window_cap_rounds_to_zero ... ok\ntest tests::genesis_external_lane_docs_example_parses_and_validates ... ok\ntest tests::genesis_refuses_more_external_lanes_than_the_cap_table_holds ... ok\ntest tests::genesis_external_lanes_validate_against_100b_native_supply ... ok\ntest tests::external_lane_releases_past_the_record_ceiling_with_pruning_are_admitted ... ok\ntest tests::genesis_registry_template_trust_graph_examples ... ok\ntest tests::genesis_rejects_lanes_at_or_above_native_supply ... ok\ntest tests::genesis_rejects_malformed_external_lanes ... ok\ntest tests::genesis_rejects_release_cap_outside_one_to_ten_thousand_bps ... ok\ntest tests::genesis_rejects_two_lanes_on_one_base_source ... ok\ntest tests::genesis_rejects_unknown_lane_fields ... ok\ntest tests::genesis_round_trip ... ok\ntest tests::genesis_round_trip_preserves_validator_count ... ok\ntest tests::genesis_validation_rejects_malformed_domain_fields ... ok\ntest tests::genesis_without_lanes_hashes_as_before ... ok\ntest tests::governed_zero_cap_amendment_still_halts_releases ... ok\ntest tests::higher_release_cap_applies_seven_windows_after_it_commits ... ok\ntest tests::issued_asset_id_is_deterministic_and_domain_separated ... ok\ntest tests::latest_applied_release_cap_amendment_wins ... ok\ntest compact_vote::tests::certificate_sizes_match_the_spec ... ok\ntest tests::genesis_domain_digest_rejects_overlong_label_without_narrowing ... ok\ntest tests::ledger_escrow_state_rejects_duplicates_and_malformed_objects ... ok\ntest tests::ledger_nft_state_rejects_duplicates_and_malformed_metadata ... ok\ntest tests::ledger_offer_state_rejects_duplicates_missing_assets_and_malformed_offers ... ok\ntest tests::ledger_asset_state_rejects_duplicates_and_missing_assets ... ok\ntest tests::ledger_state_without_lanes_serializes_as_before ... ok\ntest tests::legacy_receipt_json_omits_atomic_swap_extension ... ok\ntest tests::ledger_state_preserves_legacy_empty_serialization ... ok\ntest tests::legacy_transfer_signing_bytes_are_unchanged ... ok\ntest tests::lower_release_cap_after_a_pending_raise_cancels_the_raise ... ok\ntest tests::legacy_vault_bridge_withdrawal_packet_without_domain_binding_loads_but_is_not_valid ... ok\ntest tests::legacy_vault_bridge_redemption_domainless_packet_validates_as_state_record_only ... ok\ntest tests::lower_release_cap_applies_from_its_activation_height ... ok\ntest tests::mempool_state_omits_empty_payment_v2_for_legacy_serialization ... ok\ntest tests::nav_mint_vault_bridge_settlement_signing_bytes_are_optional_and_committed ... ok\ntest tests::nav_profile_register_omits_default_sp1_fields_for_legacy_serialization ... ok\ntest tests::nav_profile_register_binds_governed_route_separately_from_sp1_policy ... ok\ntest tests::nav_redemption_claim_accepts_precision_scaled_fractional_nav ... ok\ntest tests::nav_reserve_collateralization_accepts_over_collateralized_floor_nav ... ok\ntest tests::nav_reserve_collateralization_accepts_precision_scaled_fractional_nav ... ok\ntest tests::nav_reserve_collateralization_accepts_vault_bridge_atom_scaled_unit_nav ... ok\ntest tests::nav_reserve_collateralization_rejects_under_collateralized_nav ... ok\ntest tests::nav_reserve_packet_id_matches_python_sdk_vector ... ok\ntest tests::nav_reserve_packet_accepts_over_collateralized_floor_nav ... ok\ntest tests::nav_reserve_packet_rejects_uncommitted_derived_fields_and_unbounded_sources ... ok\ntest tests::nav_sp1_profile_requires_policy_hash_and_omits_default_limits ... ok\ntest tests::market_ops_envelope_hash_is_deterministic_and_covers_every_field ... ok\ntest tests::nft_id_and_state_validate_metadata_bounds_and_indexes ... ok\ntest tests::nft_mint_collection_flags_signing_bytes_are_canonical ... ok\ntest tests::nft_transaction_mint_signing_bytes_are_canonical ... ok\ntest tests::nft_transaction_validation_covers_all_operations ... ok\ntest tests::nft_transfer_issuer_fee_signing_bytes_are_canonical ... ok\ntest tests::node_state_from_json_decodes_escaped_strings_strictly ... ok\ntest tests::node_state_round_trip ... ok\ntest tests::nav_reserve_profile_identity_and_signing_bind_every_successor_field ... ok\ntest tests::offer_transaction_create_signing_bytes_are_canonical ... ok\ntest tests::orchard_ingress_binding_v1_activation_height_sources ... ok\ntest tests::offer_transaction_validation_covers_create_and_cancel ... ok\ntest tests::offer_id_and_state_validate_assets_and_indexes ... ok\ntest tests::payment_v2_rejects_malformed_memos_and_zero_amount ... ok\ntest tests::payment_v2_rejects_memo_count_and_total_byte_overflow ... ok\ntest tests::payment_v2_signing_bytes_are_canonical_and_memo_bounded ... ok\ntest tests::pfeth_asset_id_is_deterministic_and_uses_the_nine_decimal_definition ... ok\ntest tests::pftl_source_governance_signs_unchanged_disabled_and_selected_states ... ok\ntest tests::pftl_source_selections_are_signed ... ok\ntest tests::pftl_uniswap_non_consumption_proof_hash_binds_refund_height ... ok\ntest tests::pftl_uniswap_private_primary_subscription_receipt_is_canonical ... ok\ntest tests::pftl_uniswap_mint_packet_v2_digest_is_stable_and_receipt_independent ... ok\ntest tests::pftl_uniswap_return_burn_id_binds_burn_height ... ok\ntest tests::pftl_uniswap_route_bridge_policy_update_json_and_preimage_are_canonical ... ok\ntest tests::pfusdc_finality_state_requires_retained_ancestry_and_monotonic_advance ... ok\ntest tests::pfusdc_ingress_public_values_round_trip_is_canonical_and_strict ... ok\ntest tests::pftl_uniswap_receipt_merkle_proof_is_bounded_and_tamper_evident ... ok\ntest tests::pfusdc_source_series_identity_binds_every_governed_source_field ... ok\ntest tests::primary_policy_accepts_a_twenty_bps_route ... ok\ntest tests::primary_policy_rejects_an_extortionate_spread ... ok\ntest tests::primary_policy_still_accepts_the_a666_fee ... ok\ntest tests::primary_policy_still_rejects_pricing_on_the_wrong_side_of_nav ... ok\ntest tests::proof_bounded_nav_cap_checkpoint_is_route_and_evidence_bound ... ok\ntest tests::pfusdc_ingress_commitment_changes_for_each_field_class ... ok\ntest tests::pruned_external_lane_commits_its_pruned_fields ... ok\ntest tests::pruned_external_lane_refuses_forged_records_tampered_roots_and_removed_ids ... ok\ntest tests::refunded_redemption_state_is_refused_while_the_second_release_is_unset ... ok\ntest tests::recorded_releases_name_the_committee_active_at_their_heights ... ok\ntest tests::regenerate_genesis_registry_fixtures ... ok\ntest tests::release_cap_rule_matches_the_schedule_past_the_last_commit ... ok\ntest tests::release_cap_without_amendments_is_the_genesis_cap ... ok\ntest tests::signed_asset_transaction_preimage_is_stable ... ok\ntest tests::signed_escrow_transaction_preimage_is_stable ... ok\ntest tests::signed_nft_transaction_preimage_is_stable ... ok\ntest tests::signed_payment_v2_preimage_is_stable ... ok\ntest tests::signed_offer_transaction_preimage_is_stable ... ok\ntest tests::recorded_windows_are_checked_against_the_cap_active_at_their_heights ... ok\ntest tests::signed_transfer_validation_rejects_malformed_or_oversized_hex ... ok\ntest tests::solana_exit_close_and_settlement_need_the_normal_quorum_only ... ok\ntest tests::solana_exit_bucket_of_another_revision_is_the_shared_golden_value ... ok\ntest tests::solana_exit_first_release_predicates_equal_origin_main ... ok\ntest tests::solana_exit_minimum_withdrawal_is_one_canonical_governed_amount ... ok\ntest tests::solana_exit_reopening_after_a_close_needs_only_the_close_quorum ... ok\ntest tests::solana_exit_refund_is_a_second_release_decision_with_a_canonical_cancel_reference ... ok\ntest tests::solana_exit_second_release_is_off_unless_set_and_never_before_the_first ... ok\ntest tests::train_a_activation_heights_are_one_way ... ok\ntest tests::status_report_to_json_uses_strict_json_escaping ... ok\ntest tests::transaction_batch_counts_asset_transactions ... ok\ntest tests::solana_exit_covers_every_revision_bucket_of_the_shared_custody ... ok\ntest tests::transaction_batch_counts_nft_transactions ... ok\ntest tests::transaction_batch_omits_empty_payment_v2_for_legacy_serialization ... ok\ntest tests::transaction_batch_counts_escrow_transactions ... ok\ntest tests::transfer_hex_caps_track_allowed_schemes_and_preserve_default ... ok\ntest tests::transaction_batch_counts_offer_transactions ... ok\ntest tests::unsigned_transfer_validation_rejects_malformed_fields ... ok\ntest tests::unreleased_external_lane_state_encodes_without_releases ... ok\ntest tests::vault_bridge_bucket_impairment_factor_is_deterministic ... ok\ntest tests::vault_bridge_nav_subscription_allocate_operation_commits_kind_and_source ... ok\ntest tests::vault_bridge_routes_bind_the_exact_chain_token_and_proof_kind ... ok\ntest tests::vault_bridge_solana_destination_binds_the_bucket_genesis_and_full_owner ... ok\ntest tests::vault_bridge_withdrawal_packet_evm_digest_matches_solidity_abi_vector ... ok\ntest yolo_collection_public_values_tests::yolo_collection_public_values_reject_bad_count_and_trailing_data ... ok\ntest yolo_collection_public_values_tests::yolo_collection_public_values_round_trip_fixed_width ... ok\ntest yolo_target_public_values_tests::yolo_target_public_values_have_no_trading_or_private_fields ... ok\ntest tests::vault_bridge_source_root_is_sorted_and_commits_bucket_fields ... ok\ntest yolo_target_public_values_tests::yolo_target_public_values_reject_malformed_values ... ok\ntest yolo_target_public_values_tests::yolo_target_public_values_match_cross_language_golden_vector ... ok\ntest tests::vault_bridge_receipt_bucket_and_allocation_ids_are_deterministic ... ok\ntest compact_vote::tests::complete_block_certificate_sizes ... ok\ntest tests::genesis_registry_canonical_encoding_round_trip ... ok\ntest tests::genesis_registry_mutation_fixtures_rejected ... ok\ntest tests::genesis_registry_golden_vectors_hash_stability ... ok\ntest tests::external_lane_export_root_holds_at_most_the_per_block_bound ... ok\ntest fastpay_recovery_type_tests::fence_status_up_to_f_false_observed_heights_never_blame_honest_terminal_statuses ... ok\ntest fastpay_recovery_type_tests::fence_status_up_to_f_false_bounds_never_prove_a_false_terminal_or_veto_an_honest_quorum ... ok\n\ntest result: ok. 302 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.60s\n\n",
        "sha256": "fcc76219890a27c2c0afdd6bd529f7525557fa8a8b9aac7fdadae151550566a8",
        "originalRawSha256": "fcc76219890a27c2c0afdd6bd529f7525557fa8a8b9aac7fdadae151550566a8",
        "onlyPathRedactions": false
      },
      "stderr": {
        "content": "   Compiling fips204 v0.4.6 (<REVIEW_ROOT>/source/third_party/fips204)\n   Compiling postfiat-crypto-provider v0.1.0 (<REVIEW_ROOT>/source/crates/crypto_provider)\n   Compiling postfiat-types v0.1.0 (<REVIEW_ROOT>/source/crates/types)\n    Finished `test` profile [unoptimized + debuginfo] target(s) in 28.01s\n     Running unittests src/lib.rs (<CARGO_TARGET_CACHE>/debug/deps/postfiat_types-cd7fe57e2763df1f)\nSIZE ML-DSA-65 6 6929 3314 41816 26824 19938 11577\nSIZE ML-DSA-65 16 6929 3314 111269 71159 53078 11578\nSIZE ML-DSA-65 25 6929 3314 173783 111062 82904 11578\n\nthread 'tests::cap_table_refuses_more_lanes_than_it_holds' (9651807) panicked at crates/types/src/external_lane_types.rs:495:9:\n9 external lanes exceed the cap table of 8\nnote: run with `RUST_BACKTRACE=1` environment variable to display a backtrace\nSIZE ML-DSA-65 35 6929 3314 243243 155400 116044 11578\nSIZE ML-DSA-87 6 9565 4632 57632 37368 27846 15493\nfrozen genesis-registry round archive is intentionally fetched out-of-tree\nSIZE ML-DSA-87 16 9565 4632 153445 99275 74166 15494\nSIZE ML-DSA-87 25 9565 4632 239683 154994 115854 15494\nSIZE ML-DSA-87 35 9565 4632 335503 216904 162174 15494\n",
        "sha256": "721597bf9c5734a0a6e2d31bd2392ae8dcf91f1cca2f5aaa46d917ddf354d775",
        "originalRawSha256": "ab54d109760d29143e9c31007ba1080f48aa8fed1c789b5536da029c809a2ff7",
        "onlyPathRedactions": true
      }
    },
    "x402-frame-limits": {
      "record": {
        "name": "x402-frame-limits",
        "argv": [
          "node",
          "tools/x402-facilitator/test_request_size_limits.js"
        ],
        "cwd": "source",
        "startedAt": "2026-12-06T14:49:00.547340+00:00",
        "finishedAt": "2026-12-06T14:49:00.753962+00:00",
        "exitCode": 0,
        "stdoutSha256": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        "stderrSha256": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        "environment": {
          "CARGO_TARGET_DIR": "shared build cache; compilation uses pinned source",
          "PROPTEST_RNG_SEED": "5562026",
          "PFT_TEST_ROOT_ACCOUNTS": null
        }
      },
      "stdout": {
        "content": "",
        "sha256": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        "originalRawSha256": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        "onlyPathRedactions": false
      },
      "stderr": {
        "content": "",
        "sha256": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        "originalRawSha256": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        "onlyPathRedactions": false
      }
    }
  },
  "fixtureVersions": {
    "original-native-unfunded-fixture": "original_controls_initial.rs: no FundProtection; 2 pass/3 fail because paid edit requires protection funding",
    "sdk-replacement-control": "sdk_guard_regression.rs included original_controls_initial.rs; intended acceptance assertion failed on minimum_fee",
    "sdk-guard-regression": "sdk_guard_regression.rs included original_controls_initial.rs; native prepaid guard accepted then SDK assertion failed on transaction_kind",
    "original-native-funded-fixture": "original_controls_before_amount_fix.rs: real protection funding; 4 pass/1 fail on positive amount5 transfer. Negative envelopes passed. Recipient reserve10 explains the fixture issue by source inspection; first assertion did not print receipt.",
    "original-native": "final original_controls.rs: amount100; targeted positive/10-negative test passes. Final downloaded replay executes all five plus SDK matrix.",
    "original-compile-initial": "Initial JSON macro syntax failure ([n;32].to_vec() instead of vec![n;32]); stderr preserved. This failed pre-snapshot source version was not retained and is not a native test result."
  },
  "redactions": "Only local filesystem path prefixes replaced in commands/compiler diagnostics/source runner constants. No test result/assertion edits. Both original and published hashes are retained. All entropy/keys in tests are deterministic disposable public fixtures; no user secrets, private task records or operational credentials are included.",
  "limitations": [
    "No full-node build or live RPC execution. SDK quotes are constructed response fixtures using real library validation and signing, with the guard native-acceptance control separately captured.",
    "No Linux file-lock, crash, historical-archive, validator-network or performance campaign. Source inspection does not establish absence of all bugs.",
    "Tests selecting zero cases prove compilation only. Initial fixture mistakes and both genuine SDK regression failures remain included.",
    "Author-reported 2259-block archive, 71-kind vectors and hosted CI results were not independently executed here.",
    "PR567/568, keyed-ledger and consensus-spec prior contributions excluded; only this pinned PR diff and direct dependency impact reviewed."
  ]
}
```
<!-- END REPLAY_BUNDLE -->
