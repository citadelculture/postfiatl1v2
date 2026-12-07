# Independent PR594 testnet bundle review

Scope: both changed scripts at head4f7673018730ee13d576883dba60c19e9627a439 and base7cccb4cc23ec222129bb63258c6141e85f767807. Implementation/original upstream tests: bradsbots. Independent review/original offline controls: citadelculture with Codex assistance. Review only; no implementation PR or merge claimed.

Public COMMENT: https://github.com/postfiatorg/postfiatl1v2/pull/594#pullrequestreview-6228140526
COMMENT state: COMMENTED; pinned commit: 4f7673018730ee13d576883dba60c19e9627a439. Full exact review follows and is also embedded as REVIEW.md.

Independent review of both changed scripts at head `4f7673018730ee13d576883dba60c19e9627a439` against base `7cccb4cc23ec222129bb63258c6141e85f767807`. Implementation and original upstream-test credit belongs to **bradsbots**. This review and its additional offline controls were prepared with Codex assistance; I claim review work only.

**Qualified verdict:** no blocking finding in the canonical writer-format export and the temporary-directory, unprivileged **stub** execution path. This does **not** certify native migration, real validator readiness, or following the default sudo runbook. Two operational limitations already disclosed by the author remain, and the trailer-equivalence wording needs narrowing.

1. **Low, framing/documentation clarification:** the [export function](https://github.com/postfiatorg/postfiatl1v2/blob/4f7673018730ee13d576883dba60c19e9627a439/scripts/testnet-config-bundle#L84-L103) is compatible with the canonical lowercase-hex/LF [writer](https://github.com/postfiatorg/postfiatl1v2/blob/4f7673018730ee13d576883dba60c19e9627a439/crates/storage/src/lib.rs#L1013-L1037), but is not equivalent to [split_mac_trailer](https://github.com/postfiatorg/postfiatl1v2/blob/4f7673018730ee13d576883dba60c19e9627a439/crates/storage/src/lib.rs#L2451-L2457). Actual-function fixtures retain a CRLF-terminated tag or an uppercase tag unchanged; Rust framing trims CR/LF and [hex decoding accepts uppercase](https://github.com/postfiatorg/postfiatl1v2/blob/4f7673018730ee13d576883dba60c19e9627a439/crates/storage/src/integrity.rs#L165-L185). Extra blank separators are also preserved by the exporter but trimmed from the Rust body. Recommend describing canonical-writer compatibility, not parser equivalence. These are synthetic boundary observations, not evidence that the fresh node writer emits these alternate forms; no native MAC verification was run.

2. **Medium deployment caveat, author-disclosed and not a newly introduced regression:** [the block](https://github.com/postfiatorg/postfiatl1v2/blob/4f7673018730ee13d576883dba60c19e9627a439/scripts/testnet-config-bundle#L355-L361) uses sudo for mkdir/copy/install mode600, then runs migration/status/run without sudo or an ownership handoff. A non-root operator starting from freshly root-owned default directories needs an explicit runtime-identity/ownership prerequisite. The test [removes sudo](https://github.com/postfiatorg/postfiatl1v2/blob/4f7673018730ee13d576883dba60c19e9627a439/scripts/test-testnet-config-bundle#L150-L171), so its pass cannot establish that deployment case. This is source-based permission reasoning; no privileged command or remote deployment was executed. Preserve the author's limitation and clarify the intended operator identity before advertising a real-host recipe.

3. **Low, already disclosed config inconsistency:** `validators/validator-N.json` still exposes [service.run_command](https://github.com/postfiatorg/postfiatl1v2/blob/4f7673018730ee13d576883dba60c19e9627a439/scripts/testnet-config-bundle#L279-L284) without the devnet flag now present in the runbook. Treat that field as a separate follow-up; this review does not claim to fix it.

Validation: Bash5.3.20 syntax checks pass for both revisions of generator/local harness; both upstream Python scripts parse. The unchanged upstream scripts pass with my explicitly synthetic stub at 12 and25 validators, including head's new validator-1 runbook check. The new upstream check against the base generator exits1 with `per-validator block exited 21: STUB: status/run before migration`; head exits0. This is an independent command-order oracle, **not** a native reproduction of the author's MAC-error transcript.

All14 original control methods pass: canonical tag removal, LF/multiline tails, untagged byte preservation, malformed/case/CRLF variants, nonfinal/no-body markers, missing source, source nonmutation, shipped-byte hashes, private sentinel exclusion, split-key permissions, generated commands, five injected runbook failures (migration/run/identity/genesis/verify), corrupted manifest detection, unchanged local-harness source ordering, and base-red/head-green. Ten pinned source/dependency files are hashed. The local harness itself was source-reviewed and syntax-checked only; it was not executed. The stub creates no real keys, MACs, signatures, transfers, or network connections. Native full-node migration and readiness remain unverified; the author's Linux results remain attributed to the author.


## Evidence interpretation

All successful executable node-facing checks in this packet use `stub_node.py`, a deterministic fixture producer/order oracle. Its synthetic markers and key-field strings are not valid keys or MACs. Its migrate operation validates fixture JSON and writes only an order marker; its status/run/verify outputs are synthetic. Nothing in these results establishes cryptographic integrity or native startup. The unchanged upstream suite's words such as "verify-state" and "keys" refer to this stub here. Release-only faucet checks are skipped because the stub identifies itself as build_profile=stub. No funds, signing, native fullnode, sudo, systemd, real hosts or background node were used.

The full local harness was inspected and syntax-checked at unchanged source hashes; its Rust-backed end-to-end runtime was not executed. Source-linked storage-format facts are code inspection, not Rust test results. Empty fixture Git repositories supply generator metadata only; they do not represent upstream commit history. `source-manifest.json` records the actual source pins and all10 byte hashes. Both changed files were read in full; the relevant storage writer/parser/migration/key-format and local-harness dependencies were inspected.

Setup disclosure: the initial conventional Homebrew Bash path did not exist (exit127). System Bash was3.2.57, unsuitable for mapfile. The existing local Bash5.3.20 was selected and hashed. No source was changed to make tests pass. All test-run rows in results.json retain their numeric exits; the only expected red is the head regression function against the base generator (process exit1, inner stub exit21). Fourteen original unittest methods completed successfully. The command table, separate stdout/stderr and complete harness are embedded below. Machine-local paths alone are normalized to <REVIEW_ROOT>/<REVIEW_BASH>/python3 in published logs and command metadata; no failure text is elided. Full original raw streams are retained locally.

## Replay

Requirements: Python3.10+, Bash4+, git, jq, sha256sum and ordinary POSIX utilities. Download this exact commit-pinned REPORT.md with no authentication. Extract the marked files using the code below into a fresh empty writable directory, verify checksums, set REVIEW_BASH to an existing Bash4+ executable, and run `python3 replay.py`. Replay anonymously downloads the ten pinned source files, verifies their bytes/hashes, and executes the offline suite. It performs no node downloads/builds and needs no credentials.

```python
from pathlib import Path
import hashlib,json,re
report=Path('REPORT.md').read_text()
for name,body in re.findall(r'<!-- FILE: ([^\n]+) -->\n````[^\n]*\n(.*?)\n````\n<!-- END FILE -->',report,re.S):
    path=Path(name)
    assert not path.is_absolute() and '..' not in path.parts
    path.parent.mkdir(parents=True,exist_ok=True)
    path.write_text(body)
for name,digest in json.loads(Path('checksums.json').read_text()).items():
    assert hashlib.sha256(Path(name).read_bytes()).hexdigest()==digest,name
```

```sh
export REVIEW_BASH=/absolute/path/to/bash
python3 replay.py
```

Expected terminal line: `REPLAY PASS: base-red/head-green STUB; 14 original controls; native migration/readiness unverified`.

<!-- FILE: REVIEW.md -->
````text
Independent review of both changed scripts at head `4f7673018730ee13d576883dba60c19e9627a439` against base `7cccb4cc23ec222129bb63258c6141e85f767807`. Implementation and original upstream-test credit belongs to **bradsbots**. This review and its additional offline controls were prepared with Codex assistance; I claim review work only.

**Qualified verdict:** no blocking finding in the canonical writer-format export and the temporary-directory, unprivileged **stub** execution path. This does **not** certify native migration, real validator readiness, or following the default sudo runbook. Two operational limitations already disclosed by the author remain, and the trailer-equivalence wording needs narrowing.

1. **Low, framing/documentation clarification:** the [export function](https://github.com/postfiatorg/postfiatl1v2/blob/4f7673018730ee13d576883dba60c19e9627a439/scripts/testnet-config-bundle#L84-L103) is compatible with the canonical lowercase-hex/LF [writer](https://github.com/postfiatorg/postfiatl1v2/blob/4f7673018730ee13d576883dba60c19e9627a439/crates/storage/src/lib.rs#L1013-L1037), but is not equivalent to [split_mac_trailer](https://github.com/postfiatorg/postfiatl1v2/blob/4f7673018730ee13d576883dba60c19e9627a439/crates/storage/src/lib.rs#L2451-L2457). Actual-function fixtures retain a CRLF-terminated tag or an uppercase tag unchanged; Rust framing trims CR/LF and [hex decoding accepts uppercase](https://github.com/postfiatorg/postfiatl1v2/blob/4f7673018730ee13d576883dba60c19e9627a439/crates/storage/src/integrity.rs#L165-L185). Extra blank separators are also preserved by the exporter but trimmed from the Rust body. Recommend describing canonical-writer compatibility, not parser equivalence. These are synthetic boundary observations, not evidence that the fresh node writer emits these alternate forms; no native MAC verification was run.

2. **Medium deployment caveat, author-disclosed and not a newly introduced regression:** [the block](https://github.com/postfiatorg/postfiatl1v2/blob/4f7673018730ee13d576883dba60c19e9627a439/scripts/testnet-config-bundle#L355-L361) uses sudo for mkdir/copy/install mode600, then runs migration/status/run without sudo or an ownership handoff. A non-root operator starting from freshly root-owned default directories needs an explicit runtime-identity/ownership prerequisite. The test [removes sudo](https://github.com/postfiatorg/postfiatl1v2/blob/4f7673018730ee13d576883dba60c19e9627a439/scripts/test-testnet-config-bundle#L150-L171), so its pass cannot establish that deployment case. This is source-based permission reasoning; no privileged command or remote deployment was executed. Preserve the author's limitation and clarify the intended operator identity before advertising a real-host recipe.

3. **Low, already disclosed config inconsistency:** `validators/validator-N.json` still exposes [service.run_command](https://github.com/postfiatorg/postfiatl1v2/blob/4f7673018730ee13d576883dba60c19e9627a439/scripts/testnet-config-bundle#L279-L284) without the devnet flag now present in the runbook. Treat that field as a separate follow-up; this review does not claim to fix it.

Validation: Bash5.3.20 syntax checks pass for both revisions of generator/local harness; both upstream Python scripts parse. The unchanged upstream scripts pass with my explicitly synthetic stub at 12 and25 validators, including head's new validator-1 runbook check. The new upstream check against the base generator exits1 with `per-validator block exited 21: STUB: status/run before migration`; head exits0. This is an independent command-order oracle, **not** a native reproduction of the author's MAC-error transcript.

All14 original control methods pass: canonical tag removal, LF/multiline tails, untagged byte preservation, malformed/case/CRLF variants, nonfinal/no-body markers, missing source, source nonmutation, shipped-byte hashes, private sentinel exclusion, split-key permissions, generated commands, five injected runbook failures (migration/run/identity/genesis/verify), corrupted manifest detection, unchanged local-harness source ordering, and base-red/head-green. Ten pinned source/dependency files are hashed. The local harness itself was source-reviewed and syntax-checked only; it was not executed. The stub creates no real keys, MACs, signatures, transfers, or network connections. Native full-node migration and readiness remain unverified; the author's Linux results remain attributed to the author.

````
<!-- END FILE -->

<!-- FILE: stub_node.py -->
````text
#!/usr/bin/env python3
"""Deterministic fixture producer and command-order oracle; NOT a node.
No cryptography, signing, network, genuine keys, or chain execution.
Only writes beneath the supplied temporary fixture directories.
"""
import json, os, sys
from pathlib import Path

args=sys.argv[1:]; cmd=args[0] if args else ''
def arg(flag, default=None):
    return args[args.index(flag)+1] if flag in args else default
def fail(message,code=23):
    print('STUB: '+message,file=sys.stderr);sys.exit(code)
def write(path,value,mode=None):
    path=Path(path);path.parent.mkdir(parents=True,exist_ok=True)
    path.write_text(json.dumps(value,sort_keys=True)+'\n')
    if mode is not None: path.chmod(mode)
G='fixture-genesis-not-a-real-hash'
TAG='pftmac1:'+'ab'*48
PUBLIC=['genesis.json','governance.json','ledger.json','blocks.json','batch_archive.json','mempool.json','ordered_batches.json','receipts.json','shielded.json','bridge.json']
trace=os.environ.get('STUB_TRACE')
if trace:
    with open(trace,'a') as f:f.write(json.dumps({'cmd':cmd,'args':args[1:]})+'\n')
fault=os.environ.get('STUB_FAULT','')
if cmd=='topology':
    hosts=arg('--hosts')
    hosts=hosts.split(',') if hosts is not None else [f'validator-{i}.testnet.local' for i in range(int(arg('--validators','2')))]
    base=int(arg('--base-port','40000'));rpc=int(arg('--rpc-base-port','41000'))
    peers=[]
    for i,host in enumerate(hosts):
        kind='ip6' if ':' in host else 'ip4' if host.replace('.','').isdigit() else 'dns4'
        peers.append(dict(node_id=f'validator-{i}',host=host,p2p_port=base+2*i,rpc_port=rpc+i,p2p_address=f'/{kind}/{host}/tcp/{base+2*i}'))
    write(arg('--output'),dict(topology_id='fixture-topology',genesis_hash=G,protocol_version=1,peers=sorted(peers,key=lambda p:p['node_id'])))
elif cmd in ['init','init-consensus-v2']:
    data=Path(arg('--data-dir'));key=arg('--faucet-key-output')
    if key is None or Path(key).resolve().is_relative_to(data.resolve()):fail('fixture init needs outside key path',2)
    data.mkdir(parents=True,exist_ok=True)
    for name in PUBLIC:
        (data/name).write_text(json.dumps({'fixture':name,'genesis_hash':G},sort_keys=True)+'\n'+TAG+'\n')
    account={'address':'fixture-address','public_key_hex':'NOT-A-REAL-PUBLIC-KEY'}
    write(data/'faucet_account.json',account)
    write(key,dict(account,private_key_hex='SYNTHETIC-NON-KEY-FAUCET'),0o600)
    for name in ['validator_registry.json','validator_registry_genesis.json']:write(data/name,{'validators':[]})
    (data/'.integrity.key').write_text('SYNTHETIC-NON-KEY-INTEGRITY\n')
    print(json.dumps({'build_profile':'stub','node_id':arg('--node-id'),'genesis_hash':G}))
elif cmd=='validator-keys':
    write(Path(arg('--data-dir'))/'validator_keys.json',{'validators':[{'node_id':f'validator-{i}','private_key_hex':f'SYNTHETIC-NON-KEY-VALIDATOR-{i}'} for i in range(int(arg('--validators')))]},0o600)
elif cmd in ['storage-integrity-migrate-legacy','status','run','verify-state']:
    data=Path(arg('--data-dir'))
    if cmd=='storage-integrity-migrate-legacy':
        if '--offline-confirmed' not in args:fail('offline acknowledgement absent')
        if fault=='migration':fail('injected migration failure',31)
        for name in PUBLIC+['node_state.json']:
            text=(data/name).read_text()
            if 'pftmac1:' in text:fail('foreign source trailer remains',24)
            json.loads(text)
        (data/'.stub-migrated').write_text('ORDER-ORACLE-NOT-REAL-MIGRATION\n')
    else:
        if not (data/'.stub-migrated').is_file():fail('status/run before migration',21)
        if cmd=='run' and '--unsafe-devnet-json-storage' not in args:fail('missing devnet acknowledgement',22)
        if cmd=='run' and fault=='run':fail('injected run failure',32)
        node=json.loads((data/'node_state.json').read_text())['node_id']
        keys=json.loads((data/'validator_keys.json').read_text())['validators']
        if [k['node_id'] for k in keys]!=[node]:fail('wrong synthetic validator identity',25)
        print(json.dumps({'node_id':'WRONG' if fault=='identity' else node,'genesis_hash':'WRONG' if fault=='genesis' else G,'verified':fault!='verify'}))
else:fail('unsupported command; no native or financial operations implemented',64)

````
<!-- END FILE -->

<!-- FILE: test_controls.py -->
````text
"""Original tests of the actual pinned generator and unchanged upstream functions.
All node invocations use stub_node.py; no native-node assertions are inferred.
"""
import hashlib, importlib.machinery, importlib.util, json, os, re, shutil, stat, subprocess, sys, tempfile, unittest
from pathlib import Path
ROOT=Path(__file__).resolve().parent
BASH=os.environ['REVIEW_BASH']
STUB=ROOT/'stub_node.py'
TAG=b'pftmac1:'+b'ab'*48
def module(variant):
    p=ROOT/'sources'/variant/'scripts/test-testnet-config-bundle'
    loader=importlib.machinery.SourceFileLoader('upstream_'+variant,str(p))
    spec=importlib.util.spec_from_loader(loader.name,loader);m=importlib.util.module_from_spec(spec);loader.exec_module(m);return m
def function(variant):
    text=(ROOT/'sources'/variant/'scripts/testnet-config-bundle').read_text()
    a=text.index('copy_public_artifact() {');b=text.index('\n}\n',a)+3
    return text[a:b]
def copy(variant,raw):
    with tempfile.TemporaryDirectory(prefix='copy594-') as d:
        d=Path(d);s=d/'source';t=d/'target';s.write_bytes(raw);before=s.stat()
        r=subprocess.run([BASH,'-e','-o','pipefail','-c',function(variant)+'\ncopy_public_artifact "$1" "$2"','fixture',str(s),str(t)],capture_output=True)
        assert r.returncode==0,(r.returncode,r.stderr)
        assert s.read_bytes()==raw and s.stat().st_mtime_ns==before.st_mtime_ns
        return t.read_bytes()
class BoundaryTests(unittest.TestCase):
    def test_01_exact_writer_tag_removed_head_retained_base(self):
        raw=b'{"x":1}\n'+TAG+b'\n'
        self.assertEqual(copy('head',raw),b'{"x":1}\n');self.assertEqual(copy('base',raw),raw)
    def test_02_lf_tail_and_multiline_body(self):
        for tail in [b'',b'\n',b'\n\n\n']:
            raw=b'{\n "x":1\n}\n'+TAG+tail
            self.assertEqual(copy('head',raw),b'{\n "x":1\n}\n')
    def test_03_untagged_byte_preservation(self):
        for raw in [b'',b'{}',b'{}\n\n',b'{\r\n}\r\n',b'\xff\x00\n',b'  {"x": "text"}\n']:
            for variant in ['base','head']:self.assertEqual(copy(variant,raw),raw)
    def test_04_malformed_or_wrong_case_trailers_retained(self):
        for tag in [b'pftmac1:'+b'ab'*47,b'pftmac1:'+b'ab'*49,b'pftmac1:'+b'AB'*48,b'pftmac1:'+b'zz'*48,b'PFTMAC1:'+b'ab'*48,TAG+b' ',TAG+b'\r']:
            raw=b'{}\n'+tag+b'\n';self.assertEqual(copy('head',raw),raw)
    def test_05_crlf_differs_from_rust_splitter(self):
        raw=b'{}\r\n'+TAG+b'\r\n';self.assertEqual(copy('head',raw),raw)
        # Source-derived parser framing only; NOT Rust execution or MAC verification.
        last=raw.rstrip(b'\r\n').splitlines()[-1];self.assertEqual(last,TAG)
    def test_06_marker_without_body_and_nonfinal_marker_retained(self):
        for raw in [TAG+b'\n',b'{}\n'+TAG+b'\nmore\n',b'{"pftmac1":"inside"}\n']:
            self.assertEqual(copy('head',raw),raw)
    def test_07_separator_blank_lines_are_not_all_trimmed(self):
        self.assertEqual(copy('head',b'{}\n\n'+TAG+b'\n'),b'{}\n\n')
    def test_08_missing_source_is_nonzero(self):
        with tempfile.TemporaryDirectory(prefix='missing594-') as d:
            r=subprocess.run([BASH,'-c',function('head')+'\ncopy_public_artifact "$1" "$2"','fixture',d+'/absent',d+'/out'],capture_output=True)
            self.assertEqual(r.returncode,1);self.assertIn(b'missing required public artifact:',r.stderr)
    def test_09_whole_bundle_boundaries_hashes_and_source_nonmutation(self):
        m=module('head')
        with tempfile.TemporaryDirectory(prefix='whole594-') as d:
            d=Path(d);manifest,private=m.run_bundle(STUB,2,d,None,{'REMOTE_DATA_ROOT':str(d/'remote'),'REMOTE_LOG_ROOT':str(d/'log'),'BINARY_PATH':str(STUB)})
            m.check_bundle(2,manifest,private,None)
            bundle=manifest.parent
            public_text=b''.join(p.read_bytes() for p in bundle.rglob('*') if p.is_file())
            self.assertNotIn(b'SYNTHETIC-NON-KEY',public_text)
            self.assertFalse(list(bundle.rglob('.integrity.key')))
            for name in m.PUBLIC_STATE_FILES[:10]:
                src=(private/'source-node'/name).read_bytes();self.assertTrue(src.endswith(TAG+b'\n'))
                self.assertEqual((bundle/name).read_bytes(),src[:-(len(TAG)+1)])
            self.assertEqual(stat.S_IMODE(private.stat().st_mode),0o700)
            for i in range(2):self.assertEqual(stat.S_IMODE((private/f'validators/validator-{i}/validator_keys.json').stat().st_mode),0o600)
            config=json.loads((bundle/'validators/validator-1.json').read_text())
            self.assertNotIn('--unsafe-devnet-json-storage',config['service']['run_command'])
            block=(bundle/'runbook.md').read_text().split('## Per Validator Setup',1)[1].split('```sh\n',1)[1].split('```',1)[0]
            self.assertLess(block.index('storage-integrity-migrate-legacy'),block.index(' status --'))
            self.assertLess(block.index(' status --'),block.index(' run --unsafe-devnet-json-storage'))
            self.assertIn('sudo install -m 600',block)
            self.assertNotIn('sudo '+str(STUB),block) # explicit privilege-coverage limit
            self.assertNotIn('chown',block)
    def test_10_upstream_runbook_function_detects_failures(self):
        m=module('head')
        for fault,expected in [('migration','exited 31'),('run','exited 32'),('identity','status node_id WRONG'),('genesis','genesis hash differs'),('verify','did not verify')]:
            os.environ['STUB_FAULT']=fault
            try:
                with self.assertRaisesRegex(AssertionError,expected):m.check_runbook_validator_setup(STUB)
            finally:os.environ.pop('STUB_FAULT',None)
    def test_11_upstream_manifest_checker_detects_corruption(self):
        m=module('head')
        with tempfile.TemporaryDirectory(prefix='manifest594-') as d:
            manifest,private=m.run_bundle(STUB,2,Path(d),None)
            (manifest.parent/'genesis.json').write_text('{}\n')
            with self.assertRaisesRegex(AssertionError,'genesis.json'):m.check_bundle(2,manifest,private,None)
    def test_12_unchanged_harness_source_compatibility(self):
        base=(ROOT/'sources/base/scripts/testnet-local-harness').read_bytes();head=(ROOT/'sources/head/scripts/testnet-local-harness').read_bytes()
        self.assertEqual(base,head);text=head.decode()
        self.assertIn('copy_private_file "$key_material_dir/source-node/.integrity.key"',text)
        migration=text.index('"$POSTFIAT_NODE_BIN" storage-integrity-migrate-legacy')
        self.assertGreater(migration,text.index('write_node_state "$node_dir/node_state.json"'))
        self.assertLess(migration,text.index('"$POSTFIAT_NODE_BIN" run --unsafe-devnet-json-storage'))
    def test_13_upstream_new_test_on_base_generator_is_red(self):
        m=module('head');m.ROOT=ROOT/'sources/base'
        with self.assertRaisesRegex(AssertionError,'status/run before migration'):m.check_runbook_validator_setup(STUB)
    def test_14_head_runbook_stub_is_green(self):
        module('head').check_runbook_validator_setup(STUB)
if __name__=='__main__':unittest.main(verbosity=2)

````
<!-- END FILE -->

<!-- FILE: run_tests.py -->
````text
"""Offline-only review execution after public pinned sources are present."""
import hashlib,json,os,platform,shutil,subprocess,sys
from pathlib import Path
p=Path(__file__).resolve().parent
bash=Path(os.environ['REVIEW_BASH']).resolve()
assert bash.is_file()
version=subprocess.check_output([str(bash),'--version'],text=True).splitlines()[0]
assert int(version.split('version ',1)[1].split('.')[0])>=4,version
bin_dir=p/'fixture-bin';bin_dir.mkdir(exist_ok=True)
link=bin_dir/'bash'
if not link.exists():link.symlink_to(bash)
env=dict(os.environ,PATH=str(bin_dir)+os.pathsep+os.environ['PATH'],REVIEW_BASH=str(bash),PYTHONDONTWRITEBYTECODE='1')
(p/'stub_node.py').chmod(0o755)
manifest=json.loads((p/'source-manifest.json').read_text())
for row in manifest:
    f=p/'sources'/row['variant']/row['path'];data=f.read_bytes()
    assert hashlib.sha256(data).hexdigest()==row['sha256'] and len(data)==row['bytes'],str(f)
for variant in ['base','head']:
    root=p/'sources'/variant
    for name in ['testnet-config-bundle','test-testnet-config-bundle']:(root/'scripts'/name).chmod(0o755)
    # Generator records git metadata; a disposable EMPTY fixture repo avoids
    # dependence on the caller's repository. Pins are in source-manifest.json.
    if not (root/'.git').exists():
        subprocess.run(['git','init','-q',str(root)],check=True,capture_output=True)
        subprocess.run(['git','-c','user.name=Review fixture','-c','user.email=fixture@example.invalid','-c','commit.gpgsign=false','commit','--allow-empty','-qm','Empty fixture metadata only'],cwd=root,check=True,capture_output=True)
logs=p/'logs';logs.mkdir(exist_ok=True);rows=[]
def run(name,argv,expected=0,extra=None):
    r=subprocess.run(argv,cwd=p,env=dict(env,**(extra or {})),capture_output=True,timeout=240)
    (logs/(name+'.stdout.txt')).write_bytes(r.stdout);(logs/(name+'.stderr.txt')).write_bytes(r.stderr)
    row=dict(name=name,command=argv,exitCode=r.returncode,expectedExitCode=expected,stdout='logs/'+name+'.stdout.txt',stderr='logs/'+name+'.stderr.txt')
    rows.append(row);(p/'results.json').write_text(json.dumps(rows,indent=2)+'\n')
    print(name,'exit',r.returncode,'expected',expected,flush=True)
    if r.returncode!=expected:
        print(r.stdout.decode(errors='replace')[-2000:]);print(r.stderr.decode(errors='replace')[-3000:]);raise AssertionError(name)
for variant in ['base','head']:
    for script in ['testnet-config-bundle','testnet-local-harness']:run(variant+'-syntax-'+script,[str(bash),'-n','sources/'+variant+'/scripts/'+script])
    run(variant+'-python-syntax',[sys.executable,'-c',"import ast,pathlib;ast.parse(pathlib.Path('sources/"+variant+"/scripts/test-testnet-config-bundle').read_text());print('Python syntax OK')"])
    run(variant+'-unchanged-upstream-stub',[sys.executable,'sources/'+variant+'/scripts/test-testnet-config-bundle','12','25'],extra={'POSTFIAT_NODE_BIN':str(p/'stub_node.py')})
run('head-new-test-on-base-stub',[sys.executable,'-c',"from test_controls import module,ROOT,STUB;m=module('head');m.ROOT=ROOT/'sources/base';m.check_runbook_validator_setup(STUB)"],1)
run('original-offline-controls',[sys.executable,'test_controls.py'])
(p/'environment.json').write_text(json.dumps({'python':sys.version,'platform':platform.platform(),'bash':version,'bashBinarySha256':hashlib.sha256(bash.read_bytes()).hexdigest(),'node':'Deterministic stub only; no native node, real keys, MACs, transfers or network','gitMetadata':'Disposable empty fixture repo; source pins independently hash-checked','sourceRowsVerified':len(manifest)},indent=2)+'\n')
print('PASS: 10 pinned source files; syntax, unchanged upstream with STUB, expected base-red, original controls',flush=True)

````
<!-- END FILE -->

<!-- FILE: replay.py -->
````text
"""Set REVIEW_BASH to an existing Bash >=4; run in extracted report directory.
Downloads ONLY public hash-pinned source files, then runs offline stub tests.
"""
import concurrent.futures,hashlib,json,os,subprocess,sys,urllib.request
from pathlib import Path
p=Path(__file__).resolve().parent
def fetch(row):
    assert row['variant'] in ['base','head']
    path=Path(row['path']);assert not path.is_absolute() and '..' not in path.parts
    assert row['url'].startswith('https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/')
    raw=urllib.request.urlopen(row['url'],timeout=60).read()
    assert hashlib.sha256(raw).hexdigest()==row['sha256'] and len(raw)==row['bytes']
    dst=p/'sources'/row['variant']/path;dst.parent.mkdir(parents=True,exist_ok=True);dst.write_bytes(raw)
rows=json.loads((p/'source-manifest.json').read_text())
with concurrent.futures.ThreadPoolExecutor(max_workers=6) as pool:list(pool.map(fetch,rows))
print('ANONYMOUS SOURCE HASH VERIFICATION:',len(rows),flush=True)
r=subprocess.run([sys.executable,str(p/'run_tests.py')],cwd=p);assert r.returncode==0
red=(p/'logs/head-new-test-on-base-stub.stderr.txt').read_text()
assert 'status/run before migration' in red and 'AssertionError' in red
green=(p/'logs/head-unchanged-upstream-stub.stdout.txt').read_text();assert 'ok: runbook per-validator block' in green
controls=(p/'logs/original-offline-controls.stderr.txt').read_text();assert 'Ran 14 tests' in controls and '\nOK\n' in controls
print('REPLAY PASS: base-red/head-green STUB; 14 original controls; native migration/readiness unverified')

````
<!-- END FILE -->

<!-- FILE: source-manifest.json -->
````text
[
  {
    "variant": "head",
    "path": "crates/storage/src/integrity.rs",
    "commit": "4f7673018730ee13d576883dba60c19e9627a439",
    "bytes": 14403,
    "sha256": "a0534e587da7f5734ead61507b21ddce97d482e1624969adbcfd2d7fdb1aaa00",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/4f7673018730ee13d576883dba60c19e9627a439/crates/storage/src/integrity.rs"
  },
  {
    "variant": "head",
    "path": "crates/storage/src/lib.rs",
    "commit": "4f7673018730ee13d576883dba60c19e9627a439",
    "bytes": 180684,
    "sha256": "41c076d042af04c74df7c69d28142056e79703c1e4c55f471bf5a54af91e6f31",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/4f7673018730ee13d576883dba60c19e9627a439/crates/storage/src/lib.rs"
  },
  {
    "variant": "head",
    "path": "scripts/test-testnet-config-bundle",
    "commit": "4f7673018730ee13d576883dba60c19e9627a439",
    "bytes": 23843,
    "sha256": "f35fc71bdc9c7082194bf411da6661deccc5d3b56639b4951881dbe3e101c5d7",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/4f7673018730ee13d576883dba60c19e9627a439/scripts/test-testnet-config-bundle"
  },
  {
    "variant": "head",
    "path": "scripts/testnet-config-bundle",
    "commit": "4f7673018730ee13d576883dba60c19e9627a439",
    "bytes": 16062,
    "sha256": "48873b37aba43b7e3d05cc0b9fe4a342c614d904f1b6b168627d97d74f2a46b3",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/4f7673018730ee13d576883dba60c19e9627a439/scripts/testnet-config-bundle"
  },
  {
    "variant": "head",
    "path": "scripts/testnet-local-harness",
    "commit": "4f7673018730ee13d576883dba60c19e9627a439",
    "bytes": 10003,
    "sha256": "0b7111b0024d43e36d2c2db7f54b02f2def6b1bc90c85676dbcd821a2cbfc0dd",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/4f7673018730ee13d576883dba60c19e9627a439/scripts/testnet-local-harness"
  },
  {
    "variant": "base",
    "path": "crates/storage/src/integrity.rs",
    "commit": "7cccb4cc23ec222129bb63258c6141e85f767807",
    "bytes": 14403,
    "sha256": "a0534e587da7f5734ead61507b21ddce97d482e1624969adbcfd2d7fdb1aaa00",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/7cccb4cc23ec222129bb63258c6141e85f767807/crates/storage/src/integrity.rs"
  },
  {
    "variant": "base",
    "path": "crates/storage/src/lib.rs",
    "commit": "7cccb4cc23ec222129bb63258c6141e85f767807",
    "bytes": 180684,
    "sha256": "41c076d042af04c74df7c69d28142056e79703c1e4c55f471bf5a54af91e6f31",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/7cccb4cc23ec222129bb63258c6141e85f767807/crates/storage/src/lib.rs"
  },
  {
    "variant": "base",
    "path": "scripts/test-testnet-config-bundle",
    "commit": "7cccb4cc23ec222129bb63258c6141e85f767807",
    "bytes": 19939,
    "sha256": "5776ba1ce784fe68a0893ef93317a4e7fe7ea253a264ceae936955aaee1fe069",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/7cccb4cc23ec222129bb63258c6141e85f767807/scripts/test-testnet-config-bundle"
  },
  {
    "variant": "base",
    "path": "scripts/testnet-config-bundle",
    "commit": "7cccb4cc23ec222129bb63258c6141e85f767807",
    "bytes": 15395,
    "sha256": "e8571807b66f25c7c40114a6488e92b5caa729e2f953130fe80bc99a7bacff98",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/7cccb4cc23ec222129bb63258c6141e85f767807/scripts/testnet-config-bundle"
  },
  {
    "variant": "base",
    "path": "scripts/testnet-local-harness",
    "commit": "7cccb4cc23ec222129bb63258c6141e85f767807",
    "bytes": 10003,
    "sha256": "0b7111b0024d43e36d2c2db7f54b02f2def6b1bc90c85676dbcd821a2cbfc0dd",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/7cccb4cc23ec222129bb63258c6141e85f767807/scripts/testnet-local-harness"
  }
]

````
<!-- END FILE -->

<!-- FILE: environment.json -->
````text
{
  "python": "3.13.0 (v3.13.0:60403a5409f, Oct  7 2024, 00:37:40) [Clang 15.0.0 (clang-1500.3.9.4)]",
  "platform": "macOS-26.7.3-arm64-arm-64bit-Mach-O",
  "bash": "GNU bash, version 5.3.20(1)-release (aarch64-apple-darwin25.6.0)",
  "bashBinarySha256": "d62ce35c89f22673804aba987e0e341f65d1dca5270780d120082268dc92e1dc",
  "node": "Deterministic stub only; no native node, real keys, MACs, transfers or network",
  "gitMetadata": "Disposable empty fixture repo; source pins independently hash-checked",
  "sourceRowsVerified": 10
}

````
<!-- END FILE -->

<!-- FILE: initial-prerequisites.json -->
````text
{
  "initialChecks": [
    {
      "command": "/opt/homebrew/bin/bash --version",
      "exitCode": 127,
      "stderr": "zsh:1: no such file or directory: /opt/homebrew/bin/bash"
    },
    {
      "command": "bash --version",
      "exitCode": 0,
      "version": "GNU bash 3.2.57; lacks mapfile; not used to run generator"
    }
  ],
  "resolution": {
    "bash": "5.3.20",
    "binarySha256": "d62ce35c89f22673804aba987e0e341f65d1dca5270780d120082268dc92e1dc",
    "source": "Existing locally prepared Bash binary; source scripts unmodified"
  }
}

````
<!-- END FILE -->

<!-- FILE: results.json -->
````text
[
  {
    "name": "base-syntax-testnet-config-bundle",
    "command": [
      "<REVIEW_BASH>",
      "-n",
      "sources/base/scripts/testnet-config-bundle"
    ],
    "exitCode": 0,
    "expectedExitCode": 0,
    "stdout": "logs/base-syntax-testnet-config-bundle.stdout.txt",
    "stderr": "logs/base-syntax-testnet-config-bundle.stderr.txt"
  },
  {
    "name": "base-syntax-testnet-local-harness",
    "command": [
      "<REVIEW_BASH>",
      "-n",
      "sources/base/scripts/testnet-local-harness"
    ],
    "exitCode": 0,
    "expectedExitCode": 0,
    "stdout": "logs/base-syntax-testnet-local-harness.stdout.txt",
    "stderr": "logs/base-syntax-testnet-local-harness.stderr.txt"
  },
  {
    "name": "base-python-syntax",
    "command": [
      "python3",
      "-c",
      "import ast,pathlib;ast.parse(pathlib.Path('sources/base/scripts/test-testnet-config-bundle').read_text());print('Python syntax OK')"
    ],
    "exitCode": 0,
    "expectedExitCode": 0,
    "stdout": "logs/base-python-syntax.stdout.txt",
    "stderr": "logs/base-python-syntax.stderr.txt"
  },
  {
    "name": "base-unchanged-upstream-stub",
    "command": [
      "python3",
      "sources/base/scripts/test-testnet-config-bundle",
      "12",
      "25"
    ],
    "exitCode": 0,
    "expectedExitCode": 0,
    "stdout": "logs/base-unchanged-upstream-stub.stdout.txt",
    "stderr": "logs/base-unchanged-upstream-stub.stderr.txt"
  },
  {
    "name": "head-syntax-testnet-config-bundle",
    "command": [
      "<REVIEW_BASH>",
      "-n",
      "sources/head/scripts/testnet-config-bundle"
    ],
    "exitCode": 0,
    "expectedExitCode": 0,
    "stdout": "logs/head-syntax-testnet-config-bundle.stdout.txt",
    "stderr": "logs/head-syntax-testnet-config-bundle.stderr.txt"
  },
  {
    "name": "head-syntax-testnet-local-harness",
    "command": [
      "<REVIEW_BASH>",
      "-n",
      "sources/head/scripts/testnet-local-harness"
    ],
    "exitCode": 0,
    "expectedExitCode": 0,
    "stdout": "logs/head-syntax-testnet-local-harness.stdout.txt",
    "stderr": "logs/head-syntax-testnet-local-harness.stderr.txt"
  },
  {
    "name": "head-python-syntax",
    "command": [
      "python3",
      "-c",
      "import ast,pathlib;ast.parse(pathlib.Path('sources/head/scripts/test-testnet-config-bundle').read_text());print('Python syntax OK')"
    ],
    "exitCode": 0,
    "expectedExitCode": 0,
    "stdout": "logs/head-python-syntax.stdout.txt",
    "stderr": "logs/head-python-syntax.stderr.txt"
  },
  {
    "name": "head-unchanged-upstream-stub",
    "command": [
      "python3",
      "sources/head/scripts/test-testnet-config-bundle",
      "12",
      "25"
    ],
    "exitCode": 0,
    "expectedExitCode": 0,
    "stdout": "logs/head-unchanged-upstream-stub.stdout.txt",
    "stderr": "logs/head-unchanged-upstream-stub.stderr.txt"
  },
  {
    "name": "head-new-test-on-base-stub",
    "command": [
      "python3",
      "-c",
      "from test_controls import module,ROOT,STUB;m=module('head');m.ROOT=ROOT/'sources/base';m.check_runbook_validator_setup(STUB)"
    ],
    "exitCode": 1,
    "expectedExitCode": 1,
    "stdout": "logs/head-new-test-on-base-stub.stdout.txt",
    "stderr": "logs/head-new-test-on-base-stub.stderr.txt"
  },
  {
    "name": "original-offline-controls",
    "command": [
      "python3",
      "test_controls.py"
    ],
    "exitCode": 0,
    "expectedExitCode": 0,
    "stdout": "logs/original-offline-controls.stdout.txt",
    "stderr": "logs/original-offline-controls.stderr.txt"
  }
]

````
<!-- END FILE -->

<!-- FILE: logs/base-python-syntax.stderr.txt -->
````text

````
<!-- END FILE -->

<!-- FILE: logs/base-python-syntax.stdout.txt -->
````text
Python syntax OK

````
<!-- END FILE -->

<!-- FILE: logs/base-syntax-testnet-config-bundle.stderr.txt -->
````text

````
<!-- END FILE -->

<!-- FILE: logs/base-syntax-testnet-config-bundle.stdout.txt -->
````text

````
<!-- END FILE -->

<!-- FILE: logs/base-syntax-testnet-local-harness.stderr.txt -->
````text

````
<!-- END FILE -->

<!-- FILE: logs/base-syntax-testnet-local-harness.stdout.txt -->
````text

````
<!-- END FILE -->

<!-- FILE: logs/base-unchanged-upstream-stub.stderr.txt -->
````text

````
<!-- END FILE -->

<!-- FILE: logs/base-unchanged-upstream-stub.stdout.txt -->
````text
ok: init no-faucet-key-in-data-dir checks (build_profile='stub'; release faucet exclusion skipped)
ok: 12 validators (ip4 hosts): manifest, configs, topology, keys
ok: 25 validators (default hosts): manifest, configs, topology, keys

````
<!-- END FILE -->

<!-- FILE: logs/head-new-test-on-base-stub.stderr.txt -->
````text
Traceback (most recent call last):
  File "<string>", line 1, in <module>
    from test_controls import module,ROOT,STUB;m=module('head');m.ROOT=ROOT/'sources/base';m.check_runbook_validator_setup(STUB)
                                                                                           ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~^^^^^^
  File "<REVIEW_ROOT>/sources/head/scripts/test-testnet-config-bundle", line 173, in check_runbook_validator_setup
    check(setup.returncode == 0, f"runbook: per-validator block exited {setup.returncode}: {first_line(setup.stderr)}")
    ~~~~~^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  File "<REVIEW_ROOT>/sources/head/scripts/test-testnet-config-bundle", line 42, in check
    raise AssertionError(message)
AssertionError: runbook: per-validator block exited 21: STUB: status/run before migration

````
<!-- END FILE -->

<!-- FILE: logs/head-new-test-on-base-stub.stdout.txt -->
````text

````
<!-- END FILE -->

<!-- FILE: logs/head-python-syntax.stderr.txt -->
````text

````
<!-- END FILE -->

<!-- FILE: logs/head-python-syntax.stdout.txt -->
````text
Python syntax OK

````
<!-- END FILE -->

<!-- FILE: logs/head-syntax-testnet-config-bundle.stderr.txt -->
````text

````
<!-- END FILE -->

<!-- FILE: logs/head-syntax-testnet-config-bundle.stdout.txt -->
````text

````
<!-- END FILE -->

<!-- FILE: logs/head-syntax-testnet-local-harness.stderr.txt -->
````text

````
<!-- END FILE -->

<!-- FILE: logs/head-syntax-testnet-local-harness.stdout.txt -->
````text

````
<!-- END FILE -->

<!-- FILE: logs/head-unchanged-upstream-stub.stderr.txt -->
````text

````
<!-- END FILE -->

<!-- FILE: logs/head-unchanged-upstream-stub.stdout.txt -->
````text
ok: init no-faucet-key-in-data-dir checks (build_profile='stub'; release faucet exclusion skipped)
ok: runbook per-validator block (validator-1 of 2): untagged public state, migrate, status, run, verify-state
ok: 12 validators (ip4 hosts): manifest, configs, topology, keys
ok: 25 validators (default hosts): manifest, configs, topology, keys

````
<!-- END FILE -->

<!-- FILE: logs/original-offline-controls.stderr.txt -->
````text
test_01_exact_writer_tag_removed_head_retained_base (__main__.BoundaryTests.test_01_exact_writer_tag_removed_head_retained_base) ... ok
test_02_lf_tail_and_multiline_body (__main__.BoundaryTests.test_02_lf_tail_and_multiline_body) ... ok
test_03_untagged_byte_preservation (__main__.BoundaryTests.test_03_untagged_byte_preservation) ... ok
test_04_malformed_or_wrong_case_trailers_retained (__main__.BoundaryTests.test_04_malformed_or_wrong_case_trailers_retained) ... ok
test_05_crlf_differs_from_rust_splitter (__main__.BoundaryTests.test_05_crlf_differs_from_rust_splitter) ... ok
test_06_marker_without_body_and_nonfinal_marker_retained (__main__.BoundaryTests.test_06_marker_without_body_and_nonfinal_marker_retained) ... ok
test_07_separator_blank_lines_are_not_all_trimmed (__main__.BoundaryTests.test_07_separator_blank_lines_are_not_all_trimmed) ... ok
test_08_missing_source_is_nonzero (__main__.BoundaryTests.test_08_missing_source_is_nonzero) ... ok
test_09_whole_bundle_boundaries_hashes_and_source_nonmutation (__main__.BoundaryTests.test_09_whole_bundle_boundaries_hashes_and_source_nonmutation) ... ok
test_10_upstream_runbook_function_detects_failures (__main__.BoundaryTests.test_10_upstream_runbook_function_detects_failures) ... ok
test_11_upstream_manifest_checker_detects_corruption (__main__.BoundaryTests.test_11_upstream_manifest_checker_detects_corruption) ... ok
test_12_unchanged_harness_source_compatibility (__main__.BoundaryTests.test_12_unchanged_harness_source_compatibility) ... ok
test_13_upstream_new_test_on_base_generator_is_red (__main__.BoundaryTests.test_13_upstream_new_test_on_base_generator_is_red) ... ok
test_14_head_runbook_stub_is_green (__main__.BoundaryTests.test_14_head_runbook_stub_is_green) ... ok

----------------------------------------------------------------------
Ran 14 tests in 7.560s

OK

````
<!-- END FILE -->

<!-- FILE: logs/original-offline-controls.stdout.txt -->
````text

````
<!-- END FILE -->

<!-- FILE: checksums.json -->
````text
{
  "REVIEW.md": "fc6ffa2e9ea00be0adcdd953bd9d191b66287419a78684baded6943b721d5c64",
  "stub_node.py": "4301841b9299527d04066b275e1beb817a1a4981f5e58e07288e264963fa633e",
  "test_controls.py": "99b53826b443aab8cedcbf35982854a24dcd889cb23ba7ae5ddae876676cc33f",
  "run_tests.py": "88f2d06359adcf1dfff9e79d9018053539dea1f39d5923c7aa3641fd47772c4c",
  "replay.py": "b4315162d7d85b2985dddd59dd8c29f232c310917dbb93759a5eb4862f0bd631",
  "source-manifest.json": "83c1c80eabcbc7ce123394e86b4ef04697bd548631a8db5b53238e237c83d592",
  "environment.json": "a104cf23f59ec45e869d57fdae9aa338d1415840d348403ccc684bd52e99bf41",
  "initial-prerequisites.json": "6323c42ec59df90de2a71cc9f53d8461e131ed9c8a61cd947d3fbb6cb54ad8a0",
  "results.json": "82eebd4ab4b87d19148d8f75046822197e291d9050e866325bef7c8297931b33",
  "logs/base-python-syntax.stderr.txt": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
  "logs/base-python-syntax.stdout.txt": "4ae4e21919a220933c966f96d2f2b997ec81812cedbf1c02e25a495c346eecb9",
  "logs/base-syntax-testnet-config-bundle.stderr.txt": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
  "logs/base-syntax-testnet-config-bundle.stdout.txt": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
  "logs/base-syntax-testnet-local-harness.stderr.txt": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
  "logs/base-syntax-testnet-local-harness.stdout.txt": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
  "logs/base-unchanged-upstream-stub.stderr.txt": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
  "logs/base-unchanged-upstream-stub.stdout.txt": "6ca7757358f98bcf949939300c041acf370fd20b3b43b8017772995c0c111245",
  "logs/head-new-test-on-base-stub.stderr.txt": "38cc7adc36ea6a2f6f7c6e77c3b1092679c971e3716b1bfa16a826aa8384ce5b",
  "logs/head-new-test-on-base-stub.stdout.txt": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
  "logs/head-python-syntax.stderr.txt": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
  "logs/head-python-syntax.stdout.txt": "4ae4e21919a220933c966f96d2f2b997ec81812cedbf1c02e25a495c346eecb9",
  "logs/head-syntax-testnet-config-bundle.stderr.txt": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
  "logs/head-syntax-testnet-config-bundle.stdout.txt": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
  "logs/head-syntax-testnet-local-harness.stderr.txt": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
  "logs/head-syntax-testnet-local-harness.stdout.txt": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
  "logs/head-unchanged-upstream-stub.stderr.txt": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
  "logs/head-unchanged-upstream-stub.stdout.txt": "3230c9be5b994977541b6bfd31aaf60898222f1bb6d32dc4a962bba709a37301",
  "logs/original-offline-controls.stderr.txt": "6313df11c305f9025874767e4a4e14820667aba2d238772d3e683d7dd7de536f",
  "logs/original-offline-controls.stdout.txt": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
}

````
<!-- END FILE -->
