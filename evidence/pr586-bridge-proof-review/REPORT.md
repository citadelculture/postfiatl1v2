# PR586 independent bridge-proof review

Reviewer: citadelculture, with Codex AI assistance. Date: December 7, 2026.
Upstream author and original test/fixture owner: DRavlic. No upstream implementation authorship is claimed.
Reviewed head: `774094570d38b366d2393ac8a57e9b86260efdb4`.
Base: `4ef57b03c17833125565c86c72e454ec3c59e5f6`.
Public COMMENT: https://github.com/postfiatorg/postfiatl1v2/pull/586#pullrequestreview-6226467638 .

## Published review

Independent review of the accepted source snapshot: head `774094570d38b366d2393ac8a57e9b86260efdb4`, base `4ef57b03c17833125565c86c72e454ec3c59e5f6` (all 22 changed files). **Qualified no confirmed production defect at that pin; this is a COMMENT, not deployment approval.** DRavlic owns the implementation, original tests, fixtures and synthetic signing helpers. I used Codex to perform this review and write additional offline controls. PR547 is prior context, not new implementation credit.

The PR moved during this review to `a5140c658978d593327893c4a900751385a5face` (23 files). The executions below apply only to the accepted older pin. I read the newer compact-export/genesis-binding tests, hash-helper ordering and crypto-callsite allowlist as context; I have not tested or certified the newer head. The author's newer full compact-export test already addresses the coverage observation below, so I am not presenting it as an unresolved current defect.

1. **Authenticated activation is connected to finality.** The helper validates and hashes genesis, checks the outer chain/protocol/hash, then passes the resulting activation height to the finality verifier. The existing authorization-epoch selection is retained: BlockDomainEpoch on the original paths and ActivatedBelowProposal on V2. An original control changes genesis and recomputes its hash: the helper accepts the self-consistent pair, but the old signed ancestry is still rejected with a domain mismatch. Separate chain, protocol and hash mismatches are rejected by the helper.
2. **Full compact receipt success was tested, not inferred from a later error.** At the accepted pin, the author's compact receipt matrix stops at `finalized block has no PFTL-Uniswap receipt root`. My additional controls re-sign the real synthetic export with its receipt root, packet, route, fee policy and archive payload intact. Full V2 export and the V1/V2 receipt and checkpoint paths succeed for activation absent, 1, 51, 52, 53 and u64::MAX across heights 51/52. Eight wrong-form ancestry/target cases fail. Altered archive payload and mint amount are refused. The new author's head separately adds full compact-export coverage; no credit for that implementation is claimed here.
3. **Witness and fixture migration are intentional compatibility changes.** The four witness types require genesis and four node builders supply it. Native missing/null-field controls cover the two Uniswap types and pfUSDC checkpoint; pfUSDC egress is covered by the unchanged author's full egress tests and source trace, not an invented JSON success case. Four rotation/delayed fixture files differ only by added genesis. Export/later/gap differ only in genesis, signed hashes/ids and signatures. The 41-word export ABI changes exactly words 2, 6, 32, 34, 35 and 36 (zero-based); rotation binaries are unchanged, and the new binary hash and Solidity test genesis pin match.
4. **Program identity remains a release gate.** The V2 guest links changed proof code, while its committed program-info, build script, guest entrypoint and production Solidity verifier remain byte-identical to base. Metadata-to-contract key equality does not prove the new source builds to that key. The source review supports the author's warning to record/rebuild the affected identities and use the appropriate verifier deployments before installation. I did not build SP1, execute a deployed verifier, measure proving cost or make a production-safety claim. The offline withdrawal rehearsal was source-traced only; no successful native-node/prover/rehearsal build is claimed.

Actual results in isolated target directories: base lane 1 + Uniswap 16 + pfUSDC 9 passed, 1 pfUSDC test ignored; head lane 1 + Uniswap 20 + pfUSDC 13 passed, 1 ignored. Seven original native test methods passed, including the parameter matrices above. Another 103 offline source/fixture assertions passed. These are checks inside one review, not separate contributions or tasks.

Raw commands, outputs, exit codes, all-file hashes/permalinks, limitations and replay sources are retained in the accompanying immutable evidence report. Initial failures are disclosed: absent offline dependency cache (exit101), a base run contaminated by sharing a target directory (exit101, superseded by isolated base success), and two reviewer-harness mistakes (clone unavailable; unsuitable pfUSDC egress JSON fixture). They are not attributed to the PR. No production source was modified. The only injected source is an extra integration-test file.

## All 22 changed files

Each path's head/base SHA256, GitHub head blob SHA and both immutable source URLs are embedded in `inventory.json`. The 103-control replay checks these identities before interpreting fixtures. The following is the manual coverage map; not a claim that static hash checks prove behavior.

| File at reviewed head | Review assessment |
|---|---|
| [crates/ethereum-contracts/test/PFTLReceiptFinalityVerifierV2.t.sol](https://github.com/postfiatorg/postfiatl1v2/blob/774094570d38b366d2393ac8a57e9b86260efdb4/crates/ethereum-contracts/test/PFTLReceiptFinalityVerifierV2.t.sol) | Migrated synthetic genesis commitment only; checked against export JSON. |
| [crates/ethereum-contracts/test/fixtures/navcoin-export-values.bin](https://github.com/postfiatorg/postfiatl1v2/blob/774094570d38b366d2393ac8a57e9b86260efdb4/crates/ethereum-contracts/test/fixtures/navcoin-export-values.bin) | 41-word ABI, six changed commitments; independently byte-compared. |
| [crates/node/src/pfusdc_tier4.rs](https://github.com/postfiatorg/postfiatl1v2/blob/774094570d38b366d2393ac8a57e9b86260efdb4/crates/node/src/pfusdc_tier4.rs) | All four builders clone node genesis; source-only host assessment. |
| [crates/pftl_uniswap_proofs/Cargo.toml](https://github.com/postfiatorg/postfiatl1v2/blob/774094570d38b366d2393ac8a57e9b86260efdb4/crates/pftl_uniswap_proofs/Cargo.toml) | Dev dependency enables explicitly gated synthetic signing helpers. |
| [crates/pftl_uniswap_proofs/src/lib.rs](https://github.com/postfiatorg/postfiatl1v2/blob/774094570d38b366d2393ac8a57e9b86260efdb4/crates/pftl_uniswap_proofs/src/lib.rs) | Two required genesis fields; authenticated activation wired into receipt/checkpoint finality without changing public-value layout. |
| [crates/pftl_uniswap_proofs/src/tests.rs](https://github.com/postfiatorg/postfiatl1v2/blob/774094570d38b366d2393ac8a57e9b86260efdb4/crates/pftl_uniswap_proofs/src/tests.rs) | Original fixtures/regression tests credited to author; pin-specific compact receipt tests stop at finality; independent full-success controls added only in separate review file. |
| [crates/pftl_uniswap_proofs/src/v2.rs](https://github.com/postfiatorg/postfiatl1v2/blob/774094570d38b366d2393ac8a57e9b86260efdb4/crates/pftl_uniswap_proofs/src/v2.rs) | Checkpoint routes through authenticated helper while preserving ActivatedBelowProposal. |
| [crates/pfusdc_proofs/Cargo.toml](https://github.com/postfiatorg/postfiatl1v2/blob/774094570d38b366d2393ac8a57e9b86260efdb4/crates/pfusdc_proofs/Cargo.toml) | test-support feature is explicit and non-default. |
| [crates/pfusdc_proofs/src/lib.rs](https://github.com/postfiatorg/postfiatl1v2/blob/774094570d38b366d2393ac8a57e9b86260efdb4/crates/pfusdc_proofs/src/lib.rs) | Genesis validator/hash/chain/protocol binding; checkpoint/egress use authenticated height and original BlockDomainEpoch. |
| [crates/pfusdc_proofs/src/test_support.rs](https://github.com/postfiatorg/postfiatl1v2/blob/774094570d38b366d2393ac8a57e9b86260efdb4/crates/pfusdc_proofs/src/test_support.rs) | Fixed synthetic seeds, public signing helpers, real ML-DSA signatures; no production credential use. |
| [crates/pfusdc_proofs/src/tests.rs](https://github.com/postfiatorg/postfiatl1v2/blob/774094570d38b366d2393ac8a57e9b86260efdb4/crates/pfusdc_proofs/src/tests.rs) | Fixture uses real genesis, original negative-domain assertion retained, full egress/checkpoint activation cases execute. |
| [crates/types/src/external_lane_egress_types.rs](https://github.com/postfiatorg/postfiatl1v2/blob/774094570d38b366d2393ac8a57e9b86260efdb4/crates/types/src/external_lane_egress_types.rs) | Shared validated genesis hash has identical domain/JSON hash expression; at this pin hashing moves ahead of lane lookup. Newer head restores order; not a security defect asserted here. |
| [crates/types/src/pfusdc_tier4_types.rs](https://github.com/postfiatorg/postfiatl1v2/blob/774094570d38b366d2393ac8a57e9b86260efdb4/crates/types/src/pfusdc_tier4_types.rs) | Required genesis for both pfUSDC witness structs; no optional/default fallback. |
| [ops/withdraw/rehearsal.rs](https://github.com/postfiatorg/postfiatl1v2/blob/774094570d38b366d2393ac8a57e9b86260efdb4/ops/withdraw/rehearsal.rs) | Snapshot genesis supplied. No build/run claimed; author reports pre-existing builder incompatibility and legacy-only signer. |
| [programs/pftl-uniswap-receipt-v2/fixtures/delayed-update-after.json](https://github.com/postfiatorg/postfiatl1v2/blob/774094570d38b366d2393ac8a57e9b86260efdb4/programs/pftl-uniswap-receipt-v2/fixtures/delayed-update-after.json) | Only required genesis added; other parsed JSON identical to base. |
| [programs/pftl-uniswap-receipt-v2/fixtures/delayed-update.json](https://github.com/postfiatorg/postfiatl1v2/blob/774094570d38b366d2393ac8a57e9b86260efdb4/programs/pftl-uniswap-receipt-v2/fixtures/delayed-update.json) | Only required genesis added; other parsed JSON identical to base. |
| [programs/pftl-uniswap-receipt-v2/fixtures/export.json](https://github.com/postfiatorg/postfiatl1v2/blob/774094570d38b366d2393ac8a57e9b86260efdb4/programs/pftl-uniswap-receipt-v2/fixtures/export.json) | Re-signed synthetic export-chain fixture; recursive comparison restricts delta to genesis, signed hashes/ids and signatures. |
| [programs/pftl-uniswap-receipt-v2/fixtures/gap-block.json](https://github.com/postfiatorg/postfiatl1v2/blob/774094570d38b366d2393ac8a57e9b86260efdb4/programs/pftl-uniswap-receipt-v2/fixtures/gap-block.json) | Re-signed synthetic export-chain fixture; recursive comparison restricts delta to genesis, signed hashes/ids and signatures. |
| [programs/pftl-uniswap-receipt-v2/fixtures/later-block.json](https://github.com/postfiatorg/postfiatl1v2/blob/774094570d38b366d2393ac8a57e9b86260efdb4/programs/pftl-uniswap-receipt-v2/fixtures/later-block.json) | Re-signed synthetic export-chain fixture; recursive comparison restricts delta to genesis, signed hashes/ids and signatures. |
| [programs/pftl-uniswap-receipt-v2/fixtures/rotation-child.json](https://github.com/postfiatorg/postfiatl1v2/blob/774094570d38b366d2393ac8a57e9b86260efdb4/programs/pftl-uniswap-receipt-v2/fixtures/rotation-child.json) | Only required genesis added; other parsed JSON identical to base. |
| [programs/pftl-uniswap-receipt-v2/fixtures/rotation.json](https://github.com/postfiatorg/postfiatl1v2/blob/774094570d38b366d2393ac8a57e9b86260efdb4/programs/pftl-uniswap-receipt-v2/fixtures/rotation.json) | Only required genesis added; other parsed JSON identical to base. |
| [scripts/test-public-artifact-policy](https://github.com/postfiatorg/postfiatl1v2/blob/774094570d38b366d2393ac8a57e9b86260efdb4/scripts/test-public-artifact-policy) | Only export binary expected digest changes; independently checked against exact bytes. |

## Claim-to-evidence map

| Claim | Exact evidence |
|---|---|
| Hash, chain, protocol and signed domain remain connected | `crates/pfusdc_proofs/src/lib.rs:232`; original native authentication, changed-genesis and recomputed-genesis methods in `review586.rs`; raw `head-isolated-final.stdout`. |
| Complete compact export succeeds and incorrect form fails | `full_receipt_and_checkpoint_boundary_matrix` and `full_receipt_wrong_form_at_ancestry_and_target_refused`; full native PASS/error lines, not the author's no-root sentinel. |
| Packet/archive checks still apply | `full_compact_receipt_keeps_payload_and_receipt_checks`; successful baseline then distinct payload/amount rejection output. |
| Witness migration is mandatory | Four changed source structs and host builder coverage; `required_genesis_json_migration_for_three_witness_types`. The separate pfUSDC egress malformed-JSON attempt failed for an unrelated required nested field, was removed, and is not counted as proof. |
| Fixture and ABI migration stays narrow | `source_controls.py` recursive parsed comparison, allowed changed-field names, exact changed-word indices and binary SHA256; full `source-controls.stdout`. |
| Program identity not established by native results | Unchanged V2 metadata/contract/main/build hashes printed by source controls, changed linked crate, and build-system source trace. No SP1 result asserted. |
| Upstream behavior compared with base | `base-isolated` passes 1+16+9 tests (one ignored); `head-isolated` passes lane1/Uniswap20 before reviewer-harness failure; `head-isolated-final` passes Uniswap20, own7, pfUSDC13 (one ignored). |

The newer head `a5140c658978d593327893c4a900751385a5face` was observed during publication preflight. Its public source includes `compact_vote_export_verifies_in_full`, `each_genesis_binding_and_the_signed_domain_are_checked_alone`, a restored hash-after-lane-lookup helper and the synthetic test-support crypto-callsite entry. These are author changes, not this review's deliverables. They explain why this review makes no unresolved current coverage finding. No newer-head execution is claimed.

## Commands and actual execution limits

Python 3.13 and installed Cargo/Rust on macOS; two Cargo jobs, two test threads. Native commands are recorded verbatim in each `.run.json`, including elapsed timestamps and exit codes. `run_native.py` runs them with their stated working tree. Final trustworthy comparisons use separate `target-source` and `target-base-source` directories. All production files stay byte-identical to their pinned source; only `crates/pftl_uniswap_proofs/tests/review586.rs` is added for review.

Initial offline head resolution failed because the exact locked serde_json version was absent (exit101); an ordinary locked registry fetch/test succeeded. An initial base run sharing an earlier target directory then erroneously saw the head's genesis fields. Its exit101 is retained and superseded by a clean isolated base build, which passed. The reviewer harness initially used a non-Clone type; the next revision used an unsuitable Uniswap receipt to test pfUSDC egress deserialization and failed on `tx_id`. Both failures are included and explicitly excluded from PR findings. The final harness restricts that native JSON check to three appropriate types. The source-only fourth-type requirement and author's actual egress tests are separately identified.

The captured stdout/stderr below are complete for these recorded commands; only the absolute review prefix and earlier shared target prefix are replaced with `<REVIEW_ROOT>` and `<SHARED_PRIOR_TARGET>`. No diagnostic, assertion or summary line is silently dropped. The final runner is included, with per-run JSON preserving earlier shared-target usage. Fresh replay writes new raw logs on the replaying machine.

Not run: SP1 builds/execution/proving, live node/RPC, Solidity/Forge suite, deployment, archived production witness migration, full-node/prover builds, offline withdrawal rehearsal, full workspace tests, proof-cost benchmarks. The ignored pfUSDC Solana rehearsal remains ignored. Fixed test keys are public synthetic material, not production credentials. Native success does not establish a real deployed bridge's configuration or safety.

## Replay from this single report

Save this immutable file as `REPORT.md` in an empty directory. Extract and hash-check its embedded files with the snippet below; run `python3 replay.py`. Requires Python3.13, Rust/Cargo, normal public GitHub/registry network access and disk for two source archives and one native build. No authentication, paid service, validator or RPC is used. Archive SHA256 pins are checked before extraction. Replay runs the 103 offline source/fixture assertions and all seven original native methods in a fresh head target directory. It does not rerun the already-recorded unchanged author suites, SP1 or the newer PR head.

```python
import hashlib,json,pathlib,re
text=pathlib.Path('REPORT.md').read_text()
for name,body in re.findall(r'<!-- BEGIN FILE ([^\n]+) -->\n```[^\n]*\n(.*?)\n```\n<!-- END FILE -->',text,re.S):
    dest=pathlib.Path(name)
    assert not dest.is_absolute() and '..' not in dest.parts
    dest.parent.mkdir(parents=True,exist_ok=True)
    dest.write_text(body+'\n' if body else '')
for name,want in json.loads(pathlib.Path('packet-sha256.json').read_text()).items():
    assert hashlib.sha256(pathlib.Path(name).read_bytes()).hexdigest()==want,name
```

The report's own digest and anonymous publication/replay proof are recorded with submission; a file cannot contain its own checksum.

## Embedded replay sources and raw results

<!-- BEGIN FILE review586.rs -->
```rust
//! Independent PR586 review controls. Public fixtures and fixed synthetic keys only.
//! DRavlic owns the implementation, fixtures and signing helpers used here.
use postfiat_pftl_uniswap_proofs::*;
use postfiat_pftl_uniswap_proofs::v2::ExportProofInput;
use postfiat_pfusdc_proofs::authenticated_compact_vote_activation_height;
use postfiat_pfusdc_proofs::test_support::{seeded_committee, signing_form, signed_archived_block};
use postfiat_types::PfUsdcCheckpointProofWitnessV1;
use serde_json::{json, Value};

fn original() -> ExportProofInput {
    serde_json::from_str(include_str!("../../../programs/pftl-uniswap-receipt-v2/fixtures/export.json")).unwrap()
}
fn witness(input: &ExportProofInput) -> &PftlUniswapReceiptProofWitnessV1 {
    match input { ExportProofInput::Receipt { witness, .. } => witness, _ => unreachable!() }
}
fn witness_mut(input: &mut ExportProofInput) -> &mut PftlUniswapReceiptProofWitnessV1 {
    match input { ExportProofInput::Receipt { witness, .. } => witness, _ => unreachable!() }
}
fn checkpoint(w: &PftlUniswapReceiptProofWitnessV1) -> PftlUniswapCheckpointProofWitnessV1 {
    PftlUniswapCheckpointProofWitnessV1 {
        schema: PFTL_UNISWAP_CHECKPOINT_PROOF_WITNESS_SCHEMA_V1.into(),
        chain_id:w.chain_id.clone(), genesis_hash:w.genesis_hash.clone(), genesis:w.genesis.clone(),
        protocol_version:w.protocol_version, prior_checkpoint_block_id:w.prior_checkpoint_block_id.clone(),
        finality_ancestry:w.finality_ancestry.clone(), block:w.block.clone(),
        committee_epoch:w.committee_epoch, committee:w.committee.clone(),
    }
}
// Unlike the author's compact receipt controls, this retains the actual receipt root,
// route, fee policy, Merkle proof and packet and reaches a successful full guest result.
fn resigned(activation: Option<u64>, force_wrong_at: Option<u64>) -> ExportProofInput {
    let mut input = original();
    let ExportProofInput::Receipt { witness:w, target_payload_json, .. } = &mut input else { unreachable!() };
    w.genesis.compact_vote_activation_height = activation;
    w.genesis_hash = w.genesis.validated_hash().unwrap();
    let (validators, keys) = seeded_committee(1);
    let mut parent = w.prior_checkpoint_block_id.clone();
    for step in &mut w.finality_ancestry {
        let h=&step.block.header;
        let compact=activation.is_some_and(|a| h.height>=a) ^ (force_wrong_at==Some(h.height));
        let set=signing_form(&validators,h.height,compact);
        step.block=signed_archived_block(&w.chain_id,&w.genesis_hash,w.protocol_version,step.committee_epoch,
            &set,&keys,h.height,parent,h.state_root.clone(),h.pftl_uniswap_receipt_root.clone(),
            &h.batch_kind,h.batch_id.clone(),&step.governance_payload_json);
        parent=step.block.header.block_hash.clone();
    }
    let h=&w.block.header;
    let compact=activation.is_some_and(|a| h.height>=a) ^ (force_wrong_at==Some(h.height));
    let set=signing_form(&validators,h.height,compact);
    w.block=signed_archived_block(&w.chain_id,&w.genesis_hash,w.protocol_version,w.committee_epoch,
        &set,&keys,h.height,parent,h.state_root.clone(),h.pftl_uniswap_receipt_root.clone(),
        &h.batch_kind,h.batch_id.clone(),target_payload_json);
    input
}

#[test]
fn full_receipt_and_checkpoint_boundary_matrix() {
    for a in [None,Some(1),Some(51),Some(52),Some(53),Some(u64::MAX)] {
        let input=resigned(a,None);
        let w=witness(&input);
        let values=input.verify().unwrap();
        assert_eq!(values.len(),41*32);
        assert!(verify_pftl_uniswap_receipt_witness_v1(w).is_ok());
        assert!(verify_pftl_uniswap_receipt_witness_v2(w).is_ok());
        assert_eq!(verify_pftl_uniswap_checkpoint_witness_v1(&checkpoint(w)).unwrap().finalized_height,52);
        let cp=ExportProofInput::Checkpoint { target_payload_json:"[]".into(),witness:Box::new(checkpoint(w)) };
        assert_eq!(cp.verify().unwrap().len(),12*32);
        println!("PASS full receipt + both checkpoint entrypoints activation={a:?} heights51,52");
    }
}

#[test]
fn full_receipt_wrong_form_at_ancestry_and_target_refused() {
    for a in [None,Some(51),Some(52),Some(53)] {
        for height in [51,52] {
            let input=resigned(a,Some(height));
            let err=input.verify().unwrap_err();
            assert!(err.contains("consensus"),"{err}");
            println!("PASS wrong form refused activation={a:?} wrong_height={height}: {err}");
        }
    }
}

#[test]
fn recomputing_attacker_genesis_hash_cannot_reuse_old_signed_chain() {
    let mut input=resigned(Some(52),None);
    assert!(input.verify().is_ok());
    let w=witness_mut(&mut input);
    w.genesis.compact_vote_activation_height=Some(51);
    w.genesis_hash=w.genesis.validated_hash().unwrap();
    assert_eq!(authenticated_compact_vote_activation_height(&w.genesis,&w.chain_id,&w.genesis_hash,w.protocol_version).unwrap(),Some(51));
    let err=input.verify().unwrap_err();
    assert!(err.contains("domain mismatch"),"{err}");
    println!("PASS self-consistent altered genesis rejected by existing signed domain: {err}");
}

#[test]
fn authentication_binds_chain_protocol_and_genesis_and_validates_policy() {
    let input=resigned(Some(52),None);let w=witness(&input);
    for (name,chain,hash,protocol) in [
        ("chain","different-chain".to_string(),w.genesis_hash.clone(),w.protocol_version),
        ("protocol",w.chain_id.clone(),w.genesis_hash.clone(),w.protocol_version+1),
        ("hash",w.chain_id.clone(),"ab".repeat(48),w.protocol_version),
    ] {
        let e=authenticated_compact_vote_activation_height(&w.genesis,&chain,&hash,protocol).unwrap_err();
        assert_eq!(e,"witness genesis is not the genesis the finality check proved");
        println!("PASS {name} binding: {e}");
    }
    let mut g=w.genesis.clone();g.compact_vote_activation_height=Some(0);
    assert!(g.validated_hash().is_err());
    println!("PASS zero activation rejected by genesis validation");
}

#[test]
fn changed_genesis_without_rehash_rejected_before_old_finality() {
    let mut input=original();let w=witness_mut(&mut input);
    w.genesis.compact_vote_activation_height=Some(52);
    assert_eq!(input.verify().unwrap_err(),"witness genesis is not the genesis the finality check proved");
    println!("PASS changed activation with original genesis hash refused");
}

#[test]
fn full_compact_receipt_keeps_payload_and_receipt_checks() {
    let input=resigned(Some(51),None);assert!(input.verify().is_ok());
    let mut changed:ExportProofInput=serde_json::from_value(serde_json::to_value(&input).unwrap()).unwrap();
    if let ExportProofInput::Receipt {target_payload_json,..}=&mut changed { *target_payload_json="[1]".into(); }
    let e=changed.verify().unwrap_err();println!("PASS changed archive rejected: {e}");
    let mut changed:ExportProofInput=serde_json::from_value(serde_json::to_value(&input).unwrap()).unwrap();witness_mut(&mut changed).mint_packet.mint_amount_atoms+=1;
    let e=changed.verify().unwrap_err();println!("PASS changed packet amount rejected: {e}");
}

fn missing_and_null<T: serde::de::DeserializeOwned>(mut v:Value,name:&str) {
    v.as_object_mut().unwrap().remove("genesis");
    let err=serde_json::from_value::<T>(v.clone()).err().expect("missing genesis rejected").to_string();
    assert!(err.contains("missing field `genesis`"),"{name}: {err}");
    v["genesis"]=Value::Null;
    let err=serde_json::from_value::<T>(v).err().expect("null genesis rejected").to_string();
    assert!(err.contains("invalid type: null"),"{name}: {err}");
    println!("PASS {name} missing and null genesis rejected");
}

#[test]
fn required_genesis_json_migration_for_three_witness_types() {
    let input=original();let w=witness(&input);
    let v=serde_json::to_value(w).unwrap();
    missing_and_null::<PftlUniswapReceiptProofWitnessV1>(v.clone(),"Uniswap receipt");
    let cp=serde_json::to_value(checkpoint(w)).unwrap();
    missing_and_null::<PftlUniswapCheckpointProofWitnessV1>(cp.clone(),"Uniswap checkpoint");
    // pfUSDC checkpoint has the same structural fields, with its own schema string.
    let mut pfcp=cp;pfcp["schema"]=json!("postfiat-pfusdc-checkpoint-proof-witness-v1");
    let _:PfUsdcCheckpointProofWitnessV1=serde_json::from_value(pfcp.clone()).unwrap();
    missing_and_null::<PfUsdcCheckpointProofWitnessV1>(pfcp,"pfUSDC checkpoint");
    // pfUSDC egress uses a different receipt; covered by unchanged upstream
    // egress tests and the four-field source inventory, not this JSON control.
    let roundtrip:ExportProofInput=serde_json::from_value(serde_json::to_value(&input).unwrap()).unwrap();
    assert_eq!(roundtrip.verify().unwrap(),input.verify().unwrap());
    println!("PASS complete receipt JSON roundtrip preserves proof public values");
}
```
<!-- END FILE -->

<!-- BEGIN FILE source_controls.py -->
```python
#!/usr/bin/env python3
"""Independent, offline PR586 source/fixture migration controls; no RPC or secrets."""
import argparse, hashlib, json, re
from pathlib import Path

ap=argparse.ArgumentParser();ap.add_argument('head');ap.add_argument('base');ap.add_argument('inventory');args=ap.parse_args()
h,b=Path(args.head),Path(args.base);rows=json.loads(Path(args.inventory).read_text());checks=0
def check(ok,label):
    global checks
    assert ok,label
    checks+=1;print(f'PASS {checks}: {label}')
def digest(p):return hashlib.sha256(p.read_bytes()).hexdigest()
check(len(rows)==22,'all 22 changed paths inventoried')
for row in rows:
    path=row['path'];hp=h/path;bp=b/path
    check(digest(hp)==row['headSha256'],f'head SHA256 {path}')
    check((digest(bp) if bp.exists() else None)==row['baseSha256'],f'base SHA256 {path}')
    data=hp.read_bytes();blob=hashlib.sha1(b'blob '+str(len(data)).encode()+b'\0'+data).hexdigest()
    check(blob==row['githubHeadBlobSha'],f'GitHub changed-file blob identity {path}')

fd=Path('programs/pftl-uniswap-receipt-v2/fixtures')
for name in ['rotation','rotation-child','delayed-update','delayed-update-after']:
    before=json.loads((b/fd/f'{name}.json').read_text());after=json.loads((h/fd/f'{name}.json').read_text())
    genesis=after['witness'].pop('genesis')
    check(after==before,f'{name}: only genesis was added; original signed payloads retained')
    check(genesis.get('compact_vote_activation_height') is None,f'{name}: legacy activation policy unchanged')

def diffs(a,z,p=''):
    if isinstance(a,dict) and isinstance(z,dict):
        for k in sorted(a.keys()|z.keys()):
            if k not in a or k not in z:yield p+'/'+k
            else:yield from diffs(a[k],z[k],p+'/'+k)
    elif isinstance(a,list) and isinstance(z,list) and len(a)==len(z):
        for i,(x,y) in enumerate(zip(a,z)):yield from diffs(x,y,p+'/'+str(i))
    elif a!=z:yield p

allowed={'signature_hex','certificate_id','block_id','block_hash','parent_block_id','parent_hash','payload_hash','genesis_hash'}
for name in ['export','later-block','gap-block']:
    before=json.loads((b/fd/f'{name}.json').read_text());after=json.loads((h/fd/f'{name}.json').read_text())
    delta=list(diffs(before,after));unexpected=[p for p in delta if p!='/witness/genesis' and p.rsplit('/',1)[-1] not in allowed]
    check(not unexpected,f'{name}: migration changed only genesis/domain commitments/signatures: {unexpected}')
    print('DIFF_PATHS',name,json.dumps(delta))
    check(bool(delta),f'{name}: comparison actually detected migration')

binary=Path('crates/ethereum-contracts/test/fixtures/navcoin-export-values.bin')
x,y=(b/binary).read_bytes(),(h/binary).read_bytes()
check(len(x)==len(y)==41*32,'export ABI remains 41 static words')
changed=[i for i in range(41) if x[i*32:(i+1)*32]!=y[i*32:(i+1)*32]]
print('CHANGED_ABI_WORDS_ZERO_BASED',changed)
check(len(changed)==6,'exactly six export ABI words changed')
policy=(h/'scripts/test-public-artifact-policy').read_text()
check(digest(h/binary) in policy,'artifact-policy digest matches new binary exactly')
for name in ['navcoin-rotation-values.bin','navcoin-rotation-child-values.bin']:
    f=Path('crates/ethereum-contracts/test/fixtures')/name
    check((h/f).read_bytes()==(b/f).read_bytes(),f'{name}: unchanged bytes')
ex=json.loads((h/fd/'export.json').read_text())
gh=ex['witness']['genesis_hash'];sol=(h/'crates/ethereum-contracts/test/PFTLReceiptFinalityVerifierV2.t.sol').read_text()
check(f'hex"{gh}"' in sol,'Solidity test pin names exact migrated export genesis hash')

references=['programs/pftl-uniswap-receipt-v2/src/main.rs','programs/pftl-uniswap-receipt-v2/program-info.json',
 'programs/pftl-uniswap-receipt-v2/build.sh','programs/pftl-uniswap-receipt-v2/Cargo.toml',
 'crates/ethereum-contracts/src/PFTLReceiptFinalityVerifierV2.sol','crates/pft_lane_proofs/src/lib.rs','Cargo.lock']
for f in references:
    check((h/f).read_bytes()==(b/f).read_bytes(),f'unchanged identity/reference file {f}')
    print('REFERENCE_SHA256',f,digest(h/f))
info=json.loads((h/references[1]).read_text());contract=(h/references[4]).read_text()
check(info['program_vkey'] in contract,'recorded program identity and contract key agree with each other')
check('path = "../../crates/pftl_uniswap_proofs"' in (h/references[3]).read_text(),'guest links changed proof crate')
check((h/'crates/pftl_uniswap_proofs/src/lib.rs').read_bytes()!=(b/'crates/pftl_uniswap_proofs/src/lib.rs').read_bytes(),'linked verifier implementation actually changed')
print('LIMITATION: unchanged metadata does not establish the new source ELF/vkey; no SP1 build or proof was run.')

node=(h/'crates/node/src/pfusdc_tier4.rs').read_text()
check(node.count('genesis: genesis.clone()')==4,'all four changed host builders supply genesis')
ops=(h/'ops/withdraw/rehearsal.rs').read_text()
check('genesis:serde_json::from_value(s["genesis"].clone())?' in ops,'withdraw rehearsal supplies snapshot genesis; execution not claimed')
lib=(h/'crates/pfusdc_proofs/src/lib.rs').read_text();start=lib.index('pub fn authenticated_compact_vote_activation_height');end=lib.index('\n}',start)
body=lib[start:end]
for term in ['genesis.validated_hash()? != genesis_hash','genesis.chain_id != chain_id','genesis.protocol_version != protocol_version']:
    check(term in body,f'authentication source trace {term}')
check('#[cfg(any(test, feature = "test-support"))]' in lib,'synthetic signing support is test/feature gated')
print(f'SUMMARY {checks} source/fixture assertions passed; source traces are not runtime host/SP1 evidence.')
```
<!-- END FILE -->

<!-- BEGIN FILE inventory.json -->
```json
[
  {
    "path": "crates/ethereum-contracts/test/PFTLReceiptFinalityVerifierV2.t.sol",
    "githubHeadBlobSha": "7666c6c9fcae8c56ebc7caa2fd952c4023eef147",
    "headSha256": "410593877aad8d8f13a3109a6f3e206b7acc5d623a006f410735d82dbe115c01",
    "baseSha256": "ae5c9a71d72324b3c8dea443a1702517a4ffd13d1eb3be9956c1b06e41c9ae68",
    "headUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/774094570d38b366d2393ac8a57e9b86260efdb4/crates/ethereum-contracts/test/PFTLReceiptFinalityVerifierV2.t.sol",
    "baseUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/4ef57b03c17833125565c86c72e454ec3c59e5f6/crates/ethereum-contracts/test/PFTLReceiptFinalityVerifierV2.t.sol"
  },
  {
    "path": "crates/ethereum-contracts/test/fixtures/navcoin-export-values.bin",
    "githubHeadBlobSha": "82c9a165f2887fcb909261207b3764c7d3aa10db",
    "headSha256": "9d503dcd153004c7d8f9bc458603dcc8b1660fd9cf42da9589e69140d00bd8b0",
    "baseSha256": "49518fe6512643780ee3c003e868a36666c10e2d128a5aa208794a8235784726",
    "headUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/774094570d38b366d2393ac8a57e9b86260efdb4/crates/ethereum-contracts/test/fixtures/navcoin-export-values.bin",
    "baseUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/4ef57b03c17833125565c86c72e454ec3c59e5f6/crates/ethereum-contracts/test/fixtures/navcoin-export-values.bin"
  },
  {
    "path": "crates/node/src/pfusdc_tier4.rs",
    "githubHeadBlobSha": "4eff71a6e4c55097d311a166533d726653c58a54",
    "headSha256": "d8a2b64dbe57e23ae480b8a129d388800a072b6d513208bec6d251a1f7605458",
    "baseSha256": "30ea50acb642ba86cc26dea923b9baa44447b5958e95276146617f07ac47194f",
    "headUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/774094570d38b366d2393ac8a57e9b86260efdb4/crates/node/src/pfusdc_tier4.rs",
    "baseUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/4ef57b03c17833125565c86c72e454ec3c59e5f6/crates/node/src/pfusdc_tier4.rs"
  },
  {
    "path": "crates/pftl_uniswap_proofs/Cargo.toml",
    "githubHeadBlobSha": "e98ace2e43be7dfad192151b63711b6a1a2f14d3",
    "headSha256": "43dc68f2261118184e24a0c16b124743c68a26ed2c9190ee04aa8935f6611062",
    "baseSha256": "34bf240e6064c2cc8a0b250a57ee0f6a2d04735df23524002f948796bb4880f6",
    "headUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/774094570d38b366d2393ac8a57e9b86260efdb4/crates/pftl_uniswap_proofs/Cargo.toml",
    "baseUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/4ef57b03c17833125565c86c72e454ec3c59e5f6/crates/pftl_uniswap_proofs/Cargo.toml"
  },
  {
    "path": "crates/pftl_uniswap_proofs/src/lib.rs",
    "githubHeadBlobSha": "d80cddd54b8fb7fc861bb747fb70bf097f032a3a",
    "headSha256": "6633d48e60864c7eae135c5445220fc166de57bcbd061f187bb5aead5cae2ad9",
    "baseSha256": "a8b66b5550a1cda2e2b41a3e783bd1bc9d6ac3d9386d3cedee12be7ab69d876d",
    "headUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/774094570d38b366d2393ac8a57e9b86260efdb4/crates/pftl_uniswap_proofs/src/lib.rs",
    "baseUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/4ef57b03c17833125565c86c72e454ec3c59e5f6/crates/pftl_uniswap_proofs/src/lib.rs"
  },
  {
    "path": "crates/pftl_uniswap_proofs/src/tests.rs",
    "githubHeadBlobSha": "fb25ed33fdfebb6c7061f92e61cdcccfd6442b80",
    "headSha256": "1b936e81e56fbc9a146f3a9deabf87569f6ca745374d22b3f8f182162846b2b6",
    "baseSha256": "5437b85a3560ed5863785815552f6a6afedadfcf705c364b4cfab7095be1e184",
    "headUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/774094570d38b366d2393ac8a57e9b86260efdb4/crates/pftl_uniswap_proofs/src/tests.rs",
    "baseUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/4ef57b03c17833125565c86c72e454ec3c59e5f6/crates/pftl_uniswap_proofs/src/tests.rs"
  },
  {
    "path": "crates/pftl_uniswap_proofs/src/v2.rs",
    "githubHeadBlobSha": "495afa664f8a8688868c825712a278d1aa48d1e0",
    "headSha256": "cae3e2eaee7a207709cac4528ec17565469e341918a900802e717e1681c4ae31",
    "baseSha256": "12e18edb0d268a84a8b744c7203b6987525222ea5632d160e6e5a5c604ddeaae",
    "headUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/774094570d38b366d2393ac8a57e9b86260efdb4/crates/pftl_uniswap_proofs/src/v2.rs",
    "baseUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/4ef57b03c17833125565c86c72e454ec3c59e5f6/crates/pftl_uniswap_proofs/src/v2.rs"
  },
  {
    "path": "crates/pfusdc_proofs/Cargo.toml",
    "githubHeadBlobSha": "2fb6dd31b3851e6cdd6f091b7e339cbd75167d01",
    "headSha256": "ccbf86905c8c233798f10cf6155b2493b310d7805de0f6bd16d370b114a19812",
    "baseSha256": "901eecfd1cccf59d6bc531c51a0d4982b614b5b0e350e3fb26e668672f052c36",
    "headUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/774094570d38b366d2393ac8a57e9b86260efdb4/crates/pfusdc_proofs/Cargo.toml",
    "baseUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/4ef57b03c17833125565c86c72e454ec3c59e5f6/crates/pfusdc_proofs/Cargo.toml"
  },
  {
    "path": "crates/pfusdc_proofs/src/lib.rs",
    "githubHeadBlobSha": "fbc15bc6eac3695b27e743edb8d91acb11cae593",
    "headSha256": "e7c5b7e1346a5af6af51885f91933290d8dfb4f4c1c1ad4e31eb81d6c2e8d44c",
    "baseSha256": "afeb05d6ac0f893180c0128c3fb8362a50b57a5d881eddb749890f7c7d119705",
    "headUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/774094570d38b366d2393ac8a57e9b86260efdb4/crates/pfusdc_proofs/src/lib.rs",
    "baseUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/4ef57b03c17833125565c86c72e454ec3c59e5f6/crates/pfusdc_proofs/src/lib.rs"
  },
  {
    "path": "crates/pfusdc_proofs/src/test_support.rs",
    "githubHeadBlobSha": "b8588fce1c1030f35c75a4627e53308a9e8722d2",
    "headSha256": "040696f99a77021b23e13a4fd6afff686e721f1fdc50c39a10f5126086ce12f0",
    "baseSha256": null,
    "headUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/774094570d38b366d2393ac8a57e9b86260efdb4/crates/pfusdc_proofs/src/test_support.rs",
    "baseUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/4ef57b03c17833125565c86c72e454ec3c59e5f6/crates/pfusdc_proofs/src/test_support.rs"
  },
  {
    "path": "crates/pfusdc_proofs/src/tests.rs",
    "githubHeadBlobSha": "301f31f469611a734c533344029d31a4b93df84e",
    "headSha256": "f1e755e6c37202c8ac627fad20364d93e2b0204c6e4ae4e374a2b38285500094",
    "baseSha256": "6fb52c5216112d9a6c60acf02ee473543e51d3e0c1cd0e42ec851ae73ee43d89",
    "headUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/774094570d38b366d2393ac8a57e9b86260efdb4/crates/pfusdc_proofs/src/tests.rs",
    "baseUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/4ef57b03c17833125565c86c72e454ec3c59e5f6/crates/pfusdc_proofs/src/tests.rs"
  },
  {
    "path": "crates/types/src/external_lane_egress_types.rs",
    "githubHeadBlobSha": "6d5f7cbbd810a2a8ec6f9af31a21fb9ec269b623",
    "headSha256": "89370f7704fc7173e3fb47955f72fa0a6b4bb7fc528ab673ba680cb0e324d10f",
    "baseSha256": "fcfe3758c93f8c62bc673249bb2246df9d147d367ab34bd1daa6656221912274",
    "headUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/774094570d38b366d2393ac8a57e9b86260efdb4/crates/types/src/external_lane_egress_types.rs",
    "baseUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/4ef57b03c17833125565c86c72e454ec3c59e5f6/crates/types/src/external_lane_egress_types.rs"
  },
  {
    "path": "crates/types/src/pfusdc_tier4_types.rs",
    "githubHeadBlobSha": "da688c3b666ea50e8787f4f939f7fa15f89246cf",
    "headSha256": "c15c961086468d7048010f19b3f757e11fd74c0d2ce1360410a248730afb0c36",
    "baseSha256": "3160d5b33ad4a8684158f3f25ab2c5eb33d28228ba2e68036657290834360bae",
    "headUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/774094570d38b366d2393ac8a57e9b86260efdb4/crates/types/src/pfusdc_tier4_types.rs",
    "baseUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/4ef57b03c17833125565c86c72e454ec3c59e5f6/crates/types/src/pfusdc_tier4_types.rs"
  },
  {
    "path": "ops/withdraw/rehearsal.rs",
    "githubHeadBlobSha": "b9b3f42ee01647c209354b9fea8b1e799a0e9a1b",
    "headSha256": "3cb503ef29f8f5536d748098d1f9fb8027fbea864a1086d3448af5dd02201db7",
    "baseSha256": "1b008f74dc35af48c63bc611e21b35ffc67d5baf312a663ef362e3b179971b98",
    "headUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/774094570d38b366d2393ac8a57e9b86260efdb4/ops/withdraw/rehearsal.rs",
    "baseUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/4ef57b03c17833125565c86c72e454ec3c59e5f6/ops/withdraw/rehearsal.rs"
  },
  {
    "path": "programs/pftl-uniswap-receipt-v2/fixtures/delayed-update-after.json",
    "githubHeadBlobSha": "2bd76846422f60c313f807d240acfc507ef33c88",
    "headSha256": "30a94ca24198ac66a53766097fafef405ce6912729aaf732fd68a05c179f44c4",
    "baseSha256": "cd7ea54e7e8c0473910bac1ecbb0ab831a8fd542aac858f55c807cc2e384051f",
    "headUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/774094570d38b366d2393ac8a57e9b86260efdb4/programs/pftl-uniswap-receipt-v2/fixtures/delayed-update-after.json",
    "baseUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/4ef57b03c17833125565c86c72e454ec3c59e5f6/programs/pftl-uniswap-receipt-v2/fixtures/delayed-update-after.json"
  },
  {
    "path": "programs/pftl-uniswap-receipt-v2/fixtures/delayed-update.json",
    "githubHeadBlobSha": "a31a399f836faef54a26181c1d8ab1c863ecfe72",
    "headSha256": "18b88fa4b2c9a2393a6553dada5b750726eda5337cfbca755ab4f1174d184c0a",
    "baseSha256": "95bb47305c08d400d05f66d823f20170f17d8fed56c84474bf4b3f6843f8d4ea",
    "headUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/774094570d38b366d2393ac8a57e9b86260efdb4/programs/pftl-uniswap-receipt-v2/fixtures/delayed-update.json",
    "baseUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/4ef57b03c17833125565c86c72e454ec3c59e5f6/programs/pftl-uniswap-receipt-v2/fixtures/delayed-update.json"
  },
  {
    "path": "programs/pftl-uniswap-receipt-v2/fixtures/export.json",
    "githubHeadBlobSha": "15172a9fdb9199a8d08e99d9838bb6951d45e6b6",
    "headSha256": "ee3a555a8dc778d25c4467b24e77818e500be610eb4efbd36f4c3f884c73f725",
    "baseSha256": "46e3bc5ba1e45c535e22a66af8e33f9a64dd6a6d078fa4b7b98023cc47e252a1",
    "headUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/774094570d38b366d2393ac8a57e9b86260efdb4/programs/pftl-uniswap-receipt-v2/fixtures/export.json",
    "baseUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/4ef57b03c17833125565c86c72e454ec3c59e5f6/programs/pftl-uniswap-receipt-v2/fixtures/export.json"
  },
  {
    "path": "programs/pftl-uniswap-receipt-v2/fixtures/gap-block.json",
    "githubHeadBlobSha": "fb462038bcba0db5e5550b40317892c2654b87df",
    "headSha256": "b5b630db55e52028ebb145c98caf406a439775f7e1685f37f93141c24a0c537a",
    "baseSha256": "a6a820e8ffc7d821b864b6e608e000a300586ca0203ebfc0d14cc306be3c2794",
    "headUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/774094570d38b366d2393ac8a57e9b86260efdb4/programs/pftl-uniswap-receipt-v2/fixtures/gap-block.json",
    "baseUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/4ef57b03c17833125565c86c72e454ec3c59e5f6/programs/pftl-uniswap-receipt-v2/fixtures/gap-block.json"
  },
  {
    "path": "programs/pftl-uniswap-receipt-v2/fixtures/later-block.json",
    "githubHeadBlobSha": "7e5b4d75243f6986f47814eb46d3868e3441ed37",
    "headSha256": "b63e835f859ba01a340229394d88d81655b6c4c9dd7106af496f9d408271fa02",
    "baseSha256": "35f370793318039de8fdf7d5b2a81efaad63b6385d3526b27b0537482550f8c9",
    "headUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/774094570d38b366d2393ac8a57e9b86260efdb4/programs/pftl-uniswap-receipt-v2/fixtures/later-block.json",
    "baseUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/4ef57b03c17833125565c86c72e454ec3c59e5f6/programs/pftl-uniswap-receipt-v2/fixtures/later-block.json"
  },
  {
    "path": "programs/pftl-uniswap-receipt-v2/fixtures/rotation-child.json",
    "githubHeadBlobSha": "5c8cc6922949ee71391c07b311926af296229db5",
    "headSha256": "c3939c2268ab66dc4d77fe4c24d5152be0b74a31108bdcfa4e33f308140006a0",
    "baseSha256": "069a6119d9a138e8c647e4ed1db1206e8c9513eeb66950bb1c6335e13a1b21ed",
    "headUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/774094570d38b366d2393ac8a57e9b86260efdb4/programs/pftl-uniswap-receipt-v2/fixtures/rotation-child.json",
    "baseUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/4ef57b03c17833125565c86c72e454ec3c59e5f6/programs/pftl-uniswap-receipt-v2/fixtures/rotation-child.json"
  },
  {
    "path": "programs/pftl-uniswap-receipt-v2/fixtures/rotation.json",
    "githubHeadBlobSha": "ed7d60bf8c1148f51475f88fbc733e1703e005ee",
    "headSha256": "2b11e2f9205d7b35dce47707fb817fe0c4d679d112e7cb8e407a3ea73a67501c",
    "baseSha256": "c5b97645c57874f97371d9f717054b1eb3048ae34c288b6e573e040ed19e8922",
    "headUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/774094570d38b366d2393ac8a57e9b86260efdb4/programs/pftl-uniswap-receipt-v2/fixtures/rotation.json",
    "baseUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/4ef57b03c17833125565c86c72e454ec3c59e5f6/programs/pftl-uniswap-receipt-v2/fixtures/rotation.json"
  },
  {
    "path": "scripts/test-public-artifact-policy",
    "githubHeadBlobSha": "7682d16c299309b98e62a2bf1e0d65be088664fa",
    "headSha256": "5517999d160ad00a78caa6cd95b3be2266c6bc425d74818fea6af5479de63234",
    "baseSha256": "d7a8e437e94f066867464cb44f2d68d321c87cadbf81097e6e18d9d8044c5265",
    "headUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/774094570d38b366d2393ac8a57e9b86260efdb4/scripts/test-public-artifact-policy",
    "baseUrl": "https://github.com/postfiatorg/postfiatl1v2/blob/4ef57b03c17833125565c86c72e454ec3c59e5f6/scripts/test-public-artifact-policy"
  }
]
```
<!-- END FILE -->

<!-- BEGIN FILE replay.py -->
```python
#!/usr/bin/env python3
"""Replay this review from public source archives; no credentials, node or RPC."""
import hashlib,json,os,shutil,subprocess,tarfile,urllib.request
from pathlib import Path
P=Path(__file__).resolve().parent
sources=[('head','774094570d38b366d2393ac8a57e9b86260efdb4','75364429dc090659b07010989e147a5c01744de8cb12cdf816a634df09142eb2'),
         ('base','4ef57b03c17833125565c86c72e454ec3c59e5f6','e74778e12749f78d8a2bc3816ed826a86d3878626bb1732181371a4549927799')]
for name,sha,expected in sources:
    archive=P/(name+'.tar.gz')
    if not archive.exists():
        with urllib.request.urlopen('https://codeload.github.com/postfiatorg/postfiatl1v2/tar.gz/'+sha,timeout=90) as r,archive.open('wb') as w:shutil.copyfileobj(r,w)
    assert hashlib.sha256(archive.read_bytes()).hexdigest()==expected, name+' archive digest'
    target=P/name
    if not target.exists():
        stage=P/('extract-'+name);stage.mkdir(exist_ok=True)
        with tarfile.open(archive) as t:t.extractall(stage,filter='data')
        roots=list(stage.iterdir());assert len(roots)==1;roots[0].rename(target);stage.rmdir()
logs=P/'replay-logs';logs.mkdir(exist_ok=True)
def run(name,cmd,cwd,env=None):
    with (logs/(name+'.stdout')).open('w') as out,(logs/(name+'.stderr')).open('w') as err:r=subprocess.run(cmd,cwd=cwd,env=env,stdout=out,stderr=err)
    (logs/(name+'.json')).write_text(json.dumps({'argv':cmd,'cwd':str(cwd),'exitCode':r.returncode},indent=2)+'\n')
    print(name,'exit',r.returncode,flush=True)
    assert r.returncode==0,name+' failed; inspect replay-logs'
run('source-controls',['python3','source_controls.py','head','base','inventory.json'],P)
dest=P/'head/crates/pftl_uniswap_proofs/tests/review586.rs';dest.parent.mkdir(exist_ok=True);shutil.copyfile(P/'review586.rs',dest)
env=os.environ.copy();env['CARGO_BUILD_JOBS']='2';env['CARGO_TARGET_DIR']=str(P/'target-replay-head')
run('independent-native',['cargo','test','--locked','-p','postfiat-pftl-uniswap-proofs','--test','review586','--','--nocapture','--test-threads=2'],P/'head',env)
text=(logs/'independent-native.stdout').read_text();assert '7 passed; 0 failed' in text
assert 'SUMMARY 103 source/fixture assertions passed' in (logs/'source-controls.stdout').read_text()
print('REPLAY PASS: 103 source/fixture assertions and 7 independent native methods.',flush=True)
```
<!-- END FILE -->

<!-- BEGIN FILE run_native.py -->
```python
from pathlib import Path
import datetime,json,os,subprocess,sys
P=Path(__file__).resolve().parent
label,tree,*args=sys.argv[1:]
logs=P/'logs';logs.mkdir(exist_ok=True)
env=os.environ.copy();env['CARGO_BUILD_JOBS']='2'
env['CARGO_TARGET_DIR']=str(P/('target-'+tree))
cmd=['cargo','test',* ([] if env.pop('PFT_REVIEW_ALLOW_REGISTRY',None)=='1' else ['--offline']),'--locked',*args]
record={'argv':cmd,'cwd':tree,'startedAt':datetime.datetime.now(datetime.timezone.utc).isoformat(),'sharedDependencyBuildCache':False,'targetDirectory':'target-'+tree,'cargoBuildJobs':2}
with (logs/(label+'.stdout')).open('w') as out,(logs/(label+'.stderr')).open('w') as err:
 result=subprocess.run(cmd,cwd=P/tree,env=env,stdout=out,stderr=err)
record.update(exitCode=result.returncode,finishedAt=datetime.datetime.now(datetime.timezone.utc).isoformat())
(logs/(label+'.run.json')).write_text(json.dumps(record,indent=2)+'\n')
print(json.dumps(record))
print('\n'.join((logs/(label+'.stdout')).read_text().splitlines()[-10:]))
if result.returncode:print('\n'.join((logs/(label+'.stderr')).read_text().splitlines()[-25:]))
sys.exit(result.returncode)
```
<!-- END FILE -->

<!-- BEGIN FILE logs/base-isolated.run.json -->
```json
{
  "argv": [
    "cargo",
    "test",
    "--offline",
    "--locked",
    "-p",
    "postfiat-pfusdc-proofs",
    "-p",
    "postfiat-pftl-uniswap-proofs",
    "-p",
    "postfiat-pft-lane-proofs",
    "--lib",
    "--",
    "--test-threads=2"
  ],
  "cwd": "base-source",
  "startedAt": "2026-12-07T17:35:57.277443+00:00",
  "sharedDependencyBuildCache": false,
  "targetDirectory": "target-base-source",
  "cargoBuildJobs": 2,
  "exitCode": 0,
  "finishedAt": "2026-12-07T17:37:00.784003+00:00"
}
```
<!-- END FILE -->

<!-- BEGIN FILE logs/base-isolated.stderr -->
```text
   Compiling proc-macro2 v1.0.107
   Compiling unicode-ident v1.0.27
   Compiling quote v1.0.47
   Compiling libc v0.2.191
   Compiling typenum v1.20.1
   Compiling version_check v0.9.5
   Compiling cfg-if v1.0.5
   Compiling syn v2.0.119
   Compiling generic-array v0.14.7
   Compiling block-buffer v0.10.4
   Compiling crypto-common v0.1.7
   Compiling cpufeatures v0.2.17
   Compiling hybrid-array v0.4.15
   Compiling serde_core v1.0.229
   Compiling digest v0.10.7
   Compiling zeroize_derive v1.5.0
   Compiling block-buffer v0.12.1
   Compiling crypto-common v0.2.2
   Compiling keccak v0.1.6
   Compiling getrandom v0.2.17
   Compiling cpufeatures v0.3.1
   Compiling syn v3.0.10
   Compiling bytemuck v1.25.2
   Compiling const-oid v0.10.3
   Compiling zmij v1.0.23
   Compiling serde v1.0.229
   Compiling serde_derive v1.0.229
   Compiling digest v0.11.3
   Compiling safe_arch v0.7.4
   Compiling keccak v0.2.2
   Compiling rand_core v0.6.4
   Compiling sha3 v0.10.9
   Compiling zeroize v1.9.2
   Compiling sha2 v0.10.9
   Compiling serde_json v1.0.157
   Compiling bs58 v0.5.1
   Compiling rand_core v0.9.5
   Compiling rand_xoshiro v0.7.0
   Compiling solana-sdk-macro v3.0.1
   Compiling fips204 v0.4.6 (<REVIEW_ROOT>/base-source/third_party/fips204)
   Compiling sha3 v0.11.0
   Compiling wide v0.7.33
   Compiling half v1.8.3
   Compiling imbl-sized-chunks v0.2.0 (<REVIEW_ROOT>/base-source/third_party/imbl-sized-chunks)
   Compiling archery v1.2.3
   Compiling itoa v1.0.19
   Compiling memchr v2.8.3
   Compiling equivalent v1.0.3
   Compiling imbl v7.0.2
   Compiling serde_cbor v0.11.2
   Compiling postfiat-crypto-provider v0.1.0 (<REVIEW_ROOT>/base-source/crates/crypto_provider)
   Compiling solana-epoch-schedule v3.4.0
   Compiling base64 v0.22.1
   Compiling postfiat-types v0.1.0 (<REVIEW_ROOT>/base-source/crates/types)
   Compiling postfiat-mempool-dag v0.1.0 (<REVIEW_ROOT>/base-source/crates/mempool_dag)
   Compiling postfiat-ordering-fast v0.1.0 (<REVIEW_ROOT>/base-source/crates/ordering_fast)
   Compiling postfiat-consensus-cobalt v0.1.0 (<REVIEW_ROOT>/base-source/crates/consensus_cobalt)
   Compiling postfiat-pfusdc-proofs v0.1.0 (<REVIEW_ROOT>/base-source/crates/pfusdc_proofs)
   Compiling postfiat-pftl-uniswap-proofs v0.1.0 (<REVIEW_ROOT>/base-source/crates/pftl_uniswap_proofs)
   Compiling postfiat-pft-lane-proofs v0.1.0 (<REVIEW_ROOT>/base-source/crates/pft_lane_proofs)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 50.65s
     Running unittests src/lib.rs (<REVIEW_ROOT>/target-base-source/debug/deps/postfiat_pft_lane_proofs-7785313d33c93804)
     Running unittests src/lib.rs (<REVIEW_ROOT>/target-base-source/debug/deps/postfiat_pftl_uniswap_proofs-b19c241d8ea8cdca)
     Running unittests src/lib.rs (<REVIEW_ROOT>/target-base-source/debug/deps/postfiat_pfusdc_proofs-6b6318cf29a9dd73)
```
<!-- END FILE -->

<!-- BEGIN FILE logs/base-isolated.stdout -->
```text

running 1 test
test tests::committed_witness_gives_the_foundry_release_fixture ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.20s


running 16 tests
test tests::checkpoint_public_values_use_exact_static_solidity_abi_layout ... ok
test tests::domain_nullifier_changes_with_any_finality_binding ... ok
test tests::export_v2::authorization_epoch_is_one_below_the_signed_block_epoch ... ok
test tests::export_v2::delayed_update_cannot_be_applied_early_or_skipped ... ok
test tests::export_v2::disagreeing_route_rejected ... ok
test tests::export_v2::either_multiplier_changes_committed_route ... ok
test tests::export_v2::forged_committee_rejected_by_signed_ancestry ... ok
test tests::export_v2::chain_signed_rotation_and_its_child_verify ... ok
test tests::export_v2::governance_endpoint_requires_an_authenticated_non_governance_child ... ok
test tests::export_v2::invalid_rotation_votes_rejected ... ok
test tests::export_v2::later_signed_checkpoint_preserves_source_identity ... ok
test tests::export_v2::non_contiguous_signed_heights_rejected ... ok
test tests::export_v2::signed_20_bps_export_and_valid_ancestry_accepted ... ok
test tests::export_v2::interior_block_text_and_batch_kind_are_bound_by_its_quorum ... ok
test tests::receipt_public_values_use_exact_static_solidity_abi_layout ... ok
test tests::export_v2::v1_entry_points_keep_their_rule_and_v2_entry_points_follow_the_chain ... ok

test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.42s


running 10 tests
test tests::certify_rehearsal_burn_for_local_solana ... ignored, requires the copied-state Solana burn rehearsal
test tests::bounded_finality_ancestry_advances_over_unrelated_blocks ... ok
test tests::chain_rule_refuses_a_transition_block_with_another_action ... ok
test tests::checkpoint_only_proof_advances_without_a_withdrawal ... ok
test tests::chain_rule_takes_the_authorization_epoch_one_below_the_block ... ok
test tests::exact_finalized_egress_witness_accepts_and_binds_every_boundary ... ok
test tests::finalized_governance_block_proves_committee_rotation ... ok
test tests::ordinary_batch_proves_each_exit_against_the_same_signed_block ... ok
test tests::writes_synthetic_segment_benchmark_witnesses_when_requested ... ok
test tests::damaged_authorization_signature_is_refused_under_a_final_payload ... ok

test result: ok. 9 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 8.99s

```
<!-- END FILE -->

<!-- BEGIN FILE logs/base-upstream.run.json -->
```json
{
  "argv": [
    "cargo",
    "test",
    "--offline",
    "--locked",
    "-p",
    "postfiat-pfusdc-proofs",
    "-p",
    "postfiat-pftl-uniswap-proofs",
    "-p",
    "postfiat-pft-lane-proofs",
    "--lib",
    "--",
    "--test-threads=2"
  ],
  "cwd": "base-source",
  "startedAt": "2026-12-07T17:33:30.608515+00:00",
  "sharedDependencyBuildCache": true,
  "cargoBuildJobs": 2,
  "exitCode": 101,
  "finishedAt": "2026-12-07T17:33:32.755764+00:00"
}
```
<!-- END FILE -->

<!-- BEGIN FILE logs/base-upstream.stderr -->
```text
   Compiling postfiat-pfusdc-proofs v0.1.0 (<REVIEW_ROOT>/base-source/crates/pfusdc_proofs)
error[E0063]: missing field `genesis` in initializer of `postfiat_types::PfUsdcEgressProofWitnessV1`
   --> crates/pfusdc_proofs/src/tests.rs:398:5
    |
398 |     PfUsdcEgressProofWitnessV1 {
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^ missing `genesis`

error[E0063]: missing field `genesis` in initializer of `postfiat_types::PfUsdcCheckpointProofWitnessV1`
   --> crates/pfusdc_proofs/src/tests.rs:542:19
    |
542 |     let witness = PfUsdcCheckpointProofWitnessV1 {
    |                   ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ missing `genesis`

For more information about this error, try `rustc --explain E0063`.
error: could not compile `postfiat-pfusdc-proofs` (lib test) due to 2 previous errors
warning: build failed, waiting for other jobs to finish...
```
<!-- END FILE -->

<!-- BEGIN FILE logs/base-upstream.stdout -->
```text

```
<!-- END FILE -->

<!-- BEGIN FILE logs/head-isolated-final.run.json -->
```json
{
  "argv": [
    "cargo",
    "test",
    "--offline",
    "--locked",
    "-p",
    "postfiat-pfusdc-proofs",
    "-p",
    "postfiat-pftl-uniswap-proofs",
    "--lib",
    "--test",
    "review586",
    "--",
    "--nocapture",
    "--test-threads=2"
  ],
  "cwd": "source",
  "startedAt": "2026-12-07T17:37:58.110461+00:00",
  "sharedDependencyBuildCache": false,
  "targetDirectory": "target-source",
  "cargoBuildJobs": 2,
  "exitCode": 0,
  "finishedAt": "2026-12-07T17:39:09.650916+00:00"
}
```
<!-- END FILE -->

<!-- BEGIN FILE logs/head-isolated-final.stderr -->
```text
   Compiling postfiat-pftl-uniswap-proofs v0.1.0 (<REVIEW_ROOT>/source/crates/pftl_uniswap_proofs)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 1.86s
     Running unittests src/lib.rs (<REVIEW_ROOT>/target-source/debug/deps/postfiat_pftl_uniswap_proofs-e8482a7aee362f7e)
     Running tests/review586.rs (<REVIEW_ROOT>/target-source/debug/deps/review586-0c9c951f8bab23d5)
     Running unittests src/lib.rs (<REVIEW_ROOT>/target-source/debug/deps/postfiat_pfusdc_proofs-4882511d7dabc471)
```
<!-- END FILE -->

<!-- BEGIN FILE logs/head-isolated-final.stdout -->
```text

running 20 tests
test tests::checkpoint_public_values_use_exact_static_solidity_abi_layout ... ok
test tests::compact_votes::a_genesis_other_than_the_signed_one_is_refused ... ok
test tests::compact_votes::chain_without_an_activation_height_keeps_legacy_certificates ... ok
test tests::domain_nullifier_changes_with_any_finality_binding ... ok
test tests::export_v2::authorization_epoch_is_one_below_the_signed_block_epoch ... ok
test tests::export_v2::chain_signed_rotation_and_its_child_verify ... ok
test tests::export_v2::delayed_update_cannot_be_applied_early_or_skipped ... ok
test tests::export_v2::disagreeing_route_rejected ... ok
test tests::export_v2::either_multiplier_changes_committed_route ... ok
test tests::export_v2::forged_committee_rejected_by_signed_ancestry ... ok
test tests::export_v2::governance_endpoint_requires_an_authenticated_non_governance_child ... ok
test tests::export_v2::interior_block_text_and_batch_kind_are_bound_by_its_quorum ... ok
test tests::export_v2::invalid_rotation_votes_rejected ... ok
test tests::export_v2::later_signed_checkpoint_preserves_source_identity ... ok
test tests::export_v2::non_contiguous_signed_heights_rejected ... ok
test tests::export_v2::signed_20_bps_export_and_valid_ancestry_accepted ... ok
test tests::export_v2::v1_entry_points_keep_their_rule_and_v2_entry_points_follow_the_chain ... ok
test tests::export_v2::writes_the_synthetic_export_fixtures_when_requested ... ok
test tests::receipt_public_values_use_exact_static_solidity_abi_layout ... ok
test tests::compact_votes::every_entry_point_takes_the_certificate_form_from_the_genesis_activation_height ... ok

test result: ok. 20 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 32.06s


running 7 tests
PASS changed activation with original genesis hash refused
test changed_genesis_without_rehash_rejected_before_old_finality ... ok
PASS chain binding: witness genesis is not the genesis the finality check proved
PASS protocol binding: witness genesis is not the genesis the finality check proved
PASS hash binding: witness genesis is not the genesis the finality check proved
PASS zero activation rejected by genesis validation
test authentication_binds_chain_protocol_and_genesis_and_validates_policy ... ok
PASS changed archive rejected: archive payload differs from signed block
PASS changed packet amount rejected: receipt is not the exact finalized export debit
test full_compact_receipt_keeps_payload_and_receipt_checks ... ok
PASS wrong form refused activation=None wrong_height=51: invalid consensus-v2 ancestry finality: certificate format differs from activation height
PASS full receipt + both checkpoint entrypoints activation=None heights51,52
PASS wrong form refused activation=None wrong_height=52: invalid consensus-v2 finality: proposal format differs from activation height
PASS full receipt + both checkpoint entrypoints activation=Some(1) heights51,52
PASS wrong form refused activation=Some(51) wrong_height=51: invalid consensus-v2 ancestry finality: certificate format differs from activation height
PASS wrong form refused activation=Some(51) wrong_height=52: invalid consensus-v2 finality: proposal format differs from activation height
PASS full receipt + both checkpoint entrypoints activation=Some(51) heights51,52
PASS wrong form refused activation=Some(52) wrong_height=51: invalid consensus-v2 ancestry finality: certificate format differs from activation height
PASS wrong form refused activation=Some(52) wrong_height=52: invalid consensus-v2 finality: proposal format differs from activation height
PASS full receipt + both checkpoint entrypoints activation=Some(52) heights51,52
PASS wrong form refused activation=Some(53) wrong_height=51: invalid consensus-v2 ancestry finality: certificate format differs from activation height
PASS wrong form refused activation=Some(53) wrong_height=52: invalid consensus-v2 finality: proposal format differs from activation height
test full_receipt_wrong_form_at_ancestry_and_target_refused ... ok
PASS full receipt + both checkpoint entrypoints activation=Some(53) heights51,52
PASS self-consistent altered genesis rejected by existing signed domain: invalid consensus-v2 ancestry finality: consensus v2 QC schema or domain mismatch
test recomputing_attacker_genesis_hash_cannot_reuse_old_signed_chain ... ok
PASS Uniswap receipt missing and null genesis rejected
PASS Uniswap checkpoint missing and null genesis rejected
PASS pfUSDC checkpoint missing and null genesis rejected
PASS complete receipt JSON roundtrip preserves proof public values
test required_genesis_json_migration_for_three_witness_types ... ok
PASS full receipt + both checkpoint entrypoints activation=Some(18446744073709551615) heights51,52
test full_receipt_and_checkpoint_boundary_matrix ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.15s


running 14 tests
test tests::bounded_finality_ancestry_advances_over_unrelated_blocks ... ok
test tests::certify_rehearsal_burn_for_local_solana ... ignored, requires the copied-state Solana burn rehearsal
test tests::a_genesis_other_than_the_signed_one_is_refused ... ok
test tests::chain_rule_refuses_a_transition_block_with_another_action ... ok
test tests::chain_rule_takes_the_authorization_epoch_one_below_the_block ... ok
test tests::checkpoint_only_proof_advances_without_a_withdrawal ... ok
test tests::checkpoint_takes_the_certificate_form_from_the_genesis_activation_height ... ok
test tests::chain_without_an_activation_height_keeps_legacy_certificates ... ok
test tests::damaged_authorization_signature_is_refused_under_a_final_payload ... ok
test tests::exact_finalized_egress_witness_accepts_and_binds_every_boundary ... ok
test tests::finalized_governance_block_proves_committee_rotation ... ok
test tests::ordinary_batch_proves_each_exit_against_the_same_signed_block ... ok
test tests::writes_synthetic_segment_benchmark_witnesses_when_requested ... ok
test tests::egress_takes_the_certificate_form_from_the_genesis_activation_height ... ok

test result: ok. 13 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 34.22s

```
<!-- END FILE -->

<!-- BEGIN FILE logs/head-isolated.run.json -->
```json
{
  "argv": [
    "cargo",
    "test",
    "--offline",
    "--locked",
    "-p",
    "postfiat-pfusdc-proofs",
    "-p",
    "postfiat-pftl-uniswap-proofs",
    "-p",
    "postfiat-pft-lane-proofs",
    "--lib",
    "--test",
    "review586",
    "--",
    "--nocapture",
    "--test-threads=2"
  ],
  "cwd": "source",
  "startedAt": "2026-12-07T17:35:57.277431+00:00",
  "sharedDependencyBuildCache": false,
  "targetDirectory": "target-source",
  "cargoBuildJobs": 2,
  "exitCode": 101,
  "finishedAt": "2026-12-07T17:37:26.462731+00:00"
}
```
<!-- END FILE -->

<!-- BEGIN FILE logs/head-isolated.stderr -->
```text
   Compiling proc-macro2 v1.0.107
   Compiling unicode-ident v1.0.27
   Compiling typenum v1.20.1
   Compiling quote v1.0.47
   Compiling libc v0.2.191
   Compiling version_check v0.9.5
   Compiling cfg-if v1.0.5
   Compiling generic-array v0.14.7
   Compiling syn v2.0.119
   Compiling crypto-common v0.1.7
   Compiling block-buffer v0.10.4
   Compiling cpufeatures v0.2.17
   Compiling hybrid-array v0.4.15
   Compiling serde_core v1.0.229
   Compiling digest v0.10.7
   Compiling zeroize_derive v1.5.0
   Compiling crypto-common v0.2.2
   Compiling block-buffer v0.12.1
   Compiling keccak v0.1.6
   Compiling getrandom v0.2.17
   Compiling syn v3.0.10
   Compiling cpufeatures v0.3.1
   Compiling serde v1.0.229
   Compiling zmij v1.0.23
   Compiling const-oid v0.10.3
   Compiling bytemuck v1.25.2
   Compiling safe_arch v0.7.4
   Compiling digest v0.11.3
   Compiling serde_derive v1.0.229
   Compiling keccak v0.2.2
   Compiling rand_core v0.6.4
   Compiling sha3 v0.10.9
   Compiling zeroize v1.9.2
   Compiling sha2 v0.10.9
   Compiling serde_json v1.0.157
   Compiling bs58 v0.5.1
   Compiling rand_core v0.9.5
   Compiling solana-sdk-macro v3.0.1
   Compiling rand_xoshiro v0.7.0
   Compiling fips204 v0.4.6 (<REVIEW_ROOT>/source/third_party/fips204)
   Compiling sha3 v0.11.0
   Compiling wide v0.7.33
   Compiling half v1.8.3
   Compiling imbl-sized-chunks v0.2.0 (<REVIEW_ROOT>/source/third_party/imbl-sized-chunks)
   Compiling memchr v2.8.3
   Compiling equivalent v1.0.3
   Compiling itoa v1.0.19
   Compiling archery v1.2.3
   Compiling imbl v7.0.2
   Compiling serde_cbor v0.11.2
   Compiling postfiat-crypto-provider v0.1.0 (<REVIEW_ROOT>/source/crates/crypto_provider)
   Compiling solana-epoch-schedule v3.4.0
   Compiling base64 v0.22.1
   Compiling postfiat-types v0.1.0 (<REVIEW_ROOT>/source/crates/types)
   Compiling postfiat-mempool-dag v0.1.0 (<REVIEW_ROOT>/source/crates/mempool_dag)
   Compiling postfiat-ordering-fast v0.1.0 (<REVIEW_ROOT>/source/crates/ordering_fast)
   Compiling postfiat-consensus-cobalt v0.1.0 (<REVIEW_ROOT>/source/crates/consensus_cobalt)
   Compiling postfiat-pfusdc-proofs v0.1.0 (<REVIEW_ROOT>/source/crates/pfusdc_proofs)
   Compiling postfiat-pftl-uniswap-proofs v0.1.0 (<REVIEW_ROOT>/source/crates/pftl_uniswap_proofs)
   Compiling postfiat-pft-lane-proofs v0.1.0 (<REVIEW_ROOT>/source/crates/pft_lane_proofs)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 52.57s
     Running unittests src/lib.rs (<REVIEW_ROOT>/target-source/debug/deps/postfiat_pft_lane_proofs-35ac6e71e6fbe315)
     Running unittests src/lib.rs (<REVIEW_ROOT>/target-source/debug/deps/postfiat_pftl_uniswap_proofs-e8482a7aee362f7e)
     Running tests/review586.rs (<REVIEW_ROOT>/target-source/debug/deps/review586-0c9c951f8bab23d5)

thread 'required_genesis_json_migration_for_four_witness_types' (10810363) panicked at crates/pftl_uniswap_proofs/tests/review586.rs:134:5:
pfUSDC egress field diagnostic: missing field `tx_id`
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
error: test failed, to rerun pass `-p postfiat-pftl-uniswap-proofs --test review586`
```
<!-- END FILE -->

<!-- BEGIN FILE logs/head-isolated.stdout -->
```text

running 1 test
test tests::committed_witness_gives_the_foundry_release_fixture ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.20s


running 20 tests
test tests::checkpoint_public_values_use_exact_static_solidity_abi_layout ... ok
test tests::compact_votes::a_genesis_other_than_the_signed_one_is_refused ... ok
test tests::compact_votes::chain_without_an_activation_height_keeps_legacy_certificates ... ok
test tests::domain_nullifier_changes_with_any_finality_binding ... ok
test tests::export_v2::authorization_epoch_is_one_below_the_signed_block_epoch ... ok
test tests::export_v2::chain_signed_rotation_and_its_child_verify ... ok
test tests::export_v2::delayed_update_cannot_be_applied_early_or_skipped ... ok
test tests::export_v2::disagreeing_route_rejected ... ok
test tests::export_v2::either_multiplier_changes_committed_route ... ok
test tests::export_v2::forged_committee_rejected_by_signed_ancestry ... ok
test tests::export_v2::governance_endpoint_requires_an_authenticated_non_governance_child ... ok
test tests::export_v2::interior_block_text_and_batch_kind_are_bound_by_its_quorum ... ok
test tests::export_v2::invalid_rotation_votes_rejected ... ok
test tests::export_v2::later_signed_checkpoint_preserves_source_identity ... ok
test tests::export_v2::non_contiguous_signed_heights_rejected ... ok
test tests::export_v2::signed_20_bps_export_and_valid_ancestry_accepted ... ok
test tests::export_v2::v1_entry_points_keep_their_rule_and_v2_entry_points_follow_the_chain ... ok
test tests::export_v2::writes_the_synthetic_export_fixtures_when_requested ... ok
test tests::receipt_public_values_use_exact_static_solidity_abi_layout ... ok
test tests::compact_votes::every_entry_point_takes_the_certificate_form_from_the_genesis_activation_height ... ok

test result: ok. 20 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 32.79s


running 7 tests
PASS changed activation with original genesis hash refused
test changed_genesis_without_rehash_rejected_before_old_finality ... ok
PASS chain binding: witness genesis is not the genesis the finality check proved
PASS protocol binding: witness genesis is not the genesis the finality check proved
PASS hash binding: witness genesis is not the genesis the finality check proved
PASS zero activation rejected by genesis validation
test authentication_binds_chain_protocol_and_genesis_and_validates_policy ... ok
PASS changed archive rejected: archive payload differs from signed block
PASS changed packet amount rejected: receipt is not the exact finalized export debit
test full_compact_receipt_keeps_payload_and_receipt_checks ... ok
PASS wrong form refused activation=None wrong_height=51: invalid consensus-v2 ancestry finality: certificate format differs from activation height
PASS wrong form refused activation=None wrong_height=52: invalid consensus-v2 finality: proposal format differs from activation height
PASS full receipt + both checkpoint entrypoints activation=None heights51,52
PASS wrong form refused activation=Some(51) wrong_height=51: invalid consensus-v2 ancestry finality: certificate format differs from activation height
PASS wrong form refused activation=Some(51) wrong_height=52: invalid consensus-v2 finality: proposal format differs from activation height
PASS full receipt + both checkpoint entrypoints activation=Some(1) heights51,52
PASS wrong form refused activation=Some(52) wrong_height=51: invalid consensus-v2 ancestry finality: certificate format differs from activation height
PASS wrong form refused activation=Some(52) wrong_height=52: invalid consensus-v2 finality: proposal format differs from activation height
PASS full receipt + both checkpoint entrypoints activation=Some(51) heights51,52
PASS wrong form refused activation=Some(53) wrong_height=51: invalid consensus-v2 ancestry finality: certificate format differs from activation height
PASS full receipt + both checkpoint entrypoints activation=Some(52) heights51,52
PASS wrong form refused activation=Some(53) wrong_height=52: invalid consensus-v2 finality: proposal format differs from activation height
test full_receipt_wrong_form_at_ancestry_and_target_refused ... ok
PASS self-consistent altered genesis rejected by existing signed domain: invalid consensus-v2 ancestry finality: consensus v2 QC schema or domain mismatch
test recomputing_attacker_genesis_hash_cannot_reuse_old_signed_chain ... ok
PASS Uniswap receipt missing and null genesis rejected
PASS Uniswap checkpoint missing and null genesis rejected
PASS pfUSDC checkpoint missing and null genesis rejected
test required_genesis_json_migration_for_four_witness_types ... FAILED
PASS full receipt + both checkpoint entrypoints activation=Some(53) heights51,52
PASS full receipt + both checkpoint entrypoints activation=Some(18446744073709551615) heights51,52
test full_receipt_and_checkpoint_boundary_matrix ... ok

failures:

failures:
    required_genesis_json_migration_for_four_witness_types

test result: FAILED. 6 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.30s

```
<!-- END FILE -->

<!-- BEGIN FILE logs/head-upstream-registry.run.json -->
```json
{
  "argv": [
    "cargo",
    "test",
    "--locked",
    "-p",
    "postfiat-pfusdc-proofs",
    "-p",
    "postfiat-pftl-uniswap-proofs",
    "-p",
    "postfiat-pft-lane-proofs",
    "--lib",
    "--",
    "--test-threads=2"
  ],
  "cwd": "source",
  "startedAt": "2026-12-07T17:30:23.629875+00:00",
  "sharedDependencyBuildCache": true,
  "cargoBuildJobs": 2,
  "exitCode": 0,
  "finishedAt": "2026-12-07T17:32:15.005781+00:00"
}
```
<!-- END FILE -->

<!-- BEGIN FILE logs/head-upstream-registry.stderr -->
```text
    Updating crates.io index
 Downloading crates ...
  Downloaded serde_json v1.0.157
   Compiling serde_json v1.0.157
   Compiling fips204 v0.4.6 (<REVIEW_ROOT>/source/third_party/fips204)
   Compiling imbl-sized-chunks v0.2.0 (<REVIEW_ROOT>/source/third_party/imbl-sized-chunks)
   Compiling imbl v7.0.2
   Compiling postfiat-crypto-provider v0.1.0 (<REVIEW_ROOT>/source/crates/crypto_provider)
   Compiling postfiat-types v0.1.0 (<REVIEW_ROOT>/source/crates/types)
   Compiling postfiat-mempool-dag v0.1.0 (<REVIEW_ROOT>/source/crates/mempool_dag)
   Compiling postfiat-ordering-fast v0.1.0 (<REVIEW_ROOT>/source/crates/ordering_fast)
   Compiling postfiat-consensus-cobalt v0.1.0 (<REVIEW_ROOT>/source/crates/consensus_cobalt)
   Compiling postfiat-pfusdc-proofs v0.1.0 (<REVIEW_ROOT>/source/crates/pfusdc_proofs)
   Compiling postfiat-pftl-uniswap-proofs v0.1.0 (<REVIEW_ROOT>/source/crates/pftl_uniswap_proofs)
   Compiling postfiat-pft-lane-proofs v0.1.0 (<REVIEW_ROOT>/source/crates/pft_lane_proofs)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 44.75s
     Running unittests src/lib.rs (<SHARED_PRIOR_TARGET>/debug/deps/postfiat_pft_lane_proofs-35ac6e71e6fbe315)
     Running unittests src/lib.rs (<SHARED_PRIOR_TARGET>/debug/deps/postfiat_pftl_uniswap_proofs-e8482a7aee362f7e)
     Running unittests src/lib.rs (<SHARED_PRIOR_TARGET>/debug/deps/postfiat_pfusdc_proofs-4882511d7dabc471)
```
<!-- END FILE -->

<!-- BEGIN FILE logs/head-upstream-registry.stdout -->
```text

running 1 test
test tests::committed_witness_gives_the_foundry_release_fixture ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.19s


running 20 tests
test tests::checkpoint_public_values_use_exact_static_solidity_abi_layout ... ok
test tests::compact_votes::a_genesis_other_than_the_signed_one_is_refused ... ok
test tests::compact_votes::chain_without_an_activation_height_keeps_legacy_certificates ... ok
test tests::domain_nullifier_changes_with_any_finality_binding ... ok
test tests::export_v2::authorization_epoch_is_one_below_the_signed_block_epoch ... ok
test tests::export_v2::chain_signed_rotation_and_its_child_verify ... ok
test tests::export_v2::delayed_update_cannot_be_applied_early_or_skipped ... ok
test tests::export_v2::disagreeing_route_rejected ... ok
test tests::export_v2::either_multiplier_changes_committed_route ... ok
test tests::export_v2::forged_committee_rejected_by_signed_ancestry ... ok
test tests::export_v2::governance_endpoint_requires_an_authenticated_non_governance_child ... ok
test tests::export_v2::interior_block_text_and_batch_kind_are_bound_by_its_quorum ... ok
test tests::export_v2::invalid_rotation_votes_rejected ... ok
test tests::export_v2::later_signed_checkpoint_preserves_source_identity ... ok
test tests::export_v2::non_contiguous_signed_heights_rejected ... ok
test tests::export_v2::signed_20_bps_export_and_valid_ancestry_accepted ... ok
test tests::export_v2::v1_entry_points_keep_their_rule_and_v2_entry_points_follow_the_chain ... ok
test tests::export_v2::writes_the_synthetic_export_fixtures_when_requested ... ok
test tests::receipt_public_values_use_exact_static_solidity_abi_layout ... ok
test tests::compact_votes::every_entry_point_takes_the_certificate_form_from_the_genesis_activation_height ... ok

test result: ok. 20 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 31.87s


running 14 tests
test tests::bounded_finality_ancestry_advances_over_unrelated_blocks ... ok
test tests::certify_rehearsal_burn_for_local_solana ... ignored, requires the copied-state Solana burn rehearsal
test tests::a_genesis_other_than_the_signed_one_is_refused ... ok
test tests::chain_rule_refuses_a_transition_block_with_another_action ... ok
test tests::chain_rule_takes_the_authorization_epoch_one_below_the_block ... ok
test tests::checkpoint_only_proof_advances_without_a_withdrawal ... ok
test tests::checkpoint_takes_the_certificate_form_from_the_genesis_activation_height ... ok
test tests::chain_without_an_activation_height_keeps_legacy_certificates ... ok
test tests::damaged_authorization_signature_is_refused_under_a_final_payload ... ok
test tests::exact_finalized_egress_witness_accepts_and_binds_every_boundary ... ok
test tests::finalized_governance_block_proves_committee_rotation ... ok
test tests::ordinary_batch_proves_each_exit_against_the_same_signed_block ... ok
test tests::writes_synthetic_segment_benchmark_witnesses_when_requested ... ok
test tests::egress_takes_the_certificate_form_from_the_genesis_activation_height ... ok

test result: ok. 13 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 33.20s

```
<!-- END FILE -->

<!-- BEGIN FILE logs/head-upstream.run.json -->
```json
{
  "argv": [
    "cargo",
    "test",
    "--offline",
    "--locked",
    "-p",
    "postfiat-pfusdc-proofs",
    "-p",
    "postfiat-pftl-uniswap-proofs",
    "-p",
    "postfiat-pft-lane-proofs",
    "--lib",
    "--",
    "--test-threads=2"
  ],
  "cwd": "source",
  "startedAt": "2026-12-07T17:30:00.405263+00:00",
  "sharedDependencyBuildCache": true,
  "cargoBuildJobs": 2,
  "exitCode": 101,
  "finishedAt": "2026-12-07T17:30:00.633509+00:00"
}
```
<!-- END FILE -->

<!-- BEGIN FILE logs/head-upstream.stderr -->
```text
error: failed to select a version for the requirement `serde_json = "^1"` (locked to 1.0.157)
candidate versions found which didn't match: 1.0.154, 1.0.151, 1.0.150, ...
location searched: crates.io index
required by package `postfiat-crypto-provider v0.1.0 (<REVIEW_ROOT>/source/crates/crypto_provider)`
As a reminder, you're using offline mode (--offline) which can sometimes cause surprising resolution failures, if this error is too confusing you may wish to retry without `--offline`.
```
<!-- END FILE -->

<!-- BEGIN FILE logs/head-upstream.stdout -->
```text

```
<!-- END FILE -->

<!-- BEGIN FILE logs/independent-native.run.json -->
```json
{
  "argv": [
    "cargo",
    "test",
    "--offline",
    "--locked",
    "-p",
    "postfiat-pftl-uniswap-proofs",
    "--test",
    "review586",
    "--",
    "--nocapture",
    "--test-threads=2"
  ],
  "cwd": "source",
  "startedAt": "2026-12-07T17:35:15.558125+00:00",
  "sharedDependencyBuildCache": true,
  "cargoBuildJobs": 2,
  "exitCode": 101,
  "finishedAt": "2026-12-07T17:35:16.824011+00:00"
}
```
<!-- END FILE -->

<!-- BEGIN FILE logs/independent-native.stderr -->
```text
   Compiling postfiat-pftl-uniswap-proofs v0.1.0 (<REVIEW_ROOT>/source/crates/pftl_uniswap_proofs)
error[E0599]: no method named `clone` found for enum `ExportProofInput` in the current scope
   --> crates/pftl_uniswap_proofs/tests/review586.rs:124:27
    |
124 |     let mut changed=input.clone();
    |                           ^^^^^ method not found in `ExportProofInput`

error[E0277]: the trait bound `&str: Into<str>` is not satisfied
   --> crates/pftl_uniswap_proofs/tests/review586.rs:125:105
    |
125 |     if let ExportProofInput::Receipt {target_payload_json,..}=&mut changed { *target_payload_json="[1]".into(); }
    |                                                                                                         ^^^^ the trait `From<&str>` is not implemented for `str`
    |
    = help: the following other types implement trait `From<T>`:
              `std::string::String` implements `From<&mut str>`
              `std::string::String` implements `From<&std::string::String>`
              `std::string::String` implements `From<&str>`
              `std::string::String` implements `From<Box<str>>`
              `std::string::String` implements `From<Cow<'_, str>>`
              `std::string::String` implements `From<char>`
    = note: required for `&str` to implement `Into<str>`

error[E0277]: the size for values of type `str` cannot be known at compilation time
   --> crates/pftl_uniswap_proofs/tests/review586.rs:125:78
    |
125 |     if let ExportProofInput::Receipt {target_payload_json,..}=&mut changed { *target_payload_json="[1]".into(); }
    |                                                                              ^^^^^^^^^^^^^^^^^^^^ doesn't have a size known at compile-time
    |
    = help: the trait `Sized` is not implemented for `str`
    = note: the left-hand-side of an assignment must have a statically known size

error[E0599]: no method named `clone` found for enum `ExportProofInput` in the current scope
   --> crates/pftl_uniswap_proofs/tests/review586.rs:127:27
    |
127 |     let mut changed=input.clone();witness_mut(&mut changed).mint_packet.mint_amount_atoms+=1;
    |                           ^^^^^ method not found in `ExportProofInput`

Some errors have detailed explanations: E0277, E0599.
For more information about an error, try `rustc --explain E0277`.
error: could not compile `postfiat-pftl-uniswap-proofs` (test "review586") due to 4 previous errors
```
<!-- END FILE -->

<!-- BEGIN FILE logs/independent-native.stdout -->
```text

```
<!-- END FILE -->

<!-- BEGIN FILE logs/source-controls.run.json -->
```json
{
  "argv": [
    "python3",
    "source_controls.py",
    "source",
    "base-source",
    "inventory.json"
  ],
  "exitCode": 0,
  "startedAt": "2026-12-07T17:37:27.950186+00:00",
  "finishedAt": "2026-12-07T17:37:28.046492+00:00"
}
```
<!-- END FILE -->

<!-- BEGIN FILE logs/source-controls.stderr -->
```text

```
<!-- END FILE -->

<!-- BEGIN FILE logs/source-controls.stdout -->
```text
PASS 1: all 22 changed paths inventoried
PASS 2: head SHA256 crates/ethereum-contracts/test/PFTLReceiptFinalityVerifierV2.t.sol
PASS 3: base SHA256 crates/ethereum-contracts/test/PFTLReceiptFinalityVerifierV2.t.sol
PASS 4: GitHub changed-file blob identity crates/ethereum-contracts/test/PFTLReceiptFinalityVerifierV2.t.sol
PASS 5: head SHA256 crates/ethereum-contracts/test/fixtures/navcoin-export-values.bin
PASS 6: base SHA256 crates/ethereum-contracts/test/fixtures/navcoin-export-values.bin
PASS 7: GitHub changed-file blob identity crates/ethereum-contracts/test/fixtures/navcoin-export-values.bin
PASS 8: head SHA256 crates/node/src/pfusdc_tier4.rs
PASS 9: base SHA256 crates/node/src/pfusdc_tier4.rs
PASS 10: GitHub changed-file blob identity crates/node/src/pfusdc_tier4.rs
PASS 11: head SHA256 crates/pftl_uniswap_proofs/Cargo.toml
PASS 12: base SHA256 crates/pftl_uniswap_proofs/Cargo.toml
PASS 13: GitHub changed-file blob identity crates/pftl_uniswap_proofs/Cargo.toml
PASS 14: head SHA256 crates/pftl_uniswap_proofs/src/lib.rs
PASS 15: base SHA256 crates/pftl_uniswap_proofs/src/lib.rs
PASS 16: GitHub changed-file blob identity crates/pftl_uniswap_proofs/src/lib.rs
PASS 17: head SHA256 crates/pftl_uniswap_proofs/src/tests.rs
PASS 18: base SHA256 crates/pftl_uniswap_proofs/src/tests.rs
PASS 19: GitHub changed-file blob identity crates/pftl_uniswap_proofs/src/tests.rs
PASS 20: head SHA256 crates/pftl_uniswap_proofs/src/v2.rs
PASS 21: base SHA256 crates/pftl_uniswap_proofs/src/v2.rs
PASS 22: GitHub changed-file blob identity crates/pftl_uniswap_proofs/src/v2.rs
PASS 23: head SHA256 crates/pfusdc_proofs/Cargo.toml
PASS 24: base SHA256 crates/pfusdc_proofs/Cargo.toml
PASS 25: GitHub changed-file blob identity crates/pfusdc_proofs/Cargo.toml
PASS 26: head SHA256 crates/pfusdc_proofs/src/lib.rs
PASS 27: base SHA256 crates/pfusdc_proofs/src/lib.rs
PASS 28: GitHub changed-file blob identity crates/pfusdc_proofs/src/lib.rs
PASS 29: head SHA256 crates/pfusdc_proofs/src/test_support.rs
PASS 30: base SHA256 crates/pfusdc_proofs/src/test_support.rs
PASS 31: GitHub changed-file blob identity crates/pfusdc_proofs/src/test_support.rs
PASS 32: head SHA256 crates/pfusdc_proofs/src/tests.rs
PASS 33: base SHA256 crates/pfusdc_proofs/src/tests.rs
PASS 34: GitHub changed-file blob identity crates/pfusdc_proofs/src/tests.rs
PASS 35: head SHA256 crates/types/src/external_lane_egress_types.rs
PASS 36: base SHA256 crates/types/src/external_lane_egress_types.rs
PASS 37: GitHub changed-file blob identity crates/types/src/external_lane_egress_types.rs
PASS 38: head SHA256 crates/types/src/pfusdc_tier4_types.rs
PASS 39: base SHA256 crates/types/src/pfusdc_tier4_types.rs
PASS 40: GitHub changed-file blob identity crates/types/src/pfusdc_tier4_types.rs
PASS 41: head SHA256 ops/withdraw/rehearsal.rs
PASS 42: base SHA256 ops/withdraw/rehearsal.rs
PASS 43: GitHub changed-file blob identity ops/withdraw/rehearsal.rs
PASS 44: head SHA256 programs/pftl-uniswap-receipt-v2/fixtures/delayed-update-after.json
PASS 45: base SHA256 programs/pftl-uniswap-receipt-v2/fixtures/delayed-update-after.json
PASS 46: GitHub changed-file blob identity programs/pftl-uniswap-receipt-v2/fixtures/delayed-update-after.json
PASS 47: head SHA256 programs/pftl-uniswap-receipt-v2/fixtures/delayed-update.json
PASS 48: base SHA256 programs/pftl-uniswap-receipt-v2/fixtures/delayed-update.json
PASS 49: GitHub changed-file blob identity programs/pftl-uniswap-receipt-v2/fixtures/delayed-update.json
PASS 50: head SHA256 programs/pftl-uniswap-receipt-v2/fixtures/export.json
PASS 51: base SHA256 programs/pftl-uniswap-receipt-v2/fixtures/export.json
PASS 52: GitHub changed-file blob identity programs/pftl-uniswap-receipt-v2/fixtures/export.json
PASS 53: head SHA256 programs/pftl-uniswap-receipt-v2/fixtures/gap-block.json
PASS 54: base SHA256 programs/pftl-uniswap-receipt-v2/fixtures/gap-block.json
PASS 55: GitHub changed-file blob identity programs/pftl-uniswap-receipt-v2/fixtures/gap-block.json
PASS 56: head SHA256 programs/pftl-uniswap-receipt-v2/fixtures/later-block.json
PASS 57: base SHA256 programs/pftl-uniswap-receipt-v2/fixtures/later-block.json
PASS 58: GitHub changed-file blob identity programs/pftl-uniswap-receipt-v2/fixtures/later-block.json
PASS 59: head SHA256 programs/pftl-uniswap-receipt-v2/fixtures/rotation-child.json
PASS 60: base SHA256 programs/pftl-uniswap-receipt-v2/fixtures/rotation-child.json
PASS 61: GitHub changed-file blob identity programs/pftl-uniswap-receipt-v2/fixtures/rotation-child.json
PASS 62: head SHA256 programs/pftl-uniswap-receipt-v2/fixtures/rotation.json
PASS 63: base SHA256 programs/pftl-uniswap-receipt-v2/fixtures/rotation.json
PASS 64: GitHub changed-file blob identity programs/pftl-uniswap-receipt-v2/fixtures/rotation.json
PASS 65: head SHA256 scripts/test-public-artifact-policy
PASS 66: base SHA256 scripts/test-public-artifact-policy
PASS 67: GitHub changed-file blob identity scripts/test-public-artifact-policy
PASS 68: rotation: only genesis was added; original signed payloads retained
PASS 69: rotation: legacy activation policy unchanged
PASS 70: rotation-child: only genesis was added; original signed payloads retained
PASS 71: rotation-child: legacy activation policy unchanged
PASS 72: delayed-update: only genesis was added; original signed payloads retained
PASS 73: delayed-update: legacy activation policy unchanged
PASS 74: delayed-update-after: only genesis was added; original signed payloads retained
PASS 75: delayed-update-after: legacy activation policy unchanged
PASS 76: export: migration changed only genesis/domain commitments/signatures: []
DIFF_PATHS export ["/witness/block/header/block_hash", "/witness/block/header/consensus_v2_commit/precommit_qc/block/block_id", "/witness/block/header/consensus_v2_commit/precommit_qc/block/parent_block_id", "/witness/block/header/consensus_v2_commit/precommit_qc/block/payload_hash", "/witness/block/header/consensus_v2_commit/precommit_qc/certificate_id", "/witness/block/header/consensus_v2_commit/precommit_qc/domain/genesis_hash", "/witness/block/header/consensus_v2_commit/precommit_qc/votes/0/block/block_id", "/witness/block/header/consensus_v2_commit/precommit_qc/votes/0/block/parent_block_id", "/witness/block/header/consensus_v2_commit/precommit_qc/votes/0/block/payload_hash", "/witness/block/header/consensus_v2_commit/precommit_qc/votes/0/domain/genesis_hash", "/witness/block/header/consensus_v2_commit/precommit_qc/votes/0/signature/signature_hex", "/witness/block/header/consensus_v2_commit/prepare_qc/block/block_id", "/witness/block/header/consensus_v2_commit/prepare_qc/block/parent_block_id", "/witness/block/header/consensus_v2_commit/prepare_qc/block/payload_hash", "/witness/block/header/consensus_v2_commit/prepare_qc/certificate_id", "/witness/block/header/consensus_v2_commit/prepare_qc/domain/genesis_hash", "/witness/block/header/consensus_v2_commit/prepare_qc/votes/0/block/block_id", "/witness/block/header/consensus_v2_commit/prepare_qc/votes/0/block/parent_block_id", "/witness/block/header/consensus_v2_commit/prepare_qc/votes/0/block/payload_hash", "/witness/block/header/consensus_v2_commit/prepare_qc/votes/0/domain/genesis_hash", "/witness/block/header/consensus_v2_commit/prepare_qc/votes/0/signature/signature_hex", "/witness/block/header/consensus_v2_commit/proposal/block/block_id", "/witness/block/header/consensus_v2_commit/proposal/block/parent_block_id", "/witness/block/header/consensus_v2_commit/proposal/block/payload_hash", "/witness/block/header/consensus_v2_commit/proposal/domain/genesis_hash", "/witness/block/header/consensus_v2_commit/proposal/signature/signature_hex", "/witness/block/header/parent_hash", "/witness/finality_ancestry/0/block/header/block_hash", "/witness/finality_ancestry/0/block/header/consensus_v2_commit/precommit_qc/block/block_id", "/witness/finality_ancestry/0/block/header/consensus_v2_commit/precommit_qc/block/payload_hash", "/witness/finality_ancestry/0/block/header/consensus_v2_commit/precommit_qc/certificate_id", "/witness/finality_ancestry/0/block/header/consensus_v2_commit/precommit_qc/domain/genesis_hash", "/witness/finality_ancestry/0/block/header/consensus_v2_commit/precommit_qc/votes/0/block/block_id", "/witness/finality_ancestry/0/block/header/consensus_v2_commit/precommit_qc/votes/0/block/payload_hash", "/witness/finality_ancestry/0/block/header/consensus_v2_commit/precommit_qc/votes/0/domain/genesis_hash", "/witness/finality_ancestry/0/block/header/consensus_v2_commit/precommit_qc/votes/0/signature/signature_hex", "/witness/finality_ancestry/0/block/header/consensus_v2_commit/prepare_qc/block/block_id", "/witness/finality_ancestry/0/block/header/consensus_v2_commit/prepare_qc/block/payload_hash", "/witness/finality_ancestry/0/block/header/consensus_v2_commit/prepare_qc/certificate_id", "/witness/finality_ancestry/0/block/header/consensus_v2_commit/prepare_qc/domain/genesis_hash", "/witness/finality_ancestry/0/block/header/consensus_v2_commit/prepare_qc/votes/0/block/block_id", "/witness/finality_ancestry/0/block/header/consensus_v2_commit/prepare_qc/votes/0/block/payload_hash", "/witness/finality_ancestry/0/block/header/consensus_v2_commit/prepare_qc/votes/0/domain/genesis_hash", "/witness/finality_ancestry/0/block/header/consensus_v2_commit/prepare_qc/votes/0/signature/signature_hex", "/witness/finality_ancestry/0/block/header/consensus_v2_commit/proposal/block/block_id", "/witness/finality_ancestry/0/block/header/consensus_v2_commit/proposal/block/payload_hash", "/witness/finality_ancestry/0/block/header/consensus_v2_commit/proposal/domain/genesis_hash", "/witness/finality_ancestry/0/block/header/consensus_v2_commit/proposal/signature/signature_hex", "/witness/genesis", "/witness/genesis_hash"]
PASS 77: export: comparison actually detected migration
PASS 78: later-block: migration changed only genesis/domain commitments/signatures: []
DIFF_PATHS later-block ["/header/block_hash", "/header/consensus_v2_commit/precommit_qc/block/block_id", "/header/consensus_v2_commit/precommit_qc/block/parent_block_id", "/header/consensus_v2_commit/precommit_qc/block/payload_hash", "/header/consensus_v2_commit/precommit_qc/certificate_id", "/header/consensus_v2_commit/precommit_qc/domain/genesis_hash", "/header/consensus_v2_commit/precommit_qc/votes/0/block/block_id", "/header/consensus_v2_commit/precommit_qc/votes/0/block/parent_block_id", "/header/consensus_v2_commit/precommit_qc/votes/0/block/payload_hash", "/header/consensus_v2_commit/precommit_qc/votes/0/domain/genesis_hash", "/header/consensus_v2_commit/precommit_qc/votes/0/signature/signature_hex", "/header/consensus_v2_commit/prepare_qc/block/block_id", "/header/consensus_v2_commit/prepare_qc/block/parent_block_id", "/header/consensus_v2_commit/prepare_qc/block/payload_hash", "/header/consensus_v2_commit/prepare_qc/certificate_id", "/header/consensus_v2_commit/prepare_qc/domain/genesis_hash", "/header/consensus_v2_commit/prepare_qc/votes/0/block/block_id", "/header/consensus_v2_commit/prepare_qc/votes/0/block/parent_block_id", "/header/consensus_v2_commit/prepare_qc/votes/0/block/payload_hash", "/header/consensus_v2_commit/prepare_qc/votes/0/domain/genesis_hash", "/header/consensus_v2_commit/prepare_qc/votes/0/signature/signature_hex", "/header/consensus_v2_commit/proposal/block/block_id", "/header/consensus_v2_commit/proposal/block/parent_block_id", "/header/consensus_v2_commit/proposal/block/payload_hash", "/header/consensus_v2_commit/proposal/domain/genesis_hash", "/header/consensus_v2_commit/proposal/signature/signature_hex", "/header/parent_hash"]
PASS 79: later-block: comparison actually detected migration
PASS 80: gap-block: migration changed only genesis/domain commitments/signatures: []
DIFF_PATHS gap-block ["/header/block_hash", "/header/consensus_v2_commit/precommit_qc/block/block_id", "/header/consensus_v2_commit/precommit_qc/block/parent_block_id", "/header/consensus_v2_commit/precommit_qc/block/payload_hash", "/header/consensus_v2_commit/precommit_qc/certificate_id", "/header/consensus_v2_commit/precommit_qc/domain/genesis_hash", "/header/consensus_v2_commit/precommit_qc/votes/0/block/block_id", "/header/consensus_v2_commit/precommit_qc/votes/0/block/parent_block_id", "/header/consensus_v2_commit/precommit_qc/votes/0/block/payload_hash", "/header/consensus_v2_commit/precommit_qc/votes/0/domain/genesis_hash", "/header/consensus_v2_commit/precommit_qc/votes/0/signature/signature_hex", "/header/consensus_v2_commit/prepare_qc/block/block_id", "/header/consensus_v2_commit/prepare_qc/block/parent_block_id", "/header/consensus_v2_commit/prepare_qc/block/payload_hash", "/header/consensus_v2_commit/prepare_qc/certificate_id", "/header/consensus_v2_commit/prepare_qc/domain/genesis_hash", "/header/consensus_v2_commit/prepare_qc/votes/0/block/block_id", "/header/consensus_v2_commit/prepare_qc/votes/0/block/parent_block_id", "/header/consensus_v2_commit/prepare_qc/votes/0/block/payload_hash", "/header/consensus_v2_commit/prepare_qc/votes/0/domain/genesis_hash", "/header/consensus_v2_commit/prepare_qc/votes/0/signature/signature_hex", "/header/consensus_v2_commit/proposal/block/block_id", "/header/consensus_v2_commit/proposal/block/parent_block_id", "/header/consensus_v2_commit/proposal/block/payload_hash", "/header/consensus_v2_commit/proposal/domain/genesis_hash", "/header/consensus_v2_commit/proposal/signature/signature_hex", "/header/parent_hash"]
PASS 81: gap-block: comparison actually detected migration
PASS 82: export ABI remains 41 static words
CHANGED_ABI_WORDS_ZERO_BASED [2, 6, 32, 34, 35, 36]
PASS 83: exactly six export ABI words changed
PASS 84: artifact-policy digest matches new binary exactly
PASS 85: navcoin-rotation-values.bin: unchanged bytes
PASS 86: navcoin-rotation-child-values.bin: unchanged bytes
PASS 87: Solidity test pin names exact migrated export genesis hash
PASS 88: unchanged identity/reference file programs/pftl-uniswap-receipt-v2/src/main.rs
REFERENCE_SHA256 programs/pftl-uniswap-receipt-v2/src/main.rs 132fe69beb6becbc39763217238c0b12a215dabed6f9004607b045edc889dd4c
PASS 89: unchanged identity/reference file programs/pftl-uniswap-receipt-v2/program-info.json
REFERENCE_SHA256 programs/pftl-uniswap-receipt-v2/program-info.json cd4edb850ad428d160a4deb1c24cc58357ef3fd24ee8d8d6a8ef0235972138f5
PASS 90: unchanged identity/reference file programs/pftl-uniswap-receipt-v2/build.sh
REFERENCE_SHA256 programs/pftl-uniswap-receipt-v2/build.sh ee76548662f8f4aca9e9101afb3e419f2e6cae79f5c4ae9f93817eca9e1b71ed
PASS 91: unchanged identity/reference file programs/pftl-uniswap-receipt-v2/Cargo.toml
REFERENCE_SHA256 programs/pftl-uniswap-receipt-v2/Cargo.toml 2452df8263a6c2a61c9733b8eaa9f49b001a6e64c26b231a0cb0c45768e05a10
PASS 92: unchanged identity/reference file crates/ethereum-contracts/src/PFTLReceiptFinalityVerifierV2.sol
REFERENCE_SHA256 crates/ethereum-contracts/src/PFTLReceiptFinalityVerifierV2.sol a777cd61ccdb22e91f15582ec87689b0989335d264145557fa28564a6a4db796
PASS 93: unchanged identity/reference file crates/pft_lane_proofs/src/lib.rs
REFERENCE_SHA256 crates/pft_lane_proofs/src/lib.rs de212851a3c6ee33d7c7ed8e966184a553aa4e8e628d29a75d7285aaf6f83286
PASS 94: unchanged identity/reference file Cargo.lock
REFERENCE_SHA256 Cargo.lock 6c641dce900fb61212c19630abed79eb8b16c3e7c58dd661937e4b19a9261605
PASS 95: recorded program identity and contract key agree with each other
PASS 96: guest links changed proof crate
PASS 97: linked verifier implementation actually changed
LIMITATION: unchanged metadata does not establish the new source ELF/vkey; no SP1 build or proof was run.
PASS 98: all four changed host builders supply genesis
PASS 99: withdraw rehearsal supplies snapshot genesis; execution not claimed
PASS 100: authentication source trace genesis.validated_hash()? != genesis_hash
PASS 101: authentication source trace genesis.chain_id != chain_id
PASS 102: authentication source trace genesis.protocol_version != protocol_version
PASS 103: synthetic signing support is test/feature gated
SUMMARY 103 source/fixture assertions passed; source traces are not runtime host/SP1 evidence.
```
<!-- END FILE -->

<!-- BEGIN FILE packet-sha256.json -->
```json
{
  "review586.rs": "5eb9884bb53e7d19d19252b9b9c976152f43882d25f95dce876a6038048be28c",
  "source_controls.py": "5edd06975fcfc4c73f7247a05226a48641d876afce510c3edcdacea47c97e458",
  "inventory.json": "806e36379a2210ad4dfb1b62e2b7356ad9ac1d87c98fcdf35350044cd2b84547",
  "replay.py": "8fb5666899757963a380f1640827b1767e9df3efcaad05f2af21b1564d0b08d5",
  "run_native.py": "bafd3b0eb29c582d2f0e666f69d76c4747f32b080fe781b4fdca17d392dbbbe3",
  "logs/base-isolated.run.json": "b0d31fde3060653f855fc1f6a0a6afe3b568fa116cdc42af8fd50aac8d28627e",
  "logs/base-isolated.stderr": "7874d791fca8190360280ceabea67f90ec9ab92fc8efb68df79e4d8f07c80d40",
  "logs/base-isolated.stdout": "e40aadb3657e4ed7a78f8404382cd124be73981b721d7c75b262e0c2a5d6848e",
  "logs/base-upstream.run.json": "ff0da784f1b93dfa19dbfe86411c0df7cfb97b6fe19c240997be0a3fd2dc8692",
  "logs/base-upstream.stderr": "459e1f18c0dc1c9018d0c35a253fb13fb1e34d7b78d77f67de2d7ff71e5982a2",
  "logs/base-upstream.stdout": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
  "logs/head-isolated-final.run.json": "0b0c25c7a1b766adac16721df948c763219b89496fe96dc0c703c03c12973810",
  "logs/head-isolated-final.stderr": "a5e52ce78ccfffc781ed2ba7dc22c1e396cedff2e28d219fc59089d3d5523c27",
  "logs/head-isolated-final.stdout": "e2894a834bba5489e1939b7648cfcc206d7714fd8dae1653283af2c2b54a65ee",
  "logs/head-isolated.run.json": "76f7af18d8dfe537d4745d6f85f30a48817703a9b94a8eb4c5fd427dcbed7bdf",
  "logs/head-isolated.stderr": "53e55b192d8709dd9315d829f0841738e056fab2936058cc87e10ad3c27ff41b",
  "logs/head-isolated.stdout": "a34e3fa40346599fabfb4ae692d42008134a185ec26ec6dc15d20ddf7cfb4a2d",
  "logs/head-upstream-registry.run.json": "3a9c7f166909154d3139fddef4bd68d80b656894f879e8849111136244dc5237",
  "logs/head-upstream-registry.stderr": "3b7370ed83dc2d30ca3ac16bc9f53b95b6ff5dcf2e6e53b603fcad3bd50c0737",
  "logs/head-upstream-registry.stdout": "036e4159a61d1cd1faf56777c3e8ce2e849781263cc630d97a511fdabcd5b4c3",
  "logs/head-upstream.run.json": "9f8eb6decf50e7945db9a15e8c5db236811ece56086459e09119dd5973259ea3",
  "logs/head-upstream.stderr": "5a27af4b81bdb2e5461157677b5f172a01e856700da3d9c1368c7490bf589bf0",
  "logs/head-upstream.stdout": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
  "logs/independent-native.run.json": "177665105ab9f5f21768f2fb566388272c10c8c58f85fcf5be39aab828c6ed34",
  "logs/independent-native.stderr": "0674f3da5e74e9d31f3519765793435a1bd99c06be999523729bef31fb196817",
  "logs/independent-native.stdout": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
  "logs/source-controls.run.json": "c132cd847fb1cc98fd7596424d32d1201a997d01fc3bb3fbd700cd2a992e35c1",
  "logs/source-controls.stderr": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
  "logs/source-controls.stdout": "5b394b3f1ebfd81664a5b5237fdbd361f5a55e50e13e6e17f53a262ec80c71ee"
}
```
<!-- END FILE -->

