# Independent PR592 node-state fallback review

Public review: https://github.com/postfiatorg/postfiatl1v2/pull/592#pullrequestreview-6227630673

Implementation and upstream regression tests: bradsbots. Independent review and original controls: citadelculture.
Base: `7cccb4cc23ec222129bb63258c6141e85f767807`. Head: `6f52015f25ba401f48a286cf32f5910362614a84`.
Both changed files were read; source manifest hashes the downloaded public package and framing references, not a claim that every unchanged module was audited. Source was not patched. For the red run an isolated base copy receives only the byte-identical new head test. The imported package's JSON schema asset is included.

## Results

| Run | Result | Exit |
| --- | --- | --- |
| Unchanged base doctor tests | 5 passed | 0 |
| Unchanged head doctor tests | 7 passed | 0 |
| Head node-state tests on isolated base | 1 passed, 1 expected failure: None != validator-3 | 1 |
| Original base controls | 11 passed, 6 parser-only methods skipped | 0 |
| Original head controls | 17 passed | 0 |

The original subprocess node uses synthetic fixtures only. Its failed status exit is 23; the actual doctor returns 1, with false overall readiness even after diagnostic identity recovery. Host service availability and Git metadata are stubbed only in the original harness, leaving actual parser, subprocess invocation, mappings, report and aggregate logic active. Real systemd, a real node, actual MAC verification, full repository tests and Rust build were not executed.

The first attempt had an incomplete extracted package (missing operation_schemas.json), yielding import errors, including in the supposed red run. That attempt is NOT counted as the baseline reproduction. Its first full error transcript and all initial numeric exits are embedded separately. The public pinned asset was restored and all final runs completed as shown above. The observed malformed-node-id TypeError occurs for plain untagged input in base and head, so it is documented as pre-existing, not a new blocking finding.

Execution environment: Python 3.13.0, macOS. Exact commands and separate stdout/stderr appear below. Only local directory/interpreter paths are normalized to `<review-root>`, `<temporary-root>` and `python3`; assertion lines, timing, errors and numeric exits are retained. Empty stdout files are intentionally empty.

## Replay from this downloaded report

Save this report as REPORT.md in a clean writable directory. Extract its delimited files with the following standard-library command. This validates embedded SHA256 checksums before running the published replay; replay downloads only pinned public sources, verifies source byte counts and hashes, then runs offline synthetic tests. It checks the exact expected regression text, test counts and exits, rather than treating every exit 1 as a successful reproduction.

```sh
python3 - <<'EXTRACT'
import hashlib,json,re
from pathlib import Path
report=Path('REPORT.md').read_text()
for name,body in re.findall(r'<!-- FILE: ([^\n]+) -->\n````[^\n]*\n(.*?)\n````\n<!-- END FILE -->',report,re.S):
    path=Path(name)
    assert not path.is_absolute() and '..' not in path.parts
    path.parent.mkdir(parents=True,exist_ok=True)
    path.write_text(body)
for name,expected in json.loads(Path('checksums.json').read_text()).items():
    assert hashlib.sha256(Path(name).read_bytes()).hexdigest()==expected,name
print('Embedded checksums verified')
EXTRACT
python3 replay.py
```

A successful replay ends `REPLAY PASS: expected regression reproduced; unchanged tests and original controls verified`. No claim of production health, merge approval or authorship of the fix follows from these tests.

## Embedded evidence

### REVIEW.md

<!-- FILE: REVIEW.md -->
````text
Independent whole-PR review at head `6f52015f25ba401f48a286cf32f5910362614a84`, base `7cccb4cc23ec222129bb63258c6141e85f767807`. Implementation and the two upstream regression tests belong to **bradsbots**; my contribution is this review and original offline controls.

**Verdict: no new blocking defect found within this diagnostic fallback's stated scope.** I read both changed files and traced the storage framing, status precedence, service/log lookup, registry lookup and aggregate readiness paths.

- The [new parser](https://github.com/postfiatorg/postfiatl1v2/blob/6f52015f25ba401f48a286cf32f5910362614a84/scripts/testnet-validator-doctor#L92-L100) accepts the lower-hex final trailer emitted by [write_node_state](https://github.com/postfiatorg/postfiatl1v2/blob/6f52015f25ba401f48a286cf32f5910362614a84/crates/storage/src/lib.rs#L474-L482) and [write_json_with_mac](https://github.com/postfiatorg/postfiatl1v2/blob/6f52015f25ba401f48a286cf32f5910362614a84/crates/storage/src/lib.rs#L1028-L1035). Malformed trailers remain JSON failures. LF, CRLF, no final newline and extra trailing newlines passed original parser controls.
- Actual `main()` with a synthetic subprocess node reproduces the base failure and restores service names, mapped log lines and registry membership on head. The stub status exits **23** with a synthetic integrity error. Both versions retain `status_unavailable`, false `status_running`, false `validator_ok`, false overall readiness and doctor exit **1**. A successful status retains precedence over conflicting or malformed fallback data at [lines 611–621](https://github.com/postfiatorg/postfiatl1v2/blob/6f52015f25ba401f48a286cf32f5910362614a84/scripts/testnet-validator-doctor#L611-L621).
- **Trailer parsing is not MAC verification.** A syntactically valid all-zero fake tag is accepted for this diagnostic ID. Actual authenticity remains the [storage verifier's](https://github.com/postfiatorg/postfiatl1v2/blob/6f52015f25ba401f48a286cf32f5910362614a84/crates/storage/src/lib.rs#L1047-L1066) responsibility. The Rust splitter and Cobalt reader are related implementations, not byte-for-byte identical validation rules; this reader matches the normal writer output.
- One pre-existing schema-hardening limitation: an untagged JSON `node_id` containing a nonempty list raises `TypeError: unhashable type: 'list'` in downstream lookup on **both base and head**. This is not a new PR regression or a valid node-written state. Missing IDs, nonobject JSON and malformed syntax remain unavailable rather than healthy in the tested cases. The registry reader is unchanged and still rejects trailer-tagged registry JSON.

Reproduced on macOS/Python 3.13: unchanged focused base **5/5**, head **7/7**; the two new tests transplanted unchanged onto an isolated base copy give **one pass, one expected failure** (`None != 'validator-3'`, exit 1). Original suite: head **17/17**; base **11 passed, 6 skipped** because the new parser does not exist there. Source files are hashed and a complete replay packet is being published.

Limits: synthetic data only; host systemctl/journalctl availability and Git metadata are stubbed in original controls. No real validator/service, production access, signing, deployment, live MAC validation, full Python suite or Rust build. Initial partial-source extraction lacked the public package's `operation_schemas.json`; that import failure was retained, the actual pinned asset was restored, and all reported final runs used the corrected source set. A passing harness is not production readiness or a merge approval.

````
<!-- END FILE -->

### review-proof.json

<!-- FILE: review-proof.json -->
````json
{
  "reviewId": 6227630673,
  "state": "COMMENTED",
  "commit_id": "6f52015f25ba401f48a286cf32f5910362614a84",
  "url": "https://github.com/postfiatorg/postfiatl1v2/pull/592#pullrequestreview-6227630673",
  "body": "Independent whole-PR review at head `6f52015f25ba401f48a286cf32f5910362614a84`, base `7cccb4cc23ec222129bb63258c6141e85f767807`. Implementation and the two upstream regression tests belong to **bradsbots**; my contribution is this review and original offline controls.\n\n**Verdict: no new blocking defect found within this diagnostic fallback's stated scope.** I read both changed files and traced the storage framing, status precedence, service/log lookup, registry lookup and aggregate readiness paths.\n\n- The [new parser](https://github.com/postfiatorg/postfiatl1v2/blob/6f52015f25ba401f48a286cf32f5910362614a84/scripts/testnet-validator-doctor#L92-L100) accepts the lower-hex final trailer emitted by [write_node_state](https://github.com/postfiatorg/postfiatl1v2/blob/6f52015f25ba401f48a286cf32f5910362614a84/crates/storage/src/lib.rs#L474-L482) and [write_json_with_mac](https://github.com/postfiatorg/postfiatl1v2/blob/6f52015f25ba401f48a286cf32f5910362614a84/crates/storage/src/lib.rs#L1028-L1035). Malformed trailers remain JSON failures. LF, CRLF, no final newline and extra trailing newlines passed original parser controls.\n- Actual `main()` with a synthetic subprocess node reproduces the base failure and restores service names, mapped log lines and registry membership on head. The stub status exits **23** with a synthetic integrity error. Both versions retain `status_unavailable`, false `status_running`, false `validator_ok`, false overall readiness and doctor exit **1**. A successful status retains precedence over conflicting or malformed fallback data at [lines 611–621](https://github.com/postfiatorg/postfiatl1v2/blob/6f52015f25ba401f48a286cf32f5910362614a84/scripts/testnet-validator-doctor#L611-L621).\n- **Trailer parsing is not MAC verification.** A syntactically valid all-zero fake tag is accepted for this diagnostic ID. Actual authenticity remains the [storage verifier's](https://github.com/postfiatorg/postfiatl1v2/blob/6f52015f25ba401f48a286cf32f5910362614a84/crates/storage/src/lib.rs#L1047-L1066) responsibility. The Rust splitter and Cobalt reader are related implementations, not byte-for-byte identical validation rules; this reader matches the normal writer output.\n- One pre-existing schema-hardening limitation: an untagged JSON `node_id` containing a nonempty list raises `TypeError: unhashable type: 'list'` in downstream lookup on **both base and head**. This is not a new PR regression or a valid node-written state. Missing IDs, nonobject JSON and malformed syntax remain unavailable rather than healthy in the tested cases. The registry reader is unchanged and still rejects trailer-tagged registry JSON.\n\nReproduced on macOS/Python 3.13: unchanged focused base **5/5**, head **7/7**; the two new tests transplanted unchanged onto an isolated base copy give **one pass, one expected failure** (`None != 'validator-3'`, exit 1). Original suite: head **17/17**; base **11 passed, 6 skipped** because the new parser does not exist there. Source files are hashed and a complete replay packet is being published.\n\nLimits: synthetic data only; host systemctl/journalctl availability and Git metadata are stubbed in original controls. No real validator/service, production access, signing, deployment, live MAC validation, full Python suite or Rust build. Initial partial-source extraction lacked the public package's `operation_schemas.json`; that import failure was retained, the actual pinned asset was restored, and all reported final runs used the corrected source set. A passing harness is not production readiness or a merge approval.\n",
  "submitted_at": "2026-12-07T18:52:06Z",
  "author": "citadelculture"
}

````
<!-- END FILE -->

### source-manifest.json

<!-- FILE: source-manifest.json -->
````json
[
  {
    "variant": "base",
    "path": "crates/storage/src/integrity.rs",
    "bytes": 14403,
    "sha256": "a0534e587da7f5734ead61507b21ddce97d482e1624969adbcfd2d7fdb1aaa00",
    "gitBlobSha1": "83124e1fc900077e4ef7a25c8c987a335f74ac87",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/7cccb4cc23ec222129bb63258c6141e85f767807/crates/storage/src/integrity.rs"
  },
  {
    "variant": "base",
    "path": "crates/storage/src/lib.rs",
    "bytes": 180684,
    "sha256": "41c076d042af04c74df7c69d28142056e79703c1e4c55f471bf5a54af91e6f31",
    "gitBlobSha1": "01f437b7370a9956e5c00dc7bad5a7a0199399bb",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/7cccb4cc23ec222129bb63258c6141e85f767807/crates/storage/src/lib.rs"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/__init__.py",
    "bytes": 5367,
    "sha256": "ce029874b666e0c16f7077a96569d4aed82bee38dae023d6e79fb84fa2609ac9",
    "gitBlobSha1": "de89e1efb9985a8852f73fb05c21eb6abdb37800",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/7cccb4cc23ec222129bb63258c6141e85f767807/python/postfiat_rpc/__init__.py"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/__main__.py",
    "bytes": 27209,
    "sha256": "7a239f32d0e61e3d0d1911ab48934ebff7fd2c05af99f0254a52096eb2f9dd49",
    "gitBlobSha1": "b89081d9c14864bbb200bcbfa70e046bc9d81d23",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/7cccb4cc23ec222129bb63258c6141e85f767807/python/postfiat_rpc/__main__.py"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/address.py",
    "bytes": 3948,
    "sha256": "aec1200c7e27b32e236f8ef7fd489a99d3787a0fd77ceb4dfc277da0cf78ef90",
    "gitBlobSha1": "acf306c5f10e27472c72b8ec62e7c4928d47e756",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/7cccb4cc23ec222129bb63258c6141e85f767807/python/postfiat_rpc/address.py"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/basis_policy.py",
    "bytes": 4877,
    "sha256": "24c7470c96d6da4d2bc76a1674654613fe0086e044cf4c6e90ebe181d8eca19d",
    "gitBlobSha1": "ac08c6759b102f1b3b01a996258e85ca4f93dd69",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/7cccb4cc23ec222129bb63258c6141e85f767807/python/postfiat_rpc/basis_policy.py"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/client.py",
    "bytes": 176056,
    "sha256": "0ee9380e50bed02b81ec44c436bdf889217c2b04177b867dca4bf8778bb0de1d",
    "gitBlobSha1": "3609062c9adb97d0eace161fd0e791b022320825",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/7cccb4cc23ec222129bb63258c6141e85f767807/python/postfiat_rpc/client.py"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/cobalt.py",
    "bytes": 92921,
    "sha256": "f51b6898e90e47302d7976b113d7665ef9d6c3354bf689a100bc2328b8c36ad8",
    "gitBlobSha1": "7d2061189a03315932a6a5cb4bcb663ac5405ebd",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/7cccb4cc23ec222129bb63258c6141e85f767807/python/postfiat_rpc/cobalt.py"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/cobalt_ui.py",
    "bytes": 37745,
    "sha256": "9f165ec0d73b71069fcd282d9c10a7efa4f04a0c623967466b29bd3580f9fa17",
    "gitBlobSha1": "d40c0031e972111231bb80d093288a54e60c0810",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/7cccb4cc23ec222129bb63258c6141e85f767807/python/postfiat_rpc/cobalt_ui.py"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/compact_votes.py",
    "bytes": 4993,
    "sha256": "6d588c845113406a2d6d65492853aaa3f622aa3727b394ca36859dfdd2106c1b",
    "gitBlobSha1": "a4a2163e5e3f23f549aeac37ae847aa5e06ff452",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/7cccb4cc23ec222129bb63258c6141e85f767807/python/postfiat_rpc/compact_votes.py"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/external_lane_watcher.py",
    "bytes": 96210,
    "sha256": "36670dcb8a06ba6d6818fe9623c5f62fb46b61e8716c05ae91971d218551f8f5",
    "gitBlobSha1": "a081b98091345750219a04f2bf054b9c71448270",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/7cccb4cc23ec222129bb63258c6141e85f767807/python/postfiat_rpc/external_lane_watcher.py"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/fastpay_fence_status.py",
    "bytes": 17869,
    "sha256": "a31e45007c273a34b7886eb2f536e42eeef68f906c97b5bcb7bd190f4388694e",
    "gitBlobSha1": "60c45c8007f3cf2e186c068b3397a53318546a48",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/7cccb4cc23ec222129bb63258c6141e85f767807/python/postfiat_rpc/fastpay_fence_status.py"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/genesis_registry.py",
    "bytes": 33321,
    "sha256": "c1a9ad14b43313a85772e770698be0c88f9d114295e69fe2f0f1982578807182",
    "gitBlobSha1": "427bfcad39257361424e065c0eb8dbec43bcaec0",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/7cccb4cc23ec222129bb63258c6141e85f767807/python/postfiat_rpc/genesis_registry.py"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/hyperliquid.py",
    "bytes": 7190,
    "sha256": "567355fa4ebb670f5124572c902425eea7166e10570273180ea1a19fc20358cf",
    "gitBlobSha1": "c1fe68ee78b74109abee4c32265ea80f9d4dbd96",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/7cccb4cc23ec222129bb63258c6141e85f767807/python/postfiat_rpc/hyperliquid.py"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/institution_reputation.py",
    "bytes": 4062,
    "sha256": "d087cace51b79ab7ad74d02826eed1f68a5f11b4c93f8162e3de07913fe3d1da",
    "gitBlobSha1": "aab06185abcae9e144f8e481c3fb586c85d674cb",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/7cccb4cc23ec222129bb63258c6141e85f767807/python/postfiat_rpc/institution_reputation.py"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/latency.py",
    "bytes": 37341,
    "sha256": "810ee218b751b834d5036770f7576a1a3bbcd5a8b7f52fb7733456ff0f1b3761",
    "gitBlobSha1": "846735ffb2df3980d07e0c220f40dfd351bd8b66",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/7cccb4cc23ec222129bb63258c6141e85f767807/python/postfiat_rpc/latency.py"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/message_protocol.py",
    "bytes": 93338,
    "sha256": "5353e261ea970b55aa8be5c5db90e7bb4bb807068149b5685ee6cca586d887b0",
    "gitBlobSha1": "d9d1ab1d02a182a1b536dd542cc2a091cba837ab",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/7cccb4cc23ec222129bb63258c6141e85f767807/python/postfiat_rpc/message_protocol.py"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/navcoin.py",
    "bytes": 12599,
    "sha256": "743a58698416d8d01b3362dbccea3aacc70d25e0af3c110a16956945af7302cb",
    "gitBlobSha1": "a23ca75b2f414bde7292d9708cb2c2808cf0f65a",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/7cccb4cc23ec222129bb63258c6141e85f767807/python/postfiat_rpc/navcoin.py"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/persistent_client.py",
    "bytes": 4884,
    "sha256": "0ccde36595be8dffbe8b9e17a8ae3437aa2eac32b9393526fc26752424a8d041",
    "gitBlobSha1": "1d3ff726db6b3b53ec48301bd956d7687295faa0",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/7cccb4cc23ec222129bb63258c6141e85f767807/python/postfiat_rpc/persistent_client.py"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/pft_token.py",
    "bytes": 12905,
    "sha256": "bd7205ca95ee84c08a17a94fb17416929ed51864dce05cd40fac5819f328cf8e",
    "gitBlobSha1": "60451d06d931795584c1ec26cc59e44ae5333dda",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/7cccb4cc23ec222129bb63258c6141e85f767807/python/postfiat_rpc/pft_token.py"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/pft_token_ui.py",
    "bytes": 5580,
    "sha256": "4fad920b9bd9d766b2b98114af10e5dd0b9f73a999ff14d00b6ad0546e0f54f7",
    "gitBlobSha1": "1ae5e5915a2365522569e0181e51d7f996cf6df1",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/7cccb4cc23ec222129bb63258c6141e85f767807/python/postfiat_rpc/pft_token_ui.py"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/pftl_transfer.py",
    "bytes": 19918,
    "sha256": "587898e4f777c2311f84c899f3edc3e4a3ceb728deb3274ad2fb08ee503bdf55",
    "gitBlobSha1": "3c81d34721b8d8dc9ada07f59178d4e22ce2b85b",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/7cccb4cc23ec222129bb63258c6141e85f767807/python/postfiat_rpc/pftl_transfer.py"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/placement_preflight.py",
    "bytes": 20535,
    "sha256": "13458da1e719edbfe1ae8db922090131885cdc36f42e0cc3a4901a103c608143",
    "gitBlobSha1": "8c721190d36eff15bb4d161b3210dceaed7ab599",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/7cccb4cc23ec222129bb63258c6141e85f767807/python/postfiat_rpc/placement_preflight.py"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/pq_browser.py",
    "bytes": 31937,
    "sha256": "27ae7d464cf63e05135885ceb0f0ed3a45d5110ca76778580962a9ad437d8b53",
    "gitBlobSha1": "f2162ad89b3aaee83469ae519f0603069b857c7c",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/7cccb4cc23ec222129bb63258c6141e85f767807/python/postfiat_rpc/pq_browser.py"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/pq_wallet.py",
    "bytes": 14613,
    "sha256": "76de3960af01cf101fc9a3fb05ad3261d16285da1a22742d6383cb92cdca3026",
    "gitBlobSha1": "8419e0f1e7c4500db7c92f2ce7e877839e8c7945",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/7cccb4cc23ec222129bb63258c6141e85f767807/python/postfiat_rpc/pq_wallet.py"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/private_path_ui.py",
    "bytes": 14607,
    "sha256": "c338c1b1d5a5d5039e5944773c2706d112bd39442e6ef4d236f2061dbb84f7b3",
    "gitBlobSha1": "4ace22ffc3122354bfe51e5c43c61a9e1bf92b9c",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/7cccb4cc23ec222129bb63258c6141e85f767807/python/postfiat_rpc/private_path_ui.py"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/rpc_probe.py",
    "bytes": 7315,
    "sha256": "b1d51745b8e0f5e63d0f48e32512e189f8251f95fd3627f8355e3d7ac9f2f9bf",
    "gitBlobSha1": "d82894c46d00f7fc2b87bf1fed76bd38830569d2",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/7cccb4cc23ec222129bb63258c6141e85f767807/python/postfiat_rpc/rpc_probe.py"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/solana.py",
    "bytes": 5291,
    "sha256": "1b06b3484f000f9cc5152ef4f846d4dba9e663b41e3c464e646b7c6e78fa127a",
    "gitBlobSha1": "80acdd0ba439f572bc6788bd31d64d0874ff5933",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/7cccb4cc23ec222129bb63258c6141e85f767807/python/postfiat_rpc/solana.py"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/storage_scaling.py",
    "bytes": 196866,
    "sha256": "a9618872a8c250c31ff1a3e24bdbcabd4eb1bcf0c9efd4439f18672cb2f39a62",
    "gitBlobSha1": "34e767832a38dc6be13bf4759032c7bc094b1a0f",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/7cccb4cc23ec222129bb63258c6141e85f767807/python/postfiat_rpc/storage_scaling.py"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/tasknode_unl.py",
    "bytes": 19809,
    "sha256": "ba92eccd04bfd20e051183e0c72a6148071a0b519c626048a2607f76ec4b7526",
    "gitBlobSha1": "1229a9ceaddd5681d45d4cbee44795502ce0357f",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/7cccb4cc23ec222129bb63258c6141e85f767807/python/postfiat_rpc/tasknode_unl.py"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/tasknode_unl_accountability.py",
    "bytes": 17377,
    "sha256": "ae2e7f25ff01458ab69ab64db79cc8322f9ecf8ef52ef94d38db86bb47d16863",
    "gitBlobSha1": "3521234a321f8afc1ff32ac7d30cc365e0ca90c3",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/7cccb4cc23ec222129bb63258c6141e85f767807/python/postfiat_rpc/tasknode_unl_accountability.py"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/tasknode_unl_binding.py",
    "bytes": 58680,
    "sha256": "d65740b776138b39a0c3953df3482b391fdecad615f18915f8a42646f7e76457",
    "gitBlobSha1": "f0ed889821007dcc51bc853eadc750da00324d93",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/7cccb4cc23ec222129bb63258c6141e85f767807/python/postfiat_rpc/tasknode_unl_binding.py"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/tasknode_unl_churn.py",
    "bytes": 31454,
    "sha256": "1b5d1546eb8e531ac9b0d44da5643e002d9ffb69fea24927ae365aa65e138e36",
    "gitBlobSha1": "919e622bb70480d14fc1d8ba223b2f534b740789",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/7cccb4cc23ec222129bb63258c6141e85f767807/python/postfiat_rpc/tasknode_unl_churn.py"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/tasknode_unl_edges.py",
    "bytes": 41230,
    "sha256": "7419edf3e5ba4b548bcc27ebae525e60f053bf1c1e8159f33475abd063b84c30",
    "gitBlobSha1": "7a06a9c94fd0189777b60c630df2a66467f78093",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/7cccb4cc23ec222129bb63258c6141e85f767807/python/postfiat_rpc/tasknode_unl_edges.py"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/tasknode_unl_policy.py",
    "bytes": 78594,
    "sha256": "f3d3992a58c86f2ef60d32c185971befdb79afa86c0da5a6e52aa900f0a87481",
    "gitBlobSha1": "69249de96d18f64ecafcf90d6c33cafde36d6092",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/7cccb4cc23ec222129bb63258c6141e85f767807/python/postfiat_rpc/tasknode_unl_policy.py"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/tasknode_unl_schema.py",
    "bytes": 9591,
    "sha256": "d73523d50cb0aebebae72faa2ecaa884b24fdece179c712ac37c521b6df11d24",
    "gitBlobSha1": "748bb80530ef28f27fdb34886906b8e11fdd1042",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/7cccb4cc23ec222129bb63258c6141e85f767807/python/postfiat_rpc/tasknode_unl_schema.py"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/tasknode_unl_trust_graph.py",
    "bytes": 24777,
    "sha256": "4566ce406fd2764a5921805f6407ffbe65113bf736f5e86482b6b78fd2aace1d",
    "gitBlobSha1": "2b6a48974e82270268efedf2a0559e3b51ddb54c",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/7cccb4cc23ec222129bb63258c6141e85f767807/python/postfiat_rpc/tasknode_unl_trust_graph.py"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/tasknode_unl_v2.py",
    "bytes": 26495,
    "sha256": "d00280258db66745dc7e022a5d800d3d6bb60a3bb111b5b3f18b55afd088934b",
    "gitBlobSha1": "a20a355e5e834463699b22339c5bfa6f5eb6d72f",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/7cccb4cc23ec222129bb63258c6141e85f767807/python/postfiat_rpc/tasknode_unl_v2.py"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/tasknode_unl_v2_evidence.py",
    "bytes": 55816,
    "sha256": "b4208029e80d05a8e5bd4200fa7516c2633faa0954ba06c29a21d42fae514aa1",
    "gitBlobSha1": "659dc3b9a8c6f99d2d5e87e2532945b421af7189",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/7cccb4cc23ec222129bb63258c6141e85f767807/python/postfiat_rpc/tasknode_unl_v2_evidence.py"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/tasknode_unl_v2_policy.py",
    "bytes": 54355,
    "sha256": "7b3332e34bdc87826c87dc73bed4a9406a8a9df99cfeac24a3b5aa4f9c89c999",
    "gitBlobSha1": "c30b14be925e524eb9af2f4de62aa21219c86416",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/7cccb4cc23ec222129bb63258c6141e85f767807/python/postfiat_rpc/tasknode_unl_v2_policy.py"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/tasknode_unl_v2_schema.py",
    "bytes": 8906,
    "sha256": "6a058048012b166fca6f4dbe57defbe64bab8b0eee1087aa2312080228617ae4",
    "gitBlobSha1": "65549ce73d58e99a6abdab361d7562b2d8488ba8",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/7cccb4cc23ec222129bb63258c6141e85f767807/python/postfiat_rpc/tasknode_unl_v2_schema.py"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/tasknode_unl_work_digest.py",
    "bytes": 39331,
    "sha256": "f98d0f44b1e9b7c378b621e66147055e4dbcbeeb92b59603f103ee605defed30",
    "gitBlobSha1": "a2514288b0b1e05393e9bde61bb809f02c6bf7fe",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/7cccb4cc23ec222129bb63258c6141e85f767807/python/postfiat_rpc/tasknode_unl_work_digest.py"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/testnet_path.py",
    "bytes": 18431,
    "sha256": "953b20524c608cb0dc14d3c8c40716306d4ec85fa78f5b2ccc97170369d9414d",
    "gitBlobSha1": "73ee710689d6685cae10d7ae06714a152e019cdc",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/7cccb4cc23ec222129bb63258c6141e85f767807/python/postfiat_rpc/testnet_path.py"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/transaction_matrix.py",
    "bytes": 21643,
    "sha256": "4e2230a900ae887f145da38988421835db6781db0398743fc67c4d5f6f89dd41",
    "gitBlobSha1": "189bc60b7c03f268b48a8cd9fb79b89730df2f9c",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/7cccb4cc23ec222129bb63258c6141e85f767807/python/postfiat_rpc/transaction_matrix.py"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/transparent_swap_latency.py",
    "bytes": 27445,
    "sha256": "45440a5736d4cf89b3972e9026020ac1a0813678bd6e2e8678d91d6f20de7815",
    "gitBlobSha1": "c8c489f34a3fbbe69752764efc2a52febcdf184b",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/7cccb4cc23ec222129bb63258c6141e85f767807/python/postfiat_rpc/transparent_swap_latency.py"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/validator_entry_profile.py",
    "bytes": 10278,
    "sha256": "18191847385dc2f52b9479e9a6e822b43e4866b6570704e8239b47f594bcff00",
    "gitBlobSha1": "8e3fde80b511b9919b35b3c8664c58fc7b86281e",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/7cccb4cc23ec222129bb63258c6141e85f767807/python/postfiat_rpc/validator_entry_profile.py"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/vote_reliability.py",
    "bytes": 15178,
    "sha256": "1a6afe36705ea222b23b2ca2707c8c2efafec92a3c9653131781b916e09de7fb",
    "gitBlobSha1": "9a3df699be78f6b44fd6d4e0d7a7cb5238efdc5d",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/7cccb4cc23ec222129bb63258c6141e85f767807/python/postfiat_rpc/vote_reliability.py"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/wallet.py",
    "bytes": 212667,
    "sha256": "08b8d70c5c3f480ad57c87bb318615a51d15ef053ccf95eb6dc72ca362dc3e4a",
    "gitBlobSha1": "9a34b092b107c8dc854fb9be6df9c7cd7429d3a8",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/7cccb4cc23ec222129bb63258c6141e85f767807/python/postfiat_rpc/wallet.py"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/wan_preflight.py",
    "bytes": 15296,
    "sha256": "b0da33a28a0f89cef5a87bc211a49150062665b05b9703bf51d35c82c85c43d9",
    "gitBlobSha1": "4041c05ff82cdcbbd2496b9897072a2277484e52",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/7cccb4cc23ec222129bb63258c6141e85f767807/python/postfiat_rpc/wan_preflight.py"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/yolo_target.py",
    "bytes": 9444,
    "sha256": "7df1131a694a32b50477b2dab418d64f534cf9f18aadd558e71c1bc6ffe0d61b",
    "gitBlobSha1": "4c00b25d2579919bcad346a78df8630553055140",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/7cccb4cc23ec222129bb63258c6141e85f767807/python/postfiat_rpc/yolo_target.py"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/z3_composition.py",
    "bytes": 32244,
    "sha256": "053d5e057d36a3c4031b81cbac0d2823dd17312177ef56fbc78cd37b0a6a86a0",
    "gitBlobSha1": "a70e185b45920f9971229a78ffab181bfad42923",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/7cccb4cc23ec222129bb63258c6141e85f767807/python/postfiat_rpc/z3_composition.py"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/z3_cycle.py",
    "bytes": 36901,
    "sha256": "63bb0c3845afaf349fa8c07d4934b2c148bc7ffc044c18519b5b517d5d6ad1ce",
    "gitBlobSha1": "c9d5624595c251bc6e579247e2ddcdf93f935bed",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/7cccb4cc23ec222129bb63258c6141e85f767807/python/postfiat_rpc/z3_cycle.py"
  },
  {
    "variant": "base",
    "path": "python/tests/test_validator_doctor_latest_block.py",
    "bytes": 6594,
    "sha256": "8a44904beb781cf0d96b3724127bdd944581b808892122e90abbff8743b3ed06",
    "gitBlobSha1": "74c37a345eaabfd5a37837d4045b56f65076451a",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/7cccb4cc23ec222129bb63258c6141e85f767807/python/tests/test_validator_doctor_latest_block.py"
  },
  {
    "variant": "base",
    "path": "scripts/testnet-validator-doctor",
    "bytes": 44138,
    "sha256": "855bf656164afc6ec211f93d64daba1d5f3473e17a40ec6bff03bdc98eca7ec2",
    "gitBlobSha1": "1c8bc51ffc1ac49f15b5f1b09b59994704295b15",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/7cccb4cc23ec222129bb63258c6141e85f767807/scripts/testnet-validator-doctor"
  },
  {
    "variant": "head",
    "path": "crates/storage/src/integrity.rs",
    "bytes": 14403,
    "sha256": "a0534e587da7f5734ead61507b21ddce97d482e1624969adbcfd2d7fdb1aaa00",
    "gitBlobSha1": "83124e1fc900077e4ef7a25c8c987a335f74ac87",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/6f52015f25ba401f48a286cf32f5910362614a84/crates/storage/src/integrity.rs"
  },
  {
    "variant": "head",
    "path": "crates/storage/src/lib.rs",
    "bytes": 180684,
    "sha256": "41c076d042af04c74df7c69d28142056e79703c1e4c55f471bf5a54af91e6f31",
    "gitBlobSha1": "01f437b7370a9956e5c00dc7bad5a7a0199399bb",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/6f52015f25ba401f48a286cf32f5910362614a84/crates/storage/src/lib.rs"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/__init__.py",
    "bytes": 5367,
    "sha256": "ce029874b666e0c16f7077a96569d4aed82bee38dae023d6e79fb84fa2609ac9",
    "gitBlobSha1": "de89e1efb9985a8852f73fb05c21eb6abdb37800",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/6f52015f25ba401f48a286cf32f5910362614a84/python/postfiat_rpc/__init__.py"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/__main__.py",
    "bytes": 27209,
    "sha256": "7a239f32d0e61e3d0d1911ab48934ebff7fd2c05af99f0254a52096eb2f9dd49",
    "gitBlobSha1": "b89081d9c14864bbb200bcbfa70e046bc9d81d23",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/6f52015f25ba401f48a286cf32f5910362614a84/python/postfiat_rpc/__main__.py"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/address.py",
    "bytes": 3948,
    "sha256": "aec1200c7e27b32e236f8ef7fd489a99d3787a0fd77ceb4dfc277da0cf78ef90",
    "gitBlobSha1": "acf306c5f10e27472c72b8ec62e7c4928d47e756",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/6f52015f25ba401f48a286cf32f5910362614a84/python/postfiat_rpc/address.py"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/basis_policy.py",
    "bytes": 4877,
    "sha256": "24c7470c96d6da4d2bc76a1674654613fe0086e044cf4c6e90ebe181d8eca19d",
    "gitBlobSha1": "ac08c6759b102f1b3b01a996258e85ca4f93dd69",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/6f52015f25ba401f48a286cf32f5910362614a84/python/postfiat_rpc/basis_policy.py"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/client.py",
    "bytes": 176056,
    "sha256": "0ee9380e50bed02b81ec44c436bdf889217c2b04177b867dca4bf8778bb0de1d",
    "gitBlobSha1": "3609062c9adb97d0eace161fd0e791b022320825",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/6f52015f25ba401f48a286cf32f5910362614a84/python/postfiat_rpc/client.py"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/cobalt.py",
    "bytes": 92921,
    "sha256": "f51b6898e90e47302d7976b113d7665ef9d6c3354bf689a100bc2328b8c36ad8",
    "gitBlobSha1": "7d2061189a03315932a6a5cb4bcb663ac5405ebd",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/6f52015f25ba401f48a286cf32f5910362614a84/python/postfiat_rpc/cobalt.py"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/cobalt_ui.py",
    "bytes": 37745,
    "sha256": "9f165ec0d73b71069fcd282d9c10a7efa4f04a0c623967466b29bd3580f9fa17",
    "gitBlobSha1": "d40c0031e972111231bb80d093288a54e60c0810",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/6f52015f25ba401f48a286cf32f5910362614a84/python/postfiat_rpc/cobalt_ui.py"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/compact_votes.py",
    "bytes": 4993,
    "sha256": "6d588c845113406a2d6d65492853aaa3f622aa3727b394ca36859dfdd2106c1b",
    "gitBlobSha1": "a4a2163e5e3f23f549aeac37ae847aa5e06ff452",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/6f52015f25ba401f48a286cf32f5910362614a84/python/postfiat_rpc/compact_votes.py"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/external_lane_watcher.py",
    "bytes": 96210,
    "sha256": "36670dcb8a06ba6d6818fe9623c5f62fb46b61e8716c05ae91971d218551f8f5",
    "gitBlobSha1": "a081b98091345750219a04f2bf054b9c71448270",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/6f52015f25ba401f48a286cf32f5910362614a84/python/postfiat_rpc/external_lane_watcher.py"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/fastpay_fence_status.py",
    "bytes": 17869,
    "sha256": "a31e45007c273a34b7886eb2f536e42eeef68f906c97b5bcb7bd190f4388694e",
    "gitBlobSha1": "60c45c8007f3cf2e186c068b3397a53318546a48",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/6f52015f25ba401f48a286cf32f5910362614a84/python/postfiat_rpc/fastpay_fence_status.py"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/genesis_registry.py",
    "bytes": 33321,
    "sha256": "c1a9ad14b43313a85772e770698be0c88f9d114295e69fe2f0f1982578807182",
    "gitBlobSha1": "427bfcad39257361424e065c0eb8dbec43bcaec0",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/6f52015f25ba401f48a286cf32f5910362614a84/python/postfiat_rpc/genesis_registry.py"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/hyperliquid.py",
    "bytes": 7190,
    "sha256": "567355fa4ebb670f5124572c902425eea7166e10570273180ea1a19fc20358cf",
    "gitBlobSha1": "c1fe68ee78b74109abee4c32265ea80f9d4dbd96",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/6f52015f25ba401f48a286cf32f5910362614a84/python/postfiat_rpc/hyperliquid.py"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/institution_reputation.py",
    "bytes": 4062,
    "sha256": "d087cace51b79ab7ad74d02826eed1f68a5f11b4c93f8162e3de07913fe3d1da",
    "gitBlobSha1": "aab06185abcae9e144f8e481c3fb586c85d674cb",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/6f52015f25ba401f48a286cf32f5910362614a84/python/postfiat_rpc/institution_reputation.py"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/latency.py",
    "bytes": 37341,
    "sha256": "810ee218b751b834d5036770f7576a1a3bbcd5a8b7f52fb7733456ff0f1b3761",
    "gitBlobSha1": "846735ffb2df3980d07e0c220f40dfd351bd8b66",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/6f52015f25ba401f48a286cf32f5910362614a84/python/postfiat_rpc/latency.py"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/message_protocol.py",
    "bytes": 93338,
    "sha256": "5353e261ea970b55aa8be5c5db90e7bb4bb807068149b5685ee6cca586d887b0",
    "gitBlobSha1": "d9d1ab1d02a182a1b536dd542cc2a091cba837ab",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/6f52015f25ba401f48a286cf32f5910362614a84/python/postfiat_rpc/message_protocol.py"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/navcoin.py",
    "bytes": 12599,
    "sha256": "743a58698416d8d01b3362dbccea3aacc70d25e0af3c110a16956945af7302cb",
    "gitBlobSha1": "a23ca75b2f414bde7292d9708cb2c2808cf0f65a",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/6f52015f25ba401f48a286cf32f5910362614a84/python/postfiat_rpc/navcoin.py"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/persistent_client.py",
    "bytes": 4884,
    "sha256": "0ccde36595be8dffbe8b9e17a8ae3437aa2eac32b9393526fc26752424a8d041",
    "gitBlobSha1": "1d3ff726db6b3b53ec48301bd956d7687295faa0",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/6f52015f25ba401f48a286cf32f5910362614a84/python/postfiat_rpc/persistent_client.py"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/pft_token.py",
    "bytes": 12905,
    "sha256": "bd7205ca95ee84c08a17a94fb17416929ed51864dce05cd40fac5819f328cf8e",
    "gitBlobSha1": "60451d06d931795584c1ec26cc59e44ae5333dda",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/6f52015f25ba401f48a286cf32f5910362614a84/python/postfiat_rpc/pft_token.py"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/pft_token_ui.py",
    "bytes": 5580,
    "sha256": "4fad920b9bd9d766b2b98114af10e5dd0b9f73a999ff14d00b6ad0546e0f54f7",
    "gitBlobSha1": "1ae5e5915a2365522569e0181e51d7f996cf6df1",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/6f52015f25ba401f48a286cf32f5910362614a84/python/postfiat_rpc/pft_token_ui.py"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/pftl_transfer.py",
    "bytes": 19918,
    "sha256": "587898e4f777c2311f84c899f3edc3e4a3ceb728deb3274ad2fb08ee503bdf55",
    "gitBlobSha1": "3c81d34721b8d8dc9ada07f59178d4e22ce2b85b",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/6f52015f25ba401f48a286cf32f5910362614a84/python/postfiat_rpc/pftl_transfer.py"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/placement_preflight.py",
    "bytes": 20535,
    "sha256": "13458da1e719edbfe1ae8db922090131885cdc36f42e0cc3a4901a103c608143",
    "gitBlobSha1": "8c721190d36eff15bb4d161b3210dceaed7ab599",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/6f52015f25ba401f48a286cf32f5910362614a84/python/postfiat_rpc/placement_preflight.py"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/pq_browser.py",
    "bytes": 31937,
    "sha256": "27ae7d464cf63e05135885ceb0f0ed3a45d5110ca76778580962a9ad437d8b53",
    "gitBlobSha1": "f2162ad89b3aaee83469ae519f0603069b857c7c",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/6f52015f25ba401f48a286cf32f5910362614a84/python/postfiat_rpc/pq_browser.py"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/pq_wallet.py",
    "bytes": 14613,
    "sha256": "76de3960af01cf101fc9a3fb05ad3261d16285da1a22742d6383cb92cdca3026",
    "gitBlobSha1": "8419e0f1e7c4500db7c92f2ce7e877839e8c7945",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/6f52015f25ba401f48a286cf32f5910362614a84/python/postfiat_rpc/pq_wallet.py"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/private_path_ui.py",
    "bytes": 14607,
    "sha256": "c338c1b1d5a5d5039e5944773c2706d112bd39442e6ef4d236f2061dbb84f7b3",
    "gitBlobSha1": "4ace22ffc3122354bfe51e5c43c61a9e1bf92b9c",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/6f52015f25ba401f48a286cf32f5910362614a84/python/postfiat_rpc/private_path_ui.py"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/rpc_probe.py",
    "bytes": 7315,
    "sha256": "b1d51745b8e0f5e63d0f48e32512e189f8251f95fd3627f8355e3d7ac9f2f9bf",
    "gitBlobSha1": "d82894c46d00f7fc2b87bf1fed76bd38830569d2",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/6f52015f25ba401f48a286cf32f5910362614a84/python/postfiat_rpc/rpc_probe.py"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/solana.py",
    "bytes": 5291,
    "sha256": "1b06b3484f000f9cc5152ef4f846d4dba9e663b41e3c464e646b7c6e78fa127a",
    "gitBlobSha1": "80acdd0ba439f572bc6788bd31d64d0874ff5933",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/6f52015f25ba401f48a286cf32f5910362614a84/python/postfiat_rpc/solana.py"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/storage_scaling.py",
    "bytes": 196866,
    "sha256": "a9618872a8c250c31ff1a3e24bdbcabd4eb1bcf0c9efd4439f18672cb2f39a62",
    "gitBlobSha1": "34e767832a38dc6be13bf4759032c7bc094b1a0f",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/6f52015f25ba401f48a286cf32f5910362614a84/python/postfiat_rpc/storage_scaling.py"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/tasknode_unl.py",
    "bytes": 19809,
    "sha256": "ba92eccd04bfd20e051183e0c72a6148071a0b519c626048a2607f76ec4b7526",
    "gitBlobSha1": "1229a9ceaddd5681d45d4cbee44795502ce0357f",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/6f52015f25ba401f48a286cf32f5910362614a84/python/postfiat_rpc/tasknode_unl.py"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/tasknode_unl_accountability.py",
    "bytes": 17377,
    "sha256": "ae2e7f25ff01458ab69ab64db79cc8322f9ecf8ef52ef94d38db86bb47d16863",
    "gitBlobSha1": "3521234a321f8afc1ff32ac7d30cc365e0ca90c3",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/6f52015f25ba401f48a286cf32f5910362614a84/python/postfiat_rpc/tasknode_unl_accountability.py"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/tasknode_unl_binding.py",
    "bytes": 58680,
    "sha256": "d65740b776138b39a0c3953df3482b391fdecad615f18915f8a42646f7e76457",
    "gitBlobSha1": "f0ed889821007dcc51bc853eadc750da00324d93",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/6f52015f25ba401f48a286cf32f5910362614a84/python/postfiat_rpc/tasknode_unl_binding.py"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/tasknode_unl_churn.py",
    "bytes": 31454,
    "sha256": "1b5d1546eb8e531ac9b0d44da5643e002d9ffb69fea24927ae365aa65e138e36",
    "gitBlobSha1": "919e622bb70480d14fc1d8ba223b2f534b740789",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/6f52015f25ba401f48a286cf32f5910362614a84/python/postfiat_rpc/tasknode_unl_churn.py"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/tasknode_unl_edges.py",
    "bytes": 41230,
    "sha256": "7419edf3e5ba4b548bcc27ebae525e60f053bf1c1e8159f33475abd063b84c30",
    "gitBlobSha1": "7a06a9c94fd0189777b60c630df2a66467f78093",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/6f52015f25ba401f48a286cf32f5910362614a84/python/postfiat_rpc/tasknode_unl_edges.py"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/tasknode_unl_policy.py",
    "bytes": 78594,
    "sha256": "f3d3992a58c86f2ef60d32c185971befdb79afa86c0da5a6e52aa900f0a87481",
    "gitBlobSha1": "69249de96d18f64ecafcf90d6c33cafde36d6092",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/6f52015f25ba401f48a286cf32f5910362614a84/python/postfiat_rpc/tasknode_unl_policy.py"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/tasknode_unl_schema.py",
    "bytes": 9591,
    "sha256": "d73523d50cb0aebebae72faa2ecaa884b24fdece179c712ac37c521b6df11d24",
    "gitBlobSha1": "748bb80530ef28f27fdb34886906b8e11fdd1042",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/6f52015f25ba401f48a286cf32f5910362614a84/python/postfiat_rpc/tasknode_unl_schema.py"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/tasknode_unl_trust_graph.py",
    "bytes": 24777,
    "sha256": "4566ce406fd2764a5921805f6407ffbe65113bf736f5e86482b6b78fd2aace1d",
    "gitBlobSha1": "2b6a48974e82270268efedf2a0559e3b51ddb54c",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/6f52015f25ba401f48a286cf32f5910362614a84/python/postfiat_rpc/tasknode_unl_trust_graph.py"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/tasknode_unl_v2.py",
    "bytes": 26495,
    "sha256": "d00280258db66745dc7e022a5d800d3d6bb60a3bb111b5b3f18b55afd088934b",
    "gitBlobSha1": "a20a355e5e834463699b22339c5bfa6f5eb6d72f",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/6f52015f25ba401f48a286cf32f5910362614a84/python/postfiat_rpc/tasknode_unl_v2.py"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/tasknode_unl_v2_evidence.py",
    "bytes": 55816,
    "sha256": "b4208029e80d05a8e5bd4200fa7516c2633faa0954ba06c29a21d42fae514aa1",
    "gitBlobSha1": "659dc3b9a8c6f99d2d5e87e2532945b421af7189",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/6f52015f25ba401f48a286cf32f5910362614a84/python/postfiat_rpc/tasknode_unl_v2_evidence.py"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/tasknode_unl_v2_policy.py",
    "bytes": 54355,
    "sha256": "7b3332e34bdc87826c87dc73bed4a9406a8a9df99cfeac24a3b5aa4f9c89c999",
    "gitBlobSha1": "c30b14be925e524eb9af2f4de62aa21219c86416",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/6f52015f25ba401f48a286cf32f5910362614a84/python/postfiat_rpc/tasknode_unl_v2_policy.py"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/tasknode_unl_v2_schema.py",
    "bytes": 8906,
    "sha256": "6a058048012b166fca6f4dbe57defbe64bab8b0eee1087aa2312080228617ae4",
    "gitBlobSha1": "65549ce73d58e99a6abdab361d7562b2d8488ba8",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/6f52015f25ba401f48a286cf32f5910362614a84/python/postfiat_rpc/tasknode_unl_v2_schema.py"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/tasknode_unl_work_digest.py",
    "bytes": 39331,
    "sha256": "f98d0f44b1e9b7c378b621e66147055e4dbcbeeb92b59603f103ee605defed30",
    "gitBlobSha1": "a2514288b0b1e05393e9bde61bb809f02c6bf7fe",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/6f52015f25ba401f48a286cf32f5910362614a84/python/postfiat_rpc/tasknode_unl_work_digest.py"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/testnet_path.py",
    "bytes": 18431,
    "sha256": "953b20524c608cb0dc14d3c8c40716306d4ec85fa78f5b2ccc97170369d9414d",
    "gitBlobSha1": "73ee710689d6685cae10d7ae06714a152e019cdc",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/6f52015f25ba401f48a286cf32f5910362614a84/python/postfiat_rpc/testnet_path.py"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/transaction_matrix.py",
    "bytes": 21643,
    "sha256": "4e2230a900ae887f145da38988421835db6781db0398743fc67c4d5f6f89dd41",
    "gitBlobSha1": "189bc60b7c03f268b48a8cd9fb79b89730df2f9c",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/6f52015f25ba401f48a286cf32f5910362614a84/python/postfiat_rpc/transaction_matrix.py"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/transparent_swap_latency.py",
    "bytes": 27445,
    "sha256": "45440a5736d4cf89b3972e9026020ac1a0813678bd6e2e8678d91d6f20de7815",
    "gitBlobSha1": "c8c489f34a3fbbe69752764efc2a52febcdf184b",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/6f52015f25ba401f48a286cf32f5910362614a84/python/postfiat_rpc/transparent_swap_latency.py"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/validator_entry_profile.py",
    "bytes": 10278,
    "sha256": "18191847385dc2f52b9479e9a6e822b43e4866b6570704e8239b47f594bcff00",
    "gitBlobSha1": "8e3fde80b511b9919b35b3c8664c58fc7b86281e",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/6f52015f25ba401f48a286cf32f5910362614a84/python/postfiat_rpc/validator_entry_profile.py"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/vote_reliability.py",
    "bytes": 15178,
    "sha256": "1a6afe36705ea222b23b2ca2707c8c2efafec92a3c9653131781b916e09de7fb",
    "gitBlobSha1": "9a3df699be78f6b44fd6d4e0d7a7cb5238efdc5d",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/6f52015f25ba401f48a286cf32f5910362614a84/python/postfiat_rpc/vote_reliability.py"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/wallet.py",
    "bytes": 212667,
    "sha256": "08b8d70c5c3f480ad57c87bb318615a51d15ef053ccf95eb6dc72ca362dc3e4a",
    "gitBlobSha1": "9a34b092b107c8dc854fb9be6df9c7cd7429d3a8",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/6f52015f25ba401f48a286cf32f5910362614a84/python/postfiat_rpc/wallet.py"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/wan_preflight.py",
    "bytes": 15296,
    "sha256": "b0da33a28a0f89cef5a87bc211a49150062665b05b9703bf51d35c82c85c43d9",
    "gitBlobSha1": "4041c05ff82cdcbbd2496b9897072a2277484e52",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/6f52015f25ba401f48a286cf32f5910362614a84/python/postfiat_rpc/wan_preflight.py"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/yolo_target.py",
    "bytes": 9444,
    "sha256": "7df1131a694a32b50477b2dab418d64f534cf9f18aadd558e71c1bc6ffe0d61b",
    "gitBlobSha1": "4c00b25d2579919bcad346a78df8630553055140",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/6f52015f25ba401f48a286cf32f5910362614a84/python/postfiat_rpc/yolo_target.py"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/z3_composition.py",
    "bytes": 32244,
    "sha256": "053d5e057d36a3c4031b81cbac0d2823dd17312177ef56fbc78cd37b0a6a86a0",
    "gitBlobSha1": "a70e185b45920f9971229a78ffab181bfad42923",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/6f52015f25ba401f48a286cf32f5910362614a84/python/postfiat_rpc/z3_composition.py"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/z3_cycle.py",
    "bytes": 36901,
    "sha256": "63bb0c3845afaf349fa8c07d4934b2c148bc7ffc044c18519b5b517d5d6ad1ce",
    "gitBlobSha1": "c9d5624595c251bc6e579247e2ddcdf93f935bed",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/6f52015f25ba401f48a286cf32f5910362614a84/python/postfiat_rpc/z3_cycle.py"
  },
  {
    "variant": "head",
    "path": "python/tests/test_validator_doctor_latest_block.py",
    "bytes": 6594,
    "sha256": "8a44904beb781cf0d96b3724127bdd944581b808892122e90abbff8743b3ed06",
    "gitBlobSha1": "74c37a345eaabfd5a37837d4045b56f65076451a",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/6f52015f25ba401f48a286cf32f5910362614a84/python/tests/test_validator_doctor_latest_block.py"
  },
  {
    "variant": "head",
    "path": "python/tests/test_validator_doctor_node_state.py",
    "bytes": 3025,
    "sha256": "12454054d099307f50fd59beabbcfb2eda72aa46cb76ed50a96782b09085cd22",
    "gitBlobSha1": "43ecbf2c9f9149e4bee4d44ca53da12787d82635",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/6f52015f25ba401f48a286cf32f5910362614a84/python/tests/test_validator_doctor_node_state.py"
  },
  {
    "variant": "head",
    "path": "scripts/testnet-validator-doctor",
    "bytes": 44631,
    "sha256": "d1ed90a4c054243af481d2658ad9ab32cb1f87d461b7c0ef6c6f32d967c5b2fa",
    "gitBlobSha1": "e120832e7b6dccf54b585a6ee5df970e5abf4e40",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/6f52015f25ba401f48a286cf32f5910362614a84/scripts/testnet-validator-doctor"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/cobalt_ui_assets/app.js",
    "bytes": 12164,
    "sha256": "a1936ba1c8dbbef343587a18bb488c35473886f2712691940f6fe1569fdcc249",
    "gitBlobSha1": "9ec692cb4d9cc0e5de34854a0a6b4799e3bb0f8f",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/7cccb4cc23ec222129bb63258c6141e85f767807/python/postfiat_rpc/cobalt_ui_assets/app.js"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/cobalt_ui_assets/fonts/IBMPlexMono-Bold.ttf",
    "bytes": 137784,
    "sha256": "ac27abd6450a64dd94467580a02fe6235156d5b92f2926ebbc8e7489df64e0be",
    "gitBlobSha1": "17b406d221e7f27179344707bd543fb8470728ac",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/7cccb4cc23ec222129bb63258c6141e85f767807/python/postfiat_rpc/cobalt_ui_assets/fonts/IBMPlexMono-Bold.ttf"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/cobalt_ui_assets/fonts/IBMPlexMono-OFL.txt",
    "bytes": 4362,
    "sha256": "d741e57d5f865e294df801f96b7b5161a88b211df65887e4358d271c9fc5fb4f",
    "gitBlobSha1": "670c6c04ec17a19131aefbb47472a11c2a5d831c",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/7cccb4cc23ec222129bb63258c6141e85f767807/python/postfiat_rpc/cobalt_ui_assets/fonts/IBMPlexMono-OFL.txt"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/cobalt_ui_assets/fonts/IBMPlexMono-Regular.ttf",
    "bytes": 135580,
    "sha256": "6a3412f058c7d8dfd9170c41e85ade48e5156ecb89356110ca57a0a27734af46",
    "gitBlobSha1": "0c9770d5183ba60dc4350d3e011b782a320761ae",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/7cccb4cc23ec222129bb63258c6141e85f767807/python/postfiat_rpc/cobalt_ui_assets/fonts/IBMPlexMono-Regular.ttf"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/cobalt_ui_assets/fonts/RobotoCondensed-OFL.txt",
    "bytes": 4392,
    "sha256": "0b3098464626138c0e2b29b95239e9f27ffbe322c6256305852018d8a9587ede",
    "gitBlobSha1": "bafe4a2cfc075f9b2b178eea4a78ff32a7ed66f1",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/7cccb4cc23ec222129bb63258c6141e85f767807/python/postfiat_rpc/cobalt_ui_assets/fonts/RobotoCondensed-OFL.txt"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/cobalt_ui_assets/fonts/RobotoCondensed-Variable.ttf",
    "bytes": 371616,
    "sha256": "dace262afcee68a5276f200d8026c57221735c0118ab5fda8c2c0d3dc409a8d0",
    "gitBlobSha1": "221055572bc92e324d26337dee7b43b435e39fc8",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/7cccb4cc23ec222129bb63258c6141e85f767807/python/postfiat_rpc/cobalt_ui_assets/fonts/RobotoCondensed-Variable.ttf"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/cobalt_ui_assets/index.html",
    "bytes": 8939,
    "sha256": "ab76100f5629c5cdb0dc968b4db27edaa89dcf7136d59a57c20c77be1e63792e",
    "gitBlobSha1": "69320d4a002ac888c0f1061033e122692f38ac95",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/7cccb4cc23ec222129bb63258c6141e85f767807/python/postfiat_rpc/cobalt_ui_assets/index.html"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/cobalt_ui_assets/styles.css",
    "bytes": 13414,
    "sha256": "70da0ca1b468f1e17e4e4b1459663edc8d1a790baa8c337d1da868e67ac66540",
    "gitBlobSha1": "59c73df6e65fc35760cddb08c272bd9f00ed9c3c",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/7cccb4cc23ec222129bb63258c6141e85f767807/python/postfiat_rpc/cobalt_ui_assets/styles.css"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/operation_schemas.json",
    "bytes": 31279,
    "sha256": "81ad0305c471421382f2aaf9b62c355b30c2ebe8ce0cf9995606ada7f82d94ec",
    "gitBlobSha1": "5e68664bb897072cb2956fe39f5d9e19a2cbb0e1",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/7cccb4cc23ec222129bb63258c6141e85f767807/python/postfiat_rpc/operation_schemas.json"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/pft_token_ui_assets/app.js",
    "bytes": 2875,
    "sha256": "14c79a05c5e26081dce58830403608837baf5bca39899da82b005e3fe9450e0b",
    "gitBlobSha1": "1640bfb0dd19d1135169d495faaaca1b1d3e1a79",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/7cccb4cc23ec222129bb63258c6141e85f767807/python/postfiat_rpc/pft_token_ui_assets/app.js"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/pft_token_ui_assets/index.html",
    "bytes": 1521,
    "sha256": "b328d9eab4d9adb917adaf11292b8a1bc660a8134c34b26661ca8bada5db3a17",
    "gitBlobSha1": "cbd7a237a91c1d11d949ed59d3abc4711b9d15b0",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/7cccb4cc23ec222129bb63258c6141e85f767807/python/postfiat_rpc/pft_token_ui_assets/index.html"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/pft_token_ui_assets/styles.css",
    "bytes": 2511,
    "sha256": "c0806279b6b840d211640299f58e5d551b67ea4f24e034340e3e2a61ebf3a350",
    "gitBlobSha1": "5b1d52645f8a7230df7be8b5f604b5f29f6150ae",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/7cccb4cc23ec222129bb63258c6141e85f767807/python/postfiat_rpc/pft_token_ui_assets/styles.css"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/private_path_ui_assets/app.js",
    "bytes": 3007,
    "sha256": "7bd07457735e5c7e1b898874cc8d5346cbf8d0596aba9c29b079a7175fe3327b",
    "gitBlobSha1": "46b269f50b09f93a605a5210b9f9aacb10483f13",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/7cccb4cc23ec222129bb63258c6141e85f767807/python/postfiat_rpc/private_path_ui_assets/app.js"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/private_path_ui_assets/index.html",
    "bytes": 1318,
    "sha256": "60bd96357a619f8112e639234ee0904890125e407c3a2bd36c9a722c90b8bb47",
    "gitBlobSha1": "818fcd8c07f0193ecd3f31ed4a2bee04fd1278e5",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/7cccb4cc23ec222129bb63258c6141e85f767807/python/postfiat_rpc/private_path_ui_assets/index.html"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/private_path_ui_assets/styles.css",
    "bytes": 3365,
    "sha256": "cd91af932b3e005957845582233830beec7cbef1fa403b115072ac218d98a316",
    "gitBlobSha1": "3804fc7e51a4f40f633fec1ce4e1d35d6a224d0d",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/7cccb4cc23ec222129bb63258c6141e85f767807/python/postfiat_rpc/private_path_ui_assets/styles.css"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/proto/postfiat/governance/v1/packet.proto",
    "bytes": 13200,
    "sha256": "c47bfb87aef3a442e8c07e05a9d57320c49e4e6a5f6060faef09d7caccd377ed",
    "gitBlobSha1": "2e82e66134f893a81d01aead898476ad2cf79064",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/7cccb4cc23ec222129bb63258c6141e85f767807/python/postfiat_rpc/proto/postfiat/governance/v1/packet.proto"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/proto/postfiat/message/v1/message.proto",
    "bytes": 17327,
    "sha256": "db30ad9e7885b40b2a8ad7c635e7309ca7b3382e2cd94de6caff113897fa7a36",
    "gitBlobSha1": "f2084e75f81530a2a485aeed882b5af2cb24f60a",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/7cccb4cc23ec222129bb63258c6141e85f767807/python/postfiat_rpc/proto/postfiat/message/v1/message.proto"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/proto/postfiat/nft/v1/metadata.proto",
    "bytes": 8174,
    "sha256": "9fe0c3cc6eb43bcdc3dfac6dca3886127053a1e2d6c5aa7b81579be08f876990",
    "gitBlobSha1": "e3f8697791a4224f122c0a3109cdbe6ce75a6b58",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/7cccb4cc23ec222129bb63258c6141e85f767807/python/postfiat_rpc/proto/postfiat/nft/v1/metadata.proto"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/cobalt_ui_assets/app.js",
    "bytes": 12164,
    "sha256": "a1936ba1c8dbbef343587a18bb488c35473886f2712691940f6fe1569fdcc249",
    "gitBlobSha1": "9ec692cb4d9cc0e5de34854a0a6b4799e3bb0f8f",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/6f52015f25ba401f48a286cf32f5910362614a84/python/postfiat_rpc/cobalt_ui_assets/app.js"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/cobalt_ui_assets/fonts/IBMPlexMono-Bold.ttf",
    "bytes": 137784,
    "sha256": "ac27abd6450a64dd94467580a02fe6235156d5b92f2926ebbc8e7489df64e0be",
    "gitBlobSha1": "17b406d221e7f27179344707bd543fb8470728ac",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/6f52015f25ba401f48a286cf32f5910362614a84/python/postfiat_rpc/cobalt_ui_assets/fonts/IBMPlexMono-Bold.ttf"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/cobalt_ui_assets/fonts/IBMPlexMono-OFL.txt",
    "bytes": 4362,
    "sha256": "d741e57d5f865e294df801f96b7b5161a88b211df65887e4358d271c9fc5fb4f",
    "gitBlobSha1": "670c6c04ec17a19131aefbb47472a11c2a5d831c",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/6f52015f25ba401f48a286cf32f5910362614a84/python/postfiat_rpc/cobalt_ui_assets/fonts/IBMPlexMono-OFL.txt"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/cobalt_ui_assets/fonts/IBMPlexMono-Regular.ttf",
    "bytes": 135580,
    "sha256": "6a3412f058c7d8dfd9170c41e85ade48e5156ecb89356110ca57a0a27734af46",
    "gitBlobSha1": "0c9770d5183ba60dc4350d3e011b782a320761ae",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/6f52015f25ba401f48a286cf32f5910362614a84/python/postfiat_rpc/cobalt_ui_assets/fonts/IBMPlexMono-Regular.ttf"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/cobalt_ui_assets/fonts/RobotoCondensed-OFL.txt",
    "bytes": 4392,
    "sha256": "0b3098464626138c0e2b29b95239e9f27ffbe322c6256305852018d8a9587ede",
    "gitBlobSha1": "bafe4a2cfc075f9b2b178eea4a78ff32a7ed66f1",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/6f52015f25ba401f48a286cf32f5910362614a84/python/postfiat_rpc/cobalt_ui_assets/fonts/RobotoCondensed-OFL.txt"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/cobalt_ui_assets/fonts/RobotoCondensed-Variable.ttf",
    "bytes": 371616,
    "sha256": "dace262afcee68a5276f200d8026c57221735c0118ab5fda8c2c0d3dc409a8d0",
    "gitBlobSha1": "221055572bc92e324d26337dee7b43b435e39fc8",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/6f52015f25ba401f48a286cf32f5910362614a84/python/postfiat_rpc/cobalt_ui_assets/fonts/RobotoCondensed-Variable.ttf"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/cobalt_ui_assets/index.html",
    "bytes": 8939,
    "sha256": "ab76100f5629c5cdb0dc968b4db27edaa89dcf7136d59a57c20c77be1e63792e",
    "gitBlobSha1": "69320d4a002ac888c0f1061033e122692f38ac95",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/6f52015f25ba401f48a286cf32f5910362614a84/python/postfiat_rpc/cobalt_ui_assets/index.html"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/cobalt_ui_assets/styles.css",
    "bytes": 13414,
    "sha256": "70da0ca1b468f1e17e4e4b1459663edc8d1a790baa8c337d1da868e67ac66540",
    "gitBlobSha1": "59c73df6e65fc35760cddb08c272bd9f00ed9c3c",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/6f52015f25ba401f48a286cf32f5910362614a84/python/postfiat_rpc/cobalt_ui_assets/styles.css"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/operation_schemas.json",
    "bytes": 31279,
    "sha256": "81ad0305c471421382f2aaf9b62c355b30c2ebe8ce0cf9995606ada7f82d94ec",
    "gitBlobSha1": "5e68664bb897072cb2956fe39f5d9e19a2cbb0e1",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/6f52015f25ba401f48a286cf32f5910362614a84/python/postfiat_rpc/operation_schemas.json"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/pft_token_ui_assets/app.js",
    "bytes": 2875,
    "sha256": "14c79a05c5e26081dce58830403608837baf5bca39899da82b005e3fe9450e0b",
    "gitBlobSha1": "1640bfb0dd19d1135169d495faaaca1b1d3e1a79",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/6f52015f25ba401f48a286cf32f5910362614a84/python/postfiat_rpc/pft_token_ui_assets/app.js"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/pft_token_ui_assets/index.html",
    "bytes": 1521,
    "sha256": "b328d9eab4d9adb917adaf11292b8a1bc660a8134c34b26661ca8bada5db3a17",
    "gitBlobSha1": "cbd7a237a91c1d11d949ed59d3abc4711b9d15b0",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/6f52015f25ba401f48a286cf32f5910362614a84/python/postfiat_rpc/pft_token_ui_assets/index.html"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/pft_token_ui_assets/styles.css",
    "bytes": 2511,
    "sha256": "c0806279b6b840d211640299f58e5d551b67ea4f24e034340e3e2a61ebf3a350",
    "gitBlobSha1": "5b1d52645f8a7230df7be8b5f604b5f29f6150ae",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/6f52015f25ba401f48a286cf32f5910362614a84/python/postfiat_rpc/pft_token_ui_assets/styles.css"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/private_path_ui_assets/app.js",
    "bytes": 3007,
    "sha256": "7bd07457735e5c7e1b898874cc8d5346cbf8d0596aba9c29b079a7175fe3327b",
    "gitBlobSha1": "46b269f50b09f93a605a5210b9f9aacb10483f13",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/6f52015f25ba401f48a286cf32f5910362614a84/python/postfiat_rpc/private_path_ui_assets/app.js"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/private_path_ui_assets/index.html",
    "bytes": 1318,
    "sha256": "60bd96357a619f8112e639234ee0904890125e407c3a2bd36c9a722c90b8bb47",
    "gitBlobSha1": "818fcd8c07f0193ecd3f31ed4a2bee04fd1278e5",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/6f52015f25ba401f48a286cf32f5910362614a84/python/postfiat_rpc/private_path_ui_assets/index.html"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/private_path_ui_assets/styles.css",
    "bytes": 3365,
    "sha256": "cd91af932b3e005957845582233830beec7cbef1fa403b115072ac218d98a316",
    "gitBlobSha1": "3804fc7e51a4f40f633fec1ce4e1d35d6a224d0d",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/6f52015f25ba401f48a286cf32f5910362614a84/python/postfiat_rpc/private_path_ui_assets/styles.css"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/proto/postfiat/governance/v1/packet.proto",
    "bytes": 13200,
    "sha256": "c47bfb87aef3a442e8c07e05a9d57320c49e4e6a5f6060faef09d7caccd377ed",
    "gitBlobSha1": "2e82e66134f893a81d01aead898476ad2cf79064",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/6f52015f25ba401f48a286cf32f5910362614a84/python/postfiat_rpc/proto/postfiat/governance/v1/packet.proto"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/proto/postfiat/message/v1/message.proto",
    "bytes": 17327,
    "sha256": "db30ad9e7885b40b2a8ad7c635e7309ca7b3382e2cd94de6caff113897fa7a36",
    "gitBlobSha1": "f2084e75f81530a2a485aeed882b5af2cb24f60a",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/6f52015f25ba401f48a286cf32f5910362614a84/python/postfiat_rpc/proto/postfiat/message/v1/message.proto"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/proto/postfiat/nft/v1/metadata.proto",
    "bytes": 8174,
    "sha256": "9fe0c3cc6eb43bcdc3dfac6dca3886127053a1e2d6c5aa7b81579be08f876990",
    "gitBlobSha1": "e3f8697791a4224f122c0a3109cdbe6ce75a6b58",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/6f52015f25ba401f48a286cf32f5910362614a84/python/postfiat_rpc/proto/postfiat/nft/v1/metadata.proto"
  }
]

````
<!-- END FILE -->

### review_controls.py

<!-- FILE: review_controls.py -->
````python
"""Original PR592 offline controls; run with source root as first argument."""
import contextlib, importlib.machinery, importlib.util, io, json, os, sys, tempfile, unittest
from pathlib import Path
from unittest.mock import patch
ROOT = Path(sys.argv.pop(1)).resolve()
IS_BASE = ROOT.name == 'base'
loader = importlib.machinery.SourceFileLoader('review_doctor', str(ROOT/'scripts/testnet-validator-doctor'))
spec = importlib.util.spec_from_loader(loader.name, loader)
d = importlib.util.module_from_spec(spec); loader.exec_module(d)
TAG = 'pftmac1:' + '01'*48
BODY = json.dumps({'node_id':'review-validator'})
STUB = '''#!PYTHON
import json, pathlib, sys
here=pathlib.Path(__file__).parent
with (here/'calls.jsonl').open('a') as f: f.write(json.dumps(sys.argv[1:])+'\\n')
mode=(here/'mode.txt').read_text()
command=sys.argv[1]
if command=='status':
 if mode=='fail':
  sys.stderr.write('synthetic status: integrity MAC mismatch\\n'); sys.exit(23)
 print(json.dumps({'node_id':'status-validator','status':'running','block_height':0})); sys.exit(0)
answers={'verify-state':{'verified':True,'block_log':{'verified':True},'governance':{'verified':True}},'metrics':{'ordering':{'block_height':0}},'history-status':{'partial_history_ready':True,'current_height':0},'account-tx-index-status':{'index_present':False},'validator-registry-root':{'registry_root':'synthetic-root'},'rpc':{'ok':True,'result':[]},'--help':{'stub':True}}
if command not in answers: raise SystemExit(24)
print(json.dumps(answers[command]))
'''
def run_case(payload, status='fail', registry_tag=False, explicit=False):
 with tempfile.TemporaryDirectory(prefix='pr592-fixture-') as folder:
  root=Path(folder); data=root/'data'; data.mkdir()
  for name in d.PUBLIC_STATE_FILES: (data/name).write_text('{}')
  (data/'node_state.json').write_text(payload)
  registry=json.dumps({'validators':[{'node_id':'review-validator','algorithm_id':'synthetic'},{'node_id':'status-validator','algorithm_id':'synthetic'}]})
  (data/'validator_registry.json').write_text(registry+ ('\n'+TAG if registry_tag else ''))
  (root/'mode.txt').write_text(status)
  node=root/'stub-node'; node.write_text(STUB.replace('PYTHON',sys.executable)); node.chmod(0o700)
  logfile=root/'synthetic.log'; logfile.write_text('first synthetic line\nsecond synthetic line\n')
  argv=['--data-dir',str(data),'--no-build','--node-bin',str(node),'--log-dir',str(root/'logs'),'--output',str(root/'report.json'),'--validator-service-template','unit-{node_id}.service','--rpc-service-template','rpc-{node_id}.service','--log-file',f'review-validator={logfile}','--log-file',f'status-validator={logfile}']
  if explicit: argv += ['--validator-service','review-validator=explicit.service']
  original_which=d.shutil.which
  def which(name): return None if name in ['systemctl','journalctl'] else original_which(name)
  # Only host service availability and repository metadata are stubbed. Actual
  # source parser, main, subprocess node commands, report and aggregation execute.
  with patch.object(d.shutil,'which',side_effect=which), patch.object(d,'git_metadata',return_value={'revision':'pinned-source','dirty':False}), contextlib.redirect_stdout(io.StringIO()):
   code=d.main(argv)
  report=json.loads((root/'report.json').read_text()); v=report['validators'][0]
  calls=[json.loads(x) for x in (root/'calls.jsonl').read_text().splitlines()]
  assert all(c[0] in ['status','verify-state','metrics','history-status','account-tx-index-status','validator-registry-root','rpc','--help'] for c in calls)
  logs={p.name:p.read_text().replace(str(root),'<fixture>') for p in (root/'logs/validator-0').glob('*.log')}
  return code,report,v,logs
class ReviewControls(unittest.TestCase):
 def parse(self,payload):
  with tempfile.TemporaryDirectory() as folder:
   p=Path(folder)/'node_state.json';p.write_bytes(payload.encode());return d.load_node_state_json(p)
 def failed(self,payload,expected='review-validator',**kwargs):
  code,r,v,logs=run_case(payload,**kwargs)
  self.assertEqual(code,1);self.assertFalse(r['validator_doctor_ok']);self.assertFalse(v['validator_ok']);self.assertIn('status_unavailable',v['criticals']);self.assertEqual(v['commands']['status']['returncode'],23);self.assertFalse(v['checks']['status_running']);self.assertEqual(v['node_id'],expected)
  self.assertEqual(logs['status.stderr.log'],'synthetic status: integrity MAC mismatch\n')
  return v
 def test_plain_downstream_and_unhealthy(self):
  v=self.failed(BODY);self.assertEqual(v['services']['validator']['unit'],'unit-review-validator.service');self.assertEqual(v['services']['rpc']['unit'],'rpc-review-validator.service');self.assertTrue(v['validator_identity']['member']);self.assertEqual(v['recent_logs']['file']['lines'],['first synthetic line','second synthetic line'])
 def test_tagged_downstream_and_unhealthy(self):
  v=self.failed(BODY+'\n'+TAG+'\n',None if IS_BASE else 'review-validator')
  self.assertEqual(v['services']['validator']['unit'],None if IS_BASE else 'unit-review-validator.service');self.assertEqual(v['validator_identity']['member'],not IS_BASE);self.assertEqual(v['recent_logs']['file']['available'],not IS_BASE)
  print('TAGGED_FLOW',json.dumps({k:v[k] for k in ['node_id','validator_ok','criticals','checks']}))
 def test_status_success_precedence(self):
  code,r,v,_=run_case(BODY+'\n'+TAG,status='ok');self.assertEqual(v['node_id'],'status-validator');self.assertNotIn('status_unavailable',v['criticals']);self.assertTrue(v['checks']['status_running']);self.assertTrue(v['validator_identity']['member'])
 def test_status_success_ignores_malformed_fallback(self):
  _,_,v,_=run_case('{broken\n'+TAG,status='ok');self.assertEqual(v['node_id'],'status-validator')
 def test_missing_identifier(self): self.failed('{}\n'+TAG,None)
 def test_nonobject_json(self): self.failed('[]\n'+TAG,None)
 def test_invalid_json(self): self.failed('{broken\n'+TAG,None)
 def test_malformed_trailers_fail_closed(self):
  for trailer in ['pftmac1:'+'a'*95,'pftmac1:'+'A'*96,'pftmac1:'+'g'*96,'pftmac1:'+'a'*97,' '+TAG,TAG+' ',TAG+'\n'+TAG]:
   with self.subTest(trailer=trailer): self.failed(BODY+'\n'+trailer,None)
 def test_registry_parser_is_not_relaxed(self):
  v=self.failed(BODY,registry_tag=True);self.assertIn('validator_registry_invalid',v['criticals']);self.assertFalse(v['validator_identity']['member'])
 def test_explicit_unit_mapping(self): self.assertEqual(self.failed(BODY,explicit=True)['services']['validator']['unit'],'explicit.service')
 def test_schema_hardening_is_preexisting(self):
  # Untagged malformed schema crashes equally on base/head; not a PR regression.
  with self.assertRaisesRegex(TypeError,'unhashable'):run_case(json.dumps({'node_id':['not-a-string']}))
 @unittest.skipIf(IS_BASE,'new parser absent on base')
 def test_newline_forms(self):
  for sep,end in [('\n',''),('\n','\n'),('\n','\r\n'),('\r\n','\r\n'),('\n','\n\n'),('\n\n','\n')]:
   with self.subTest(sep=sep,end=end):self.assertEqual(self.parse(BODY+sep+TAG+end)['node_id'],'review-validator')
 @unittest.skipIf(IS_BASE,'new parser absent on base')
 def test_parser_preserves_plain_values(self):
  for obj in [{},{'node_id':'review-validator','notes':'pftmac1:literal'},[],None,12]:self.assertEqual(self.parse(json.dumps(obj)+'\n'),obj)
 @unittest.skipIf(IS_BASE,'new parser absent on base')
 def test_fake_mac_is_only_diagnostic(self): self.assertEqual(self.parse(BODY+'\n'+'pftmac1:'+'0'*96)['node_id'],'review-validator')
 @unittest.skipIf(IS_BASE,'new parser absent on base')
 def test_embedded_marker_not_stripped(self): self.assertEqual(self.parse(json.dumps({'node_id':'review-validator','note':'\npftmac1:'+'a'*96}))['note'],'\npftmac1:'+'a'*96)
 @unittest.skipIf(IS_BASE,'new parser absent on base')
 def test_trailer_without_body_rejected(self):
  with self.assertRaises(json.JSONDecodeError):self.parse(TAG+'\n')
 @unittest.skipIf(IS_BASE,'new parser absent on base')
 def test_nonhex_and_bom_rejected(self):
  for payload in [BODY+'\n'+'pftmac1:'+'g'*96,'\ufeff'+BODY+'\n'+TAG]:
   with self.assertRaises(json.JSONDecodeError):self.parse(payload)
if __name__=='__main__':unittest.main(verbosity=2)

````
<!-- END FILE -->

### run_tests.py

<!-- FILE: run_tests.py -->
````python
import hashlib,json,os,shutil,subprocess,sys
from pathlib import Path
p=Path(__file__).resolve().parent
os.chdir(p)
(p/'logs').mkdir(exist_ok=True)
env=dict(os.environ,PYTHONDONTWRITEBYTECODE='1',GIT_CEILING_DIRECTORIES=str(p))
# Isolated base source plus byte-identical new head test. No base file overwritten.
red=p/'base-with-head-test';shutil.copytree(p/'base',red,dirs_exist_ok=True)
shutil.copy2(p/'head/python/tests/test_validator_doctor_node_state.py',red/'python/tests/test_validator_doctor_node_state.py')
jobs=[('base-existing',[sys.executable,'-m','unittest','discover','-s','base/python/tests','-p','test_validator_doctor*.py','-v'],0),('head-existing',[sys.executable,'-m','unittest','discover','-s','head/python/tests','-p','test_validator_doctor*.py','-v'],0),('head-regression-on-base',[sys.executable,'-m','unittest','discover','-s','base-with-head-test/python/tests','-p','test_validator_doctor_node_state.py','-v'],1),('original-base',[sys.executable,'review_controls.py','base'],0),('original-head',[sys.executable,'review_controls.py','head'],0)]
results=[]
for name,cmd,expected in jobs:
 r=subprocess.run(cmd,capture_output=True,text=True,env=env,timeout=120)
 for field in ['stdout','stderr']:(p/'logs'/f'{name}.{field}.txt').write_text(getattr(r,field))
 row={'name':name,'command':cmd,'cwd':'.','exit':r.returncode,'expectedExit':expected};results.append(row)
 print(json.dumps(row),flush=True);print(r.stderr[-300:],flush=True)
(p/'results.json').write_text(json.dumps(results,indent=2)+'\n')
raise SystemExit(0 if all(x['exit']==x['expectedExit'] for x in results) else 1)

````
<!-- END FILE -->

### replay.py

<!-- FILE: replay.py -->
````python
"""Run in an empty writable directory after extracting this report's files."""
import concurrent.futures, hashlib, json, os, subprocess, sys, urllib.request
from pathlib import Path
p=Path(__file__).resolve().parent
manifest=json.loads((p/'source-manifest.json').read_text())
def fetch(row):
 target=p/row['variant']/row['path']
 assert row['variant'] in ['base','head'] and '..' not in Path(row['path']).parts
 url=row['url'];assert url.startswith('https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/')
 raw=urllib.request.urlopen(url,timeout=60).read()
 assert len(raw)==row['bytes'] and hashlib.sha256(raw).hexdigest()==row['sha256'],url
 target.parent.mkdir(parents=True,exist_ok=True);target.write_bytes(raw)
with concurrent.futures.ThreadPoolExecutor(max_workers=8) as pool:list(pool.map(fetch,manifest))
print('verified pinned source files:',len(manifest),flush=True)
r=subprocess.run([sys.executable,str(p/'run_tests.py')],cwd=p)
assert r.returncode==0
rows=json.loads((p/'results.json').read_text());assert len(rows)==5
red=(p/'logs/head-regression-on-base.stderr.txt').read_text()
assert "AssertionError: None != 'validator-3'" in red and 'FAILED (failures=1)' in red and 'Ran 2 tests' in red
for name,count,expected in [('base-existing',5,'OK'),('head-existing',7,'OK'),('original-base',17,'OK (skipped=6)'),('original-head',17,'OK')]:
 text=(p/f'logs/{name}.stderr.txt').read_text();assert f'Ran {count} tests' in text and expected in text and 'FAILED' not in text
print('REPLAY PASS: expected regression reproduced; unchanged tests and original controls verified')

````
<!-- END FILE -->

### results.json

<!-- FILE: results.json -->
````json
[
  {
    "name": "base-existing",
    "command": [
      "python3",
      "-m",
      "unittest",
      "discover",
      "-s",
      "base/python/tests",
      "-p",
      "test_validator_doctor*.py",
      "-v"
    ],
    "cwd": ".",
    "exit": 0,
    "expectedExit": 0
  },
  {
    "name": "head-existing",
    "command": [
      "python3",
      "-m",
      "unittest",
      "discover",
      "-s",
      "head/python/tests",
      "-p",
      "test_validator_doctor*.py",
      "-v"
    ],
    "cwd": ".",
    "exit": 0,
    "expectedExit": 0
  },
  {
    "name": "head-regression-on-base",
    "command": [
      "python3",
      "-m",
      "unittest",
      "discover",
      "-s",
      "base-with-head-test/python/tests",
      "-p",
      "test_validator_doctor_node_state.py",
      "-v"
    ],
    "cwd": ".",
    "exit": 1,
    "expectedExit": 1
  },
  {
    "name": "original-base",
    "command": [
      "python3",
      "review_controls.py",
      "base"
    ],
    "cwd": ".",
    "exit": 0,
    "expectedExit": 0
  },
  {
    "name": "original-head",
    "command": [
      "python3",
      "review_controls.py",
      "head"
    ],
    "cwd": ".",
    "exit": 0,
    "expectedExit": 0
  }
]

````
<!-- END FILE -->

### logs/base-existing.stderr.txt

<!-- FILE: logs/base-existing.stderr.txt -->
````text
test_compact_certificate_votes_are_counted (test_validator_doctor_latest_block.LatestCommittedBlockTest.test_compact_certificate_votes_are_counted) ... ok
test_empty_chain_is_genesis_not_an_error (test_validator_doctor_latest_block.LatestCommittedBlockTest.test_empty_chain_is_genesis_not_an_error) ... ok
test_node_command_failure_is_unavailable_with_a_reason (test_validator_doctor_latest_block.LatestCommittedBlockTest.test_node_command_failure_is_unavailable_with_a_reason) ... ok
test_rpc_error_reply_is_unavailable_with_a_reason (test_validator_doctor_latest_block.LatestCommittedBlockTest.test_rpc_error_reply_is_unavailable_with_a_reason) ... ok
test_trailer_tagged_store_reports_the_nodes_last_block (test_validator_doctor_latest_block.LatestCommittedBlockTest.test_trailer_tagged_store_reports_the_nodes_last_block) ... ok

----------------------------------------------------------------------
Ran 5 tests in 2.269s

OK

````
<!-- END FILE -->

### logs/base-existing.stdout.txt

<!-- FILE: logs/base-existing.stdout.txt -->
````text

````
<!-- END FILE -->

### logs/head-existing.stderr.txt

<!-- FILE: logs/head-existing.stderr.txt -->
````text
test_compact_certificate_votes_are_counted (test_validator_doctor_latest_block.LatestCommittedBlockTest.test_compact_certificate_votes_are_counted) ... ok
test_empty_chain_is_genesis_not_an_error (test_validator_doctor_latest_block.LatestCommittedBlockTest.test_empty_chain_is_genesis_not_an_error) ... ok
test_node_command_failure_is_unavailable_with_a_reason (test_validator_doctor_latest_block.LatestCommittedBlockTest.test_node_command_failure_is_unavailable_with_a_reason) ... ok
test_rpc_error_reply_is_unavailable_with_a_reason (test_validator_doctor_latest_block.LatestCommittedBlockTest.test_rpc_error_reply_is_unavailable_with_a_reason) ... ok
test_trailer_tagged_store_reports_the_nodes_last_block (test_validator_doctor_latest_block.LatestCommittedBlockTest.test_trailer_tagged_store_reports_the_nodes_last_block) ... ok
test_tagged_node_state_gives_the_node_id_when_status_fails (test_validator_doctor_node_state.NodeStateFallbackTest.test_tagged_node_state_gives_the_node_id_when_status_fails) ... ok
test_untagged_node_state_still_gives_the_node_id (test_validator_doctor_node_state.NodeStateFallbackTest.test_untagged_node_state_still_gives_the_node_id) ... ok

----------------------------------------------------------------------
Ran 7 tests in 2.953s

OK

````
<!-- END FILE -->

### logs/head-existing.stdout.txt

<!-- FILE: logs/head-existing.stdout.txt -->
````text

````
<!-- END FILE -->

### logs/head-regression-on-base.stderr.txt

<!-- FILE: logs/head-regression-on-base.stderr.txt -->
````text
test_tagged_node_state_gives_the_node_id_when_status_fails (test_validator_doctor_node_state.NodeStateFallbackTest.test_tagged_node_state_gives_the_node_id_when_status_fails) ... FAIL
test_untagged_node_state_still_gives_the_node_id (test_validator_doctor_node_state.NodeStateFallbackTest.test_untagged_node_state_still_gives_the_node_id) ... ok

======================================================================
FAIL: test_tagged_node_state_gives_the_node_id_when_status_fails (test_validator_doctor_node_state.NodeStateFallbackTest.test_tagged_node_state_gives_the_node_id_when_status_fails)
----------------------------------------------------------------------
Traceback (most recent call last):
  File "<review-root>/base-with-head-test/python/tests/test_validator_doctor_node_state.py", line 65, in test_tagged_node_state_gives_the_node_id_when_status_fails
    self.assertEqual(validator["node_id"], "validator-3")
    ~~~~~~~~~~~~~~~~^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
AssertionError: None != 'validator-3'

----------------------------------------------------------------------
Ran 2 tests in 0.784s

FAILED (failures=1)

````
<!-- END FILE -->

### logs/head-regression-on-base.stdout.txt

<!-- FILE: logs/head-regression-on-base.stdout.txt -->
````text

````
<!-- END FILE -->

### logs/original-base.stderr.txt

<!-- FILE: logs/original-base.stderr.txt -->
````text
test_embedded_marker_not_stripped (__main__.ReviewControls.test_embedded_marker_not_stripped) ... skipped 'new parser absent on base'
test_explicit_unit_mapping (__main__.ReviewControls.test_explicit_unit_mapping) ... ok
test_fake_mac_is_only_diagnostic (__main__.ReviewControls.test_fake_mac_is_only_diagnostic) ... skipped 'new parser absent on base'
test_invalid_json (__main__.ReviewControls.test_invalid_json) ... ok
test_malformed_trailers_fail_closed (__main__.ReviewControls.test_malformed_trailers_fail_closed) ... ok
test_missing_identifier (__main__.ReviewControls.test_missing_identifier) ... ok
test_newline_forms (__main__.ReviewControls.test_newline_forms) ... skipped 'new parser absent on base'
test_nonhex_and_bom_rejected (__main__.ReviewControls.test_nonhex_and_bom_rejected) ... skipped 'new parser absent on base'
test_nonobject_json (__main__.ReviewControls.test_nonobject_json) ... ok
test_parser_preserves_plain_values (__main__.ReviewControls.test_parser_preserves_plain_values) ... skipped 'new parser absent on base'
test_plain_downstream_and_unhealthy (__main__.ReviewControls.test_plain_downstream_and_unhealthy) ... ok
test_registry_parser_is_not_relaxed (__main__.ReviewControls.test_registry_parser_is_not_relaxed) ... ok
test_schema_hardening_is_preexisting (__main__.ReviewControls.test_schema_hardening_is_preexisting) ... ok
test_status_success_ignores_malformed_fallback (__main__.ReviewControls.test_status_success_ignores_malformed_fallback) ... ok
test_status_success_precedence (__main__.ReviewControls.test_status_success_precedence) ... ok
test_tagged_downstream_and_unhealthy (__main__.ReviewControls.test_tagged_downstream_and_unhealthy) ... ok
test_trailer_without_body_rejected (__main__.ReviewControls.test_trailer_without_body_rejected) ... skipped 'new parser absent on base'

----------------------------------------------------------------------
Ran 17 tests in 8.147s

OK (skipped=6)

````
<!-- END FILE -->

### logs/original-base.stdout.txt

<!-- FILE: logs/original-base.stdout.txt -->
````text
TAGGED_FLOW {"node_id": null, "validator_ok": false, "criticals": ["status_unavailable", "local_validator_not_in_active_registry"], "checks": {"account_tx_index_ready": true, "active_registry_member": false, "block_log_verified": true, "data_dir_not_world_writable": true, "data_dir_present": true, "governance_verified": true, "history_retention_ready": true, "local_keys_valid_or_absent": true, "no_spendable_faucet_key_in_data_dir": true, "private_key_files_not_group_or_world_accessible": true, "registry_root_available": true, "required_public_files_present": true, "rpc_service_active_if_configured": true, "state_verified": true, "status_running": false, "validator_service_active_if_configured": true}}

````
<!-- END FILE -->

### logs/original-head.stderr.txt

<!-- FILE: logs/original-head.stderr.txt -->
````text
test_embedded_marker_not_stripped (__main__.ReviewControls.test_embedded_marker_not_stripped) ... ok
test_explicit_unit_mapping (__main__.ReviewControls.test_explicit_unit_mapping) ... ok
test_fake_mac_is_only_diagnostic (__main__.ReviewControls.test_fake_mac_is_only_diagnostic) ... ok
test_invalid_json (__main__.ReviewControls.test_invalid_json) ... ok
test_malformed_trailers_fail_closed (__main__.ReviewControls.test_malformed_trailers_fail_closed) ... ok
test_missing_identifier (__main__.ReviewControls.test_missing_identifier) ... ok
test_newline_forms (__main__.ReviewControls.test_newline_forms) ... ok
test_nonhex_and_bom_rejected (__main__.ReviewControls.test_nonhex_and_bom_rejected) ... ok
test_nonobject_json (__main__.ReviewControls.test_nonobject_json) ... ok
test_parser_preserves_plain_values (__main__.ReviewControls.test_parser_preserves_plain_values) ... ok
test_plain_downstream_and_unhealthy (__main__.ReviewControls.test_plain_downstream_and_unhealthy) ... ok
test_registry_parser_is_not_relaxed (__main__.ReviewControls.test_registry_parser_is_not_relaxed) ... ok
test_schema_hardening_is_preexisting (__main__.ReviewControls.test_schema_hardening_is_preexisting) ... ok
test_status_success_ignores_malformed_fallback (__main__.ReviewControls.test_status_success_ignores_malformed_fallback) ... ok
test_status_success_precedence (__main__.ReviewControls.test_status_success_precedence) ... ok
test_tagged_downstream_and_unhealthy (__main__.ReviewControls.test_tagged_downstream_and_unhealthy) ... ok
test_trailer_without_body_rejected (__main__.ReviewControls.test_trailer_without_body_rejected) ... ok

----------------------------------------------------------------------
Ran 17 tests in 7.230s

OK

````
<!-- END FILE -->

### logs/original-head.stdout.txt

<!-- FILE: logs/original-head.stdout.txt -->
````text
TAGGED_FLOW {"node_id": "review-validator", "validator_ok": false, "criticals": ["status_unavailable", "validator_service_not_active"], "checks": {"account_tx_index_ready": true, "active_registry_member": true, "block_log_verified": true, "data_dir_not_world_writable": true, "data_dir_present": true, "governance_verified": true, "history_retention_ready": true, "local_keys_valid_or_absent": true, "no_spendable_faucet_key_in_data_dir": true, "private_key_files_not_group_or_world_accessible": true, "registry_root_available": true, "required_public_files_present": true, "rpc_service_active_if_configured": false, "state_verified": true, "status_running": false, "validator_service_active_if_configured": false}}

````
<!-- END FILE -->

### results-incomplete-package.json

<!-- FILE: results-incomplete-package.json -->
````json
[
  {
    "name": "base-existing",
    "command": [
      "python3",
      "-m",
      "unittest",
      "discover",
      "-s",
      "base/python/tests",
      "-p",
      "test_validator_doctor*.py",
      "-v"
    ],
    "cwd": ".",
    "exit": 1,
    "expectedExit": 0
  },
  {
    "name": "head-existing",
    "command": [
      "python3",
      "-m",
      "unittest",
      "discover",
      "-s",
      "head/python/tests",
      "-p",
      "test_validator_doctor*.py",
      "-v"
    ],
    "cwd": ".",
    "exit": 1,
    "expectedExit": 0
  },
  {
    "name": "head-regression-on-base",
    "command": [
      "python3",
      "-m",
      "unittest",
      "discover",
      "-s",
      "base-with-head-test/python/tests",
      "-p",
      "test_validator_doctor_node_state.py",
      "-v"
    ],
    "cwd": ".",
    "exit": 1,
    "expectedExit": 1
  },
  {
    "name": "original-base",
    "command": [
      "python3",
      "review_controls.py",
      "base"
    ],
    "cwd": ".",
    "exit": 1,
    "expectedExit": 0
  },
  {
    "name": "original-head",
    "command": [
      "python3",
      "review_controls.py",
      "head"
    ],
    "cwd": ".",
    "exit": 1,
    "expectedExit": 0
  }
]

````
<!-- END FILE -->

### logs-incomplete-package/base-existing.stderr.txt

<!-- FILE: logs-incomplete-package/base-existing.stderr.txt -->
````text
test_compact_certificate_votes_are_counted (test_validator_doctor_latest_block.LatestCommittedBlockTest.test_compact_certificate_votes_are_counted) ... ERROR
test_empty_chain_is_genesis_not_an_error (test_validator_doctor_latest_block.LatestCommittedBlockTest.test_empty_chain_is_genesis_not_an_error) ... ERROR
test_node_command_failure_is_unavailable_with_a_reason (test_validator_doctor_latest_block.LatestCommittedBlockTest.test_node_command_failure_is_unavailable_with_a_reason) ... ERROR
test_rpc_error_reply_is_unavailable_with_a_reason (test_validator_doctor_latest_block.LatestCommittedBlockTest.test_rpc_error_reply_is_unavailable_with_a_reason) ... ERROR
test_trailer_tagged_store_reports_the_nodes_last_block (test_validator_doctor_latest_block.LatestCommittedBlockTest.test_trailer_tagged_store_reports_the_nodes_last_block) ... ERROR

======================================================================
ERROR: test_compact_certificate_votes_are_counted (test_validator_doctor_latest_block.LatestCommittedBlockTest.test_compact_certificate_votes_are_counted)
----------------------------------------------------------------------
Traceback (most recent call last):
  File "<review-root>/base/python/tests/test_validator_doctor_latest_block.py", line 129, in test_compact_certificate_votes_are_counted
    latest, _ = self.run_doctor(rpc_reply([compact_block(5, [0, 1, 3])]))
                ~~~~~~~~~~~~~~~^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  File "<review-root>/base/python/tests/test_validator_doctor_latest_block.py", line 92, in run_doctor
    module = load()
  File "<review-root>/base/python/tests/test_validator_doctor_latest_block.py", line 49, in load
    loader.exec_module(module)
    ~~~~~~~~~~~~~~~~~~^^^^^^^^
  File "<frozen importlib._bootstrap_external>", line 1022, in exec_module
  File "<frozen importlib._bootstrap>", line 488, in _call_with_frames_removed
  File "<review-root>/base/scripts/testnet-validator-doctor", line 22, in <module>
    from postfiat_rpc.compact_votes import compact_positions
  File "<review-root>/base/python/postfiat_rpc/__init__.py", line 52, in <module>
    from .navcoin import (
    ...<6 lines>...
    )
  File "<review-root>/base/python/postfiat_rpc/navcoin.py", line 15, in <module>
    from .wallet import _issued_asset_id
  File "<review-root>/base/python/postfiat_rpc/wallet.py", line 598, in <module>
    (Path(__file__).with_name("operation_schemas.json")).read_text(encoding="utf-8")
    ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~^^^^^^^^^^^^^^^^^^
  File "/Library/Frameworks/Python.framework/Versions/3.13/lib/python3.13/pathlib/_local.py", line 546, in read_text
    return PathBase.read_text(self, encoding, errors, newline)
           ~~~~~~~~~~~~~~~~~~^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  File "/Library/Frameworks/Python.framework/Versions/3.13/lib/python3.13/pathlib/_abc.py", line 632, in read_text
    with self.open(mode='r', encoding=encoding, errors=errors, newline=newline) as f:
         ~~~~~~~~~^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  File "/Library/Frameworks/Python.framework/Versions/3.13/lib/python3.13/pathlib/_local.py", line 537, in open
    return io.open(self, mode, buffering, encoding, errors, newline)
           ~~~~~~~^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
FileNotFoundError: [Errno 2] No such file or directory: '<review-root>/base/python/postfiat_rpc/operation_schemas.json'

======================================================================
ERROR: test_empty_chain_is_genesis_not_an_error (test_validator_doctor_latest_block.LatestCommittedBlockTest.test_empty_chain_is_genesis_not_an_error)
----------------------------------------------------------------------
Traceback (most recent call last):
  File "<review-root>/base/python/tests/test_validator_doctor_latest_block.py", line 135, in test_empty_chain_is_genesis_not_an_error
    latest, _ = self.run_doctor(rpc_reply([]))
                ~~~~~~~~~~~~~~~^^^^^^^^^^^^^^^
  File "<review-root>/base/python/tests/test_validator_doctor_latest_block.py", line 92, in run_doctor
    module = load()
  File "<review-root>/base/python/tests/test_validator_doctor_latest_block.py", line 49, in load
    loader.exec_module(module)
    ~~~~~~~~~~~~~~~~~~^^^^^^^^
  File "<frozen importlib._bootstrap_external>", line 1022, in exec_module
  File "<frozen importlib._bootstrap>", line 488, in _call_with_frames_removed
  File "<review-root>/base/scripts/testnet-validator-doctor", line 22, in <module>
    from postfiat_rpc.compact_votes import compact_positions
  File "<review-root>/base/python/postfiat_rpc/__init__.py", line 52, in <module>
    from .navcoin import (
    ...<6 lines>...
    )
  File "<review-root>/base/python/postfiat_rpc/navcoin.py", line 15, in <module>
    from .wallet import _issued_asset_id
  File "<review-root>/base/python/postfiat_rpc/wallet.py", line 598, in <module>
    (Path(__file__).with_name("operation_schemas.json")).read_text(encoding="utf-8")
    ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~^^^^^^^^^^^^^^^^^^
  File "/Library/Frameworks/Python.framework/Versions/3.13/lib/python3.13/pathlib/_local.py", line 546, in read_text
    return PathBase.read_text(self, encoding, errors, newline)
           ~~~~~~~~~~~~~~~~~~^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  File "/Library/Frameworks/Python.framework/Versions/3.13/lib/python3.13/pathlib/_abc.py", line 632, in read_text
    with self.open(mode='r', encoding=encoding, errors=errors, newline=newline) as f:
         ~~~~~~~~~^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  File "/Library/Frameworks/Python.framework/Versions/3.13/lib/python3.13/pathlib/_local.py", line 537, in open
    return io.open(self, mode, buffering, encoding, errors, newline)
           ~~~~~~~^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
FileNotFoundError: [Errno 2] No such file or directory: '<review-root>/base/python/postfiat_rpc/operation_schemas.json'

======================================================================
ERROR: test_node_command_failure_is_unavailable_with_a_reason (test_validator_doctor_latest_block.LatestCommittedBlockTest.test_node_command_failure_is_unavailable_with_a_reason)
----------------------------------------------------------------------
Traceback (most recent call last):
  File "<review-root>/base/python/tests/test_validator_doctor_latest_block.py", line 140, in test_node_command_failure_is_unavailable_with_a_reason
    latest, _ = self.run_doctor(None)
                ~~~~~~~~~~~~~~~^^^^^^
  File "<review-root>/base/python/tests/test_validator_doctor_latest_block.py", line 92, in run_doctor
    module = load()
  File "<review-root>/base/python/tests/test_validator_doctor_latest_block.py", line 49, in load
    loader.exec_module(module)
    ~~~~~~~~~~~~~~~~~~^^^^^^^^
  File "<frozen importlib._bootstrap_external>", line 1022, in exec_module
  File "<frozen importlib._bootstrap>", line 488, in _call_with_frames_removed
  File "<review-root>/base/scripts/testnet-validator-doctor", line 22, in <module>
    from postfiat_rpc.compact_votes import compact_positions
  File "<review-root>/base/python/postfiat_rpc/__init__.py", line 52, in <module>
    from .navcoin import (
    ...<6 lines>...
    )
  File "<review-root>/base/python/postfiat_rpc/navcoin.py", line 15, in <module>
    from .wallet import _issued_asset_id
  File "<review-root>/base/python/postfiat_rpc/wallet.py", line 598, in <module>
    (Path(__file__).with_name("operation_schemas.json")).read_text(encoding="utf-8")
    ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~^^^^^^^^^^^^^^^^^^
  File "/Library/Frameworks/Python.framework/Versions/3.13/lib/python3.13/pathlib/_local.py", line 546, in read_text
    return PathBase.read_text(self, encoding, errors, newline)
           ~~~~~~~~~~~~~~~~~~^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  File "/Library/Frameworks/Python.framework/Versions/3.13/lib/python3.13/pathlib/_abc.py", line 632, in read_text
    with self.open(mode='r', encoding=encoding, errors=errors, newline=newline) as f:
         ~~~~~~~~~^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  File "/Library/Frameworks/Python.framework/Versions/3.13/lib/python3.13/pathlib/_local.py", line 537, in open
    return io.open(self, mode, buffering, encoding, errors, newline)
           ~~~~~~~^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
FileNotFoundError: [Errno 2] No such file or directory: '<review-root>/base/python/postfiat_rpc/operation_schemas.json'

======================================================================
ERROR: test_rpc_error_reply_is_unavailable_with_a_reason (test_validator_doctor_latest_block.LatestCommittedBlockTest.test_rpc_error_reply_is_unavailable_with_a_reason)
----------------------------------------------------------------------
Traceback (most recent call last):
  File "<review-root>/base/python/tests/test_validator_doctor_latest_block.py", line 146, in test_rpc_error_reply_is_unavailable_with_a_reason
    latest, _ = self.run_doctor(rpc_reply(None, ok=False, error={"code": "storage"}))
                ~~~~~~~~~~~~~~~^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  File "<review-root>/base/python/tests/test_validator_doctor_latest_block.py", line 92, in run_doctor
    module = load()
  File "<review-root>/base/python/tests/test_validator_doctor_latest_block.py", line 49, in load
    loader.exec_module(module)
    ~~~~~~~~~~~~~~~~~~^^^^^^^^
  File "<frozen importlib._bootstrap_external>", line 1022, in exec_module
  File "<frozen importlib._bootstrap>", line 488, in _call_with_frames_removed
  File "<review-root>/base/scripts/testnet-validator-doctor", line 22, in <module>
    from postfiat_rpc.compact_votes import compact_positions
  File "<review-root>/base/python/postfiat_rpc/__init__.py", line 52, in <module>
    from .navcoin import (
    ...<6 lines>...
    )
  File "<review-root>/base/python/postfiat_rpc/navcoin.py", line 15, in <module>
    from .wallet import _issued_asset_id
  File "<review-root>/base/python/postfiat_rpc/wallet.py", line 598, in <module>
    (Path(__file__).with_name("operation_schemas.json")).read_text(encoding="utf-8")
    ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~^^^^^^^^^^^^^^^^^^
  File "/Library/Frameworks/Python.framework/Versions/3.13/lib/python3.13/pathlib/_local.py", line 546, in read_text
    return PathBase.read_text(self, encoding, errors, newline)
           ~~~~~~~~~~~~~~~~~~^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  File "/Library/Frameworks/Python.framework/Versions/3.13/lib/python3.13/pathlib/_abc.py", line 632, in read_text
    with self.open(mode='r', encoding=encoding, errors=errors, newline=newline) as f:
         ~~~~~~~~~^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  File "/Library/Frameworks/Python.framework/Versions/3.13/lib/python3.13/pathlib/_local.py", line 537, in open
    return io.open(self, mode, buffering, encoding, errors, newline)
           ~~~~~~~^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
FileNotFoundError: [Errno 2] No such file or directory: '<review-root>/base/python/postfiat_rpc/operation_schemas.json'

======================================================================
ERROR: test_trailer_tagged_store_reports_the_nodes_last_block (test_validator_doctor_latest_block.LatestCommittedBlockTest.test_trailer_tagged_store_reports_the_nodes_last_block)
----------------------------------------------------------------------
Traceback (most recent call last):
  File "<review-root>/base/python/tests/test_validator_doctor_latest_block.py", line 119, in test_trailer_tagged_store_reports_the_nodes_last_block
    latest, calls = self.run_doctor(
                    ~~~~~~~~~~~~~~~^
        rpc_reply([full_block(3, ["validator-0", "validator-2"])]))
        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  File "<review-root>/base/python/tests/test_validator_doctor_latest_block.py", line 92, in run_doctor
    module = load()
  File "<review-root>/base/python/tests/test_validator_doctor_latest_block.py", line 49, in load
    loader.exec_module(module)
    ~~~~~~~~~~~~~~~~~~^^^^^^^^
  File "<frozen importlib._bootstrap_external>", line 1022, in exec_module
  File "<frozen importlib._bootstrap>", line 488, in _call_with_frames_removed
  File "<review-root>/base/scripts/testnet-validator-doctor", line 22, in <module>
    from postfiat_rpc.compact_votes import compact_positions
  File "<review-root>/base/python/postfiat_rpc/__init__.py", line 52, in <module>
    from .navcoin import (
    ...<6 lines>...
    )
  File "<review-root>/base/python/postfiat_rpc/navcoin.py", line 15, in <module>
    from .wallet import _issued_asset_id
  File "<review-root>/base/python/postfiat_rpc/wallet.py", line 598, in <module>
    (Path(__file__).with_name("operation_schemas.json")).read_text(encoding="utf-8")
    ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~^^^^^^^^^^^^^^^^^^
  File "/Library/Frameworks/Python.framework/Versions/3.13/lib/python3.13/pathlib/_local.py", line 546, in read_text
    return PathBase.read_text(self, encoding, errors, newline)
           ~~~~~~~~~~~~~~~~~~^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  File "/Library/Frameworks/Python.framework/Versions/3.13/lib/python3.13/pathlib/_abc.py", line 632, in read_text
    with self.open(mode='r', encoding=encoding, errors=errors, newline=newline) as f:
         ~~~~~~~~~^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  File "/Library/Frameworks/Python.framework/Versions/3.13/lib/python3.13/pathlib/_local.py", line 537, in open
    return io.open(self, mode, buffering, encoding, errors, newline)
           ~~~~~~~^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
FileNotFoundError: [Errno 2] No such file or directory: '<review-root>/base/python/postfiat_rpc/operation_schemas.json'

----------------------------------------------------------------------
Ran 5 tests in 0.325s

FAILED (errors=5)

````
<!-- END FILE -->

### checksums.json

<!-- FILE: checksums.json -->
````json
{
  "REVIEW.md": "5969f860745bc1a2c39915fadc2392c95e6b89f77a0ea72cd98797de01436883",
  "review-proof.json": "d6ea85364749150eaa0a22ae2d824665b397992aed8d5a968fd7f9a72ede70e9",
  "source-manifest.json": "717e5df71af6ec82052aac626ca0804032339c0a9984b26253ad95bbb4d8b73d",
  "review_controls.py": "1e5b4cc159e6765f0937e4b6aa41f70c7b9975835cf70fc8d091f92a235c4e15",
  "run_tests.py": "c15906a198917276528f6a2e7af70777a5ce0188c786751038a545d7a906aad8",
  "replay.py": "343adcea259b2e8b2b869b78f1b7603cf201a0afdafed9d059ad84b122ff6e71",
  "results.json": "6f815b7be0370bb8742db712106d634f0db75149ca6da53aadce9d00cbd0dd4b",
  "logs/base-existing.stderr.txt": "9637d81a37e1612789f445a955fe8036f7ba3946d53f5ed92a2eb555904d90b5",
  "logs/base-existing.stdout.txt": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
  "logs/head-existing.stderr.txt": "559fd7fef09763abf7853bd8edc3eac313ceaf6658df1517adcbe7ba8139c45e",
  "logs/head-existing.stdout.txt": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
  "logs/head-regression-on-base.stderr.txt": "05d6912081efcdaa25d287fff259219bcbed5165aad502a70783395c66b1b029",
  "logs/head-regression-on-base.stdout.txt": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
  "logs/original-base.stderr.txt": "15b43224251434ce863073dc956f79120b04dc77a0b30ded8cc07c28ca7867f4",
  "logs/original-base.stdout.txt": "64e3eec32694df0d886bf04c825c6e392d1b1c315b629bacf937f8c0831508d1",
  "logs/original-head.stderr.txt": "2eea352475f966e864f7489cab8cc1111ef67f23cbafaed6fc621639a82af20b",
  "logs/original-head.stdout.txt": "3a106a8d1d4458acca3615346092516ad72f049268c0f78069615413ccf9720a",
  "results-incomplete-package.json": "7cf0ad73e6392a2e146e69948978b4b79c7b45999b1803a036c858019dfcbac8",
  "logs-incomplete-package/base-existing.stderr.txt": "b07aa1cf5f02d326a235adc8be20bc14a28f097891743e35eab23dc2874ef2b9"
}

````
<!-- END FILE -->
