# PR584 independent storage-reader review

Date: 2026-12-07. Reviewer: citadelculture. Upstream implementation and existing tests: bradsbots.

Head: `bcde67cee765e1836ee62113ef2098dfa97dce20`.
Base: `044fc97918d8f4e367bbf77842b88c88ecd253ef`.
PR: https://github.com/postfiatorg/postfiatl1v2/pull/584 .
Merged at 2026-12-07T16:34:35Z as `4ef57b03c17833125565c86c72e454ec3c59e5f6`; the reviewed head did not change.

## Review

Independent review of both changed files at bcde67cee765e1836ee62113ef2098dfa97dce20 against 044fc97918d8f4e367bbf77842b88c88ecd253ef. Implementation, the existing tests/fixture, and the reported devnet run belong to bradsbots. My work is the source comparison and additional offline controls. The head is unchanged; this comment follows the merge at 16:34:35 UTC.

**Conclusion: no new blocking defect found for well-formed, node-written JSON-store inputs in this focused review.** The folder loader now reads the materialized snapshot before merging the append log. Equal duplicates are skipped, conflicting duplicates and height gaps are refused, and archive entries use the `(batch_kind, batch_id)` key. File inputs and the downstream compact-vote model's loader were also exercised. This is not a claim of complete NodeStore or integrity-validation equivalence.

Validation on Python 3.13: unchanged base tests 3/3 pass; unchanged head tests 7/7 pass; those same head tests pointed at the base implementation give the expected 3 failures + 1 error and 3 passes; 17 additional control methods pass. The additional controls cover malformed trailers/JSON, missing files, append-only starts, reordered fields, duplicate/conflict/gap/backstep cases, archive kind keys, explicit archive-folder CLI reads at heights 1/2/3, and the actual compact model loader/build functions. Upstream source files were not edited; the cross-base harness changes only the test module's script pointer.

Three nonblocking diagnostic boundaries are demonstrated, so “as the node does” should be read narrowly:

* A valid JSONL record without a final LF is accepted here. Rust's [read_jsonl_records_once](https://github.com/postfiatorg/postfiatl1v2/blob/bcde67cee765e1836ee62113ef2098dfa97dce20/crates/storage/src/lib.rs#L1418-L1422) refuses that partial suffix. This splitlines behavior already existed in the base script.
* The Python merge accepts synthetic heights `2.0` and `2**64`; Rust has a [u64 height](https://github.com/postfiatorg/postfiatl1v2/blob/bcde67cee765e1836ee62113ef2098dfa97dce20/crates/types/src/core_chain.rs#L991-L992) and [checked addition](https://github.com/postfiatorg/postfiatl1v2/blob/bcde67cee765e1836ee62113ef2098dfa97dce20/crates/storage/src/lib.rs#L2726-L2759). Parsed JSON equality is not Rust typed validation, consistent with the author's stated limitation.
* `Path.read_text()` normalizes a synthetic CRLF trailer, which this loader accepts; the byte-based [read_node_json](https://github.com/postfiatorg/postfiatl1v2/blob/bcde67cee765e1836ee62113ef2098dfa97dce20/python/postfiat_rpc/cobalt.py#L293-L308) refuses that trailer. The new helper also does not inherit the reference reader's bounded-read/object-only contract. The canonical LF case and invalid lower/upper/short/long/nonhex trailers were checked separately.

The [Python framing/merge code](https://github.com/postfiatorg/postfiatl1v2/blob/bcde67cee765e1836ee62113ef2098dfa97dce20/scripts/block-byte-account#L80-L180) and Rust [read_blocks](https://github.com/postfiatorg/postfiatl1v2/blob/bcde67cee765e1836ee62113ef2098dfa97dce20/crates/storage/src/lib.rs#L797-L813)/[archive merge](https://github.com/postfiatorg/postfiatl1v2/blob/bcde67cee765e1836ee62113ef2098dfa97dce20/crates/storage/src/lib.rs#L2791-L2808) support the well-formed merge comparison. Complete-envelope detection only unwraps `record`: intentionally bogus MAC strings still parse, as expected for this diagnostic tool; no authenticity claim is made.

Not run: Rust builds/native storage tests, the full Python suite, a real/devnet replay, live RPC, the complete compact-model CLI sweep, PQ-body hydration or redb. No implementation change, production data, signing or deployment. The source traces establish the Rust comparison; they are not Rust execution results. Full code, source hashes, commands, captured outputs and replay instructions are in the linked immutable report.


## Coverage and provenance

Both changed files are pinned and hashed: `scripts/block-byte-account` and `python/tests/test_block_byte_account.py`.
The existing 3/7 tests and imported block fixture are upstream work. The additional 17 unittest methods and cross-base harness are reviewer work; method counts include parameter loops and are not independent task counts.
The source manifest contains 150 files: both versions of the real Python package plus changed files, downstream model and selected Rust/Python references. It also records three absent optional instructions files. No package stubs or upstream source edits were used.
The additional controls are offline synthetic fixtures. The downstream exercise calls the real loader and `build` for today/b/c formats; it does not claim the full model CLI sweep.

The four recorded commands, all from the review directory, were:

```sh
python3 base/python/tests/test_block_byte_account.py -v
python3 head/python/tests/test_block_byte_account.py -v
python3 cross-base-tests.py
python3 independent-controls.py
```

Python 3.13 on macOS was used. Captured stdout/stderr appear below in full, with only two privacy substitutions: the absolute working-directory prefix becomes `<REVIEW_ROOT>` and the interpreter installation prefix becomes `<PYTHON_PREFIX>`. No assertions, result lines or tracebacks are otherwise omitted or rewritten. Command JSON preserves the corresponding substituted interpreter path, expected and actual exit codes. Replay creates fresh unnormalized raw logs on the reviewer's own machine.

Results: base 3 tests exit0; head 7 tests exit0; head tests on base 7 tests, 3 failures and 1 error, exit1 as expected; additional 17 methods exit0. The base failures establish the regression behavior, not a failing head. Malformed-input behavior is characterized without claiming all errors use a uniform CLI error message.

Other limits: no exhaustive hostile-input parsing, concurrent-store snapshot consistency test, Rust deserialization executable oracle, cryptographic check, full language suites, production store or performance study. Direct JSONL-file inputs remain direct record reads; folder merges enforce their own checks. The pre-existing `find_batch` lookup by batch id alone was not changed. Missing batch files return no batch; missing block files cause an error. Storage PQ-body expansion is a Rust reader feature not added to this Python tool.

## Fresh replay

Save this immutable report as `REPORT.md`. In a new empty directory, run the following extractor, then `python3 replay.py`. Requires Python 3.13 and network access to the public raw GitHub URLs. No account credentials or live node are used. Every fetched source must match the manifest's size and SHA256. Replay writes complete new stdout/stderr under `replay-logs/` and requires the exact four expected test counts and statuses, including the deliberate base failure.

```python
import hashlib,json,pathlib,re
p=pathlib.Path('.')
text=pathlib.Path('REPORT.md').read_text()
for name,body in re.findall(r'<!-- BEGIN FILE ([^\n]+) -->\n```[^\n]*\n(.*?)\n```\n<!-- END FILE -->',text,re.S):
    dest=p/name
    if dest.is_absolute() or '..' in dest.parts:raise ValueError(name)
    dest.parent.mkdir(parents=True,exist_ok=True)
    dest.write_text(body+'\n' if body else '')
for name,expected in json.loads((p/'packet-sha256.json').read_text()).items():
    assert hashlib.sha256((p/name).read_bytes()).hexdigest()==expected,name
```

The public packet's extraction/hash check intentionally covers the full original controls and captured output. The report checksum and independent anonymous-download replay receipt are provided with the delivery, because a file cannot contain its own checksum.

## Embedded files

<!-- BEGIN FILE independent-controls.py -->
```python
"""Independent PR584 controls; upstream block fixture is imported with attribution."""
import argparse,contextlib,copy,importlib.machinery,importlib.util,io,json,pathlib,subprocess,sys,tempfile,unittest
P=pathlib.Path(__file__).resolve().parent
ROOT=P/'head'
def module(name,path):
 loader=importlib.machinery.SourceFileLoader(name,str(path)); spec=importlib.util.spec_from_loader(name,loader); m=importlib.util.module_from_spec(spec);sys.modules[name]=m;loader.exec_module(m);return m
A=module('review_account',ROOT/'scripts/block-byte-account')
F=module('review_fixture',ROOT/'python/tests/test_block_byte_account.py')
C=module('review_reference_cobalt',ROOT/'python/postfiat_rpc/cobalt.py')
def block(h=1):
 b=F.block(1);b['header']['height']=h;return b
def state(p,data,tag=True,ending='\n'):
 p.write_text(json.dumps(data)+('\npftmac1:'+'ab'*48 if tag else '')+ending)
def lines(p,records,envelope=False,ending='\n'):
 p.write_text('\n'.join(json.dumps({'pftmac':'v1','chain':'c'*96,'record':r,'mac':'0'*96} if envelope else r) for r in records)+ending)
class Independent(unittest.TestCase):
 def setUp(self):
  self.tmp=tempfile.TemporaryDirectory();self.p=pathlib.Path(self.tmp.name)
 def tearDown(self): self.tmp.cleanup()
 def test_state_framing_plain_tagged_and_no_final_lf(self):
  p=self.p/'state.json'; data={'blocks':[block()]}
  for tag in [False,True]:
   for ending in ['', '\n']:
    state(p,data,tag,ending);self.assertEqual(A.read_state_json(p),data);self.assertEqual(C.read_node_json(p),data)
 def test_bad_trailers_are_refused(self):
  p=self.p/'state.json'
  for trailer in ['ab'*47,'ab'*49,'AB'*48,'zz'*48,'ab'*48+' ', 'ab'*48+'\n']:
   p.write_text('{}\npftmac1:'+trailer+'\n')
   with self.assertRaises(SystemExit):A.read_state_json(p)
   with self.assertRaises(C.CobaltCliError):C.read_node_json(p)
 def test_internal_marker_does_not_become_valid_json(self):
  p=self.p/'state.json';p.write_text('{}\npftmac1:'+'ab'*48+'\n{}\n')
  with self.assertRaises(SystemExit):A.read_state_json(p)
 def test_jsonl_legacy_wrapped_blank_and_unverified_mac(self):
  p=self.p/'blocks.append.jsonl';b1,b2=block(),block(2)
  p.write_text('\n'+json.dumps(b1)+'\n \t\n'+json.dumps({'pftmac':'v1','chain':'not-verified','record':b2,'mac':'not-verified'})+'\n')
  self.assertEqual(A.read_jsonl_records(p),[b1,b2])
  self.assertEqual(A.load_blocks(self.p),[b1,b2])
  print('BOUNDARY synthetic MAC strings are parsed, not authenticated')
 def test_incomplete_envelope_remains_legacy_and_cannot_load_as_block(self):
  p=self.p/'blocks.append.jsonl';row={'pftmac':'v1','record':block(),'chain':'c'}
  lines(p,[row]);self.assertEqual(A.read_jsonl_records(p),[row])
  with self.assertRaises(KeyError):A.load_blocks(self.p)
 def test_malformed_json_is_not_silently_skipped(self):
  p=self.p/'blocks.append.jsonl';p.write_text(json.dumps(block())+'\n{broken}\n')
  with self.assertRaises(json.JSONDecodeError):A.load_blocks(self.p)
 def test_empty_missing_and_single_record_inputs(self):
  with self.assertRaisesRegex(SystemExit,'no blocks.json'):A.load_blocks(self.p)
  (self.p/'blocks.append.jsonl').write_text('');self.assertEqual(A.load_blocks(self.p),[])
  p=self.p/'one.json';state(p,block(17));self.assertEqual(A.load_blocks(p),[block(17)])
 def test_append_only_start_and_snapshot_duplicate_extension(self):
  p=self.p/'blocks.append.jsonl';lines(p,[block(7),block(8)],True)
  self.assertEqual([x['header']['height'] for x in A.load_blocks(self.p)],[7,8])
  state(self.p/'blocks.json',{'blocks':[block(5),block(6),block(7)]})
  self.assertEqual([x['header']['height'] for x in A.load_blocks(self.p)],[5,6,7,8])
 def test_duplicate_gap_and_backstep_refusals(self):
  state(self.p/'blocks.json',{'blocks':[block(5),block(6)]})
  p=self.p/'blocks.append.jsonl';bad=block(6);bad['receipt_ids']=['different']
  for row,pattern in [(bad,'height 6 conflicts'),(block(8),'height 8 does not extend'),(block(4),'height 4 does not extend')]:
   lines(p,[row],True)
   with self.assertRaisesRegex(SystemExit,pattern):A.load_blocks(self.p)
 def test_json_field_order_does_not_make_a_conflict(self):
  original=block();reordered=dict(reversed(list(original.items())))
  state(self.p/'blocks.json',{'blocks':[original]});lines(self.p/'blocks.append.jsonl',[reordered])
  self.assertEqual(len(A.load_blocks(self.p)),1)
 def test_archive_union_duplicate_conflict_and_kind_key(self):
  one={'batch_kind':'transfer','batch_id':'id','payload_json':'{}'}
  two={**one,'batch_kind':'other'};three={**one,'batch_id':'third'}
  state(self.p/'batch_archive.json',{'batches':[one]});p=self.p/'batch_archive.append.jsonl';lines(p,[one,two,three],True)
  self.assertEqual(A.load_batches(self.p),[one,two,three])
  self.assertEqual(A.find_batch(self.p,'third'),three)
  lines(p,[{**one,'payload_json':'changed'}],True)
  with self.assertRaisesRegex(SystemExit,'conflicts with materialized archive'):A.load_batches(self.p)
 def test_archive_absent_empty_direct_inputs(self):
  self.assertEqual(A.load_batches(self.p),[]);self.assertIsNone(A.find_batch(self.p,'missing'));self.assertIsNone(A.find_batch(self.p/'missing','x'))
  one={'batch_kind':'transfer','batch_id':'one','payload_json':'{}'}
  p=self.p/'archive.json';state(p,{'batches':[one]});self.assertEqual(A.find_batch(p,'one'),one)
  p=self.p/'archive.jsonl';lines(p,[one],True);self.assertEqual(A.find_batch(p,'one'),one)
 def test_cli_old_and_new_heights_and_explicit_archive_folder(self):
  state(self.p/'blocks.json',{'blocks':[block(1),block(2)]});lines(self.p/'blocks.append.jsonl',[block(2),block(3)],True)
  archive=self.p/'archive';archive.mkdir();batch={'batch_kind':'transfer','batch_id':'x'*96,'payload_json':'{"review":true}'}
  state(archive/'batch_archive.json',{'batches':[batch]})
  for h in [1,2,3]:
   output=io.StringIO()
   with contextlib.redirect_stdout(output):rc=A.main([str(self.p),'--height',str(h),'--batch-archive',str(archive),'--json'])
   report=json.loads(output.getvalue());self.assertEqual(rc,0);self.assertEqual(report['height'],h);self.assertEqual(report['transactions']['payload_json_bytes'],15)
   print('CLI height='+str(h)+' payload_json_bytes='+str(report['transactions']['payload_json_bytes']))
  with self.assertRaisesRegex(SystemExit,'no block at height 4'):A.main([str(self.p),'--height','4','--json'])
 def test_downstream_compact_model_uses_merged_latest_block(self):
  state(self.p/'blocks.json',{'blocks':[block(1)]});lines(self.p/'blocks.append.jsonl',[block(2)],True)
  m=module('review_compact_model',ROOT/'scripts/compact-vote-size-model')
  last=m.ACCOUNT.load_blocks(self.p)[-1];self.assertEqual(last['header']['height'],2)
  for fmt in ['today','b','c']:
   result=m.build(last,4,3,'ML-DSA-65',fmt);self.assertEqual(result['header']['height'],2);self.assertEqual(len(result['header']['certificate']['validators']),4)
 def test_nonterminated_jsonl_is_accepted_diagnostic_limit(self):
  lines(self.p/'blocks.append.jsonl',[block(1)],ending='')
  self.assertEqual(len(A.load_blocks(self.p)),1)
  print('LIMIT valid JSON record without final LF accepted; Rust read_jsonl_records_once refuses a partial suffix')
 def test_numeric_json_values_are_not_rust_u64_validation(self):
  state(self.p/'blocks.json',{'blocks':[block(1)]})
  lines(self.p/'blocks.append.jsonl',[block(2.0)])
  self.assertEqual(A.load_blocks(self.p)[-1]['header']['height'],2.0)
  state(self.p/'blocks.json',{'blocks':[block(2**64-1)]});lines(self.p/'blocks.append.jsonl',[block(2**64)])
  self.assertEqual(A.load_blocks(self.p)[-1]['header']['height'],2**64)
  print('LIMIT accepts float height2.0 and 2^64; Rust BlockHeader.height is u64 with checked_add')
 def test_crlf_translation_differs_from_byte_reference(self):
  p=self.p/'state.json';p.write_bytes(b'{}\r\npftmac1:'+b'ab'*48+b'\r\n')
  self.assertEqual(A.read_state_json(p),{})
  with self.assertRaises(C.CobaltCliError):C.read_node_json(p)
  print('LIMIT CRLF state input accepted after text newline translation; byte reference refuses trailer')
if __name__=='__main__':unittest.main(verbosity=2)
```
<!-- END FILE -->

<!-- BEGIN FILE cross-base-tests.py -->
```python
import importlib.machinery,importlib.util,pathlib,sys,unittest
P=pathlib.Path(__file__).resolve().parent
path=P/'head/python/tests/test_block_byte_account.py'
loader=importlib.machinery.SourceFileLoader('cross_tests',str(path));spec=importlib.util.spec_from_loader('cross_tests',loader);m=importlib.util.module_from_spec(spec);loader.exec_module(m)
m.SCRIPT=P/'base/scripts/block-byte-account'
r=unittest.TextTestRunner(verbosity=2).run(unittest.defaultTestLoader.loadTestsFromModule(m));sys.exit(0 if r.wasSuccessful() else 1)
```
<!-- END FILE -->

<!-- BEGIN FILE replay.py -->
```python
"""Replay the public PR584 packet using only pinned public source downloads."""
import concurrent.futures,hashlib,json,pathlib,re,subprocess,sys,urllib.request
P=pathlib.Path(__file__).resolve().parent
rows=json.loads((P/'source-manifest.json').read_text())
def fetch(row):
    if 'sha256' not in row:return None
    path=P/row['variant']/row['path']
    url=row['url']
    assert url.startswith('https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/')
    data=urllib.request.urlopen(url,timeout=45).read()
    assert len(data)==row['bytes'] and hashlib.sha256(data).hexdigest()==row['sha256'],url
    path.parent.mkdir(parents=True,exist_ok=True);path.write_bytes(data)
    return row['variant']+'/'+row['path']
with concurrent.futures.ThreadPoolExecutor(max_workers=6) as pool:
    fetched=[v for v in pool.map(fetch,rows) if v]
print('SOURCE_HASHES_PASS',len(fetched))
checks=[('base-unchanged-tests',['base/python/tests/test_block_byte_account.py','-v'],0,3),
        ('head-unchanged-tests',['head/python/tests/test_block_byte_account.py','-v'],0,7),
        ('head-tests-on-base',['cross-base-tests.py'],1,7),
        ('independent-controls',['independent-controls.py'],0,17)]
out=P/'replay-logs';out.mkdir(exist_ok=True)
results=[]
for name,args,expected,count in checks:
    result=subprocess.run([sys.executable,*args],cwd=P,text=True,capture_output=True,timeout=90)
    (out/(name+'.stdout')).write_text(result.stdout)
    (out/(name+'.stderr')).write_text(result.stderr)
    assert result.returncode==expected,(name,result.returncode,result.stderr)
    assert re.search(r'Ran '+str(count)+r' tests in ',result.stderr),(name,result.stderr)
    if expected:assert 'FAILED (failures=3, errors=1)' in result.stderr
    else:assert '\nOK\n' in result.stderr
    row={'name':name,'command':['python3',*args],'exitCode':result.returncode,'testCount':count}
    results.append(row);print(json.dumps(row))
(out/'results.json').write_text(json.dumps(results,indent=2)+'\n')
print('REPLAY_PASS all four expected results, including the intentional base regression failure')
```
<!-- END FILE -->

<!-- BEGIN FILE run-focused.py -->
```python
import argparse,hashlib,importlib.util,json,os,pathlib,subprocess,sys,time
P=pathlib.Path(__file__).resolve().parent
def run(name,args,expected=0):
 start=time.monotonic();r=subprocess.run(args,cwd=P,text=True,capture_output=True,timeout=90)
 log=P/'logs';log.mkdir(exist_ok=True)
 (log/(name+'.stdout')).write_text(r.stdout);(log/(name+'.stderr')).write_text(r.stderr)
 row={'name':name,'command':args,'exitCode':r.returncode,'expectedExitCode':expected,'seconds':round(time.monotonic()-start,3),'stdoutFile':'logs/'+name+'.stdout','stderrFile':'logs/'+name+'.stderr'}
 (log/(name+'.json')).write_text(json.dumps(row,indent=2)+'\n')
 print(json.dumps(row));print(r.stdout[-1500:]);print(r.stderr[-3500:])
 return r.returncode==expected
if __name__=='__main__':
 ok=True
 for variant in ['base','head']:
  ok=run(variant+'-unchanged-tests',[sys.executable,variant+'/python/tests/test_block_byte_account.py','-v']) and ok
 sys.exit(0 if ok else 1)
```
<!-- END FILE -->

<!-- BEGIN FILE source-manifest.json -->
```json
[
  {
    "variant": "head",
    "path": "AGENTS.md",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/bcde67cee765e1836ee62113ef2098dfa97dce20/AGENTS.md",
    "bytes": 5334,
    "sha256": "65d58de47e6c602593a930f6dc69f5981928b73c826846c60ad3cc5d8bf22931"
  },
  {
    "variant": "head",
    "path": "scripts/block-byte-account",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/bcde67cee765e1836ee62113ef2098dfa97dce20/scripts/block-byte-account",
    "bytes": 17210,
    "sha256": "09cdcb7a2b1d82815cea956596140f2e62a62129f08039298f0c9c6bc112c080"
  },
  {
    "variant": "head",
    "path": "scripts/compact-vote-size-model",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/bcde67cee765e1836ee62113ef2098dfa97dce20/scripts/compact-vote-size-model",
    "bytes": 9219,
    "sha256": "eb8d81000abbee407219df02c75660053c3f80872963b9bdc3b957862efce36f"
  },
  {
    "variant": "head",
    "path": "python/tests/test_block_byte_account.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/bcde67cee765e1836ee62113ef2098dfa97dce20/python/tests/test_block_byte_account.py",
    "bytes": 9474,
    "sha256": "6175c4c0003af1cac396133fbae416e3ed2fefa2d0f1683c377ff089360c512c"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/cobalt.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/bcde67cee765e1836ee62113ef2098dfa97dce20/python/postfiat_rpc/cobalt.py",
    "bytes": 92921,
    "sha256": "f51b6898e90e47302d7976b113d7665ef9d6c3354bf689a100bc2328b8c36ad8"
  },
  {
    "variant": "head",
    "path": "crates/storage/src/lib.rs",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/bcde67cee765e1836ee62113ef2098dfa97dce20/crates/storage/src/lib.rs",
    "bytes": 180684,
    "sha256": "41c076d042af04c74df7c69d28142056e79703c1e4c55f471bf5a54af91e6f31"
  },
  {
    "variant": "head",
    "path": "crates/storage/src/integrity.rs",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/bcde67cee765e1836ee62113ef2098dfa97dce20/crates/storage/src/integrity.rs",
    "bytes": 14403,
    "sha256": "a0534e587da7f5734ead61507b21ddce97d482e1624969adbcfd2d7fdb1aaa00"
  },
  {
    "variant": "head",
    "path": "crates/types/src/core_chain.rs",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/bcde67cee765e1836ee62113ef2098dfa97dce20/crates/types/src/core_chain.rs",
    "bytes": 61515,
    "sha256": "35e9cb66c6ff719ad891da8e01045d6e5c4238aaca152602e5d2e767718a06a1"
  },
  {
    "variant": "base",
    "path": "AGENTS.md",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/044fc97918d8f4e367bbf77842b88c88ecd253ef/AGENTS.md",
    "bytes": 5334,
    "sha256": "65d58de47e6c602593a930f6dc69f5981928b73c826846c60ad3cc5d8bf22931"
  },
  {
    "variant": "base",
    "path": "scripts/block-byte-account",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/044fc97918d8f4e367bbf77842b88c88ecd253ef/scripts/block-byte-account",
    "bytes": 14128,
    "sha256": "6ac479fcbab50c20c3870b67ff352bfd1b6e6d8fcea9daf0ab66cd867c56d35c"
  },
  {
    "variant": "base",
    "path": "scripts/compact-vote-size-model",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/044fc97918d8f4e367bbf77842b88c88ecd253ef/scripts/compact-vote-size-model",
    "bytes": 9219,
    "sha256": "eb8d81000abbee407219df02c75660053c3f80872963b9bdc3b957862efce36f"
  },
  {
    "variant": "base",
    "path": "python/tests/test_block_byte_account.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/044fc97918d8f4e367bbf77842b88c88ecd253ef/python/tests/test_block_byte_account.py",
    "bytes": 6029,
    "sha256": "ffc558af159430f06379f42e0335cedd1ec693090a008d8b905743fdfaedef77"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/cobalt.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/044fc97918d8f4e367bbf77842b88c88ecd253ef/python/postfiat_rpc/cobalt.py",
    "bytes": 92921,
    "sha256": "f51b6898e90e47302d7976b113d7665ef9d6c3354bf689a100bc2328b8c36ad8"
  },
  {
    "variant": "base",
    "path": "crates/storage/src/lib.rs",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/044fc97918d8f4e367bbf77842b88c88ecd253ef/crates/storage/src/lib.rs",
    "bytes": 180684,
    "sha256": "41c076d042af04c74df7c69d28142056e79703c1e4c55f471bf5a54af91e6f31"
  },
  {
    "variant": "base",
    "path": "crates/storage/src/integrity.rs",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/044fc97918d8f4e367bbf77842b88c88ecd253ef/crates/storage/src/integrity.rs",
    "bytes": 14403,
    "sha256": "a0534e587da7f5734ead61507b21ddce97d482e1624969adbcfd2d7fdb1aaa00"
  },
  {
    "variant": "base",
    "path": "crates/types/src/core_chain.rs",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/044fc97918d8f4e367bbf77842b88c88ecd253ef/crates/types/src/core_chain.rs",
    "bytes": 61515,
    "sha256": "35e9cb66c6ff719ad891da8e01045d6e5c4238aaca152602e5d2e767718a06a1"
  },
  {
    "variant": "head",
    "path": "scripts/AGENTS.md",
    "missing": true
  },
  {
    "variant": "head",
    "path": "python/AGENTS.md",
    "missing": true
  },
  {
    "variant": "head",
    "path": "python/tests/AGENTS.md",
    "missing": true
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/__init__.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/bcde67cee765e1836ee62113ef2098dfa97dce20/python/postfiat_rpc/__init__.py",
    "bytes": 5367,
    "sha256": "ce029874b666e0c16f7077a96569d4aed82bee38dae023d6e79fb84fa2609ac9"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/__main__.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/bcde67cee765e1836ee62113ef2098dfa97dce20/python/postfiat_rpc/__main__.py",
    "bytes": 27209,
    "sha256": "7a239f32d0e61e3d0d1911ab48934ebff7fd2c05af99f0254a52096eb2f9dd49"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/address.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/bcde67cee765e1836ee62113ef2098dfa97dce20/python/postfiat_rpc/address.py",
    "bytes": 3948,
    "sha256": "aec1200c7e27b32e236f8ef7fd489a99d3787a0fd77ceb4dfc277da0cf78ef90"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/basis_policy.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/bcde67cee765e1836ee62113ef2098dfa97dce20/python/postfiat_rpc/basis_policy.py",
    "bytes": 4877,
    "sha256": "24c7470c96d6da4d2bc76a1674654613fe0086e044cf4c6e90ebe181d8eca19d"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/client.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/bcde67cee765e1836ee62113ef2098dfa97dce20/python/postfiat_rpc/client.py",
    "bytes": 176056,
    "sha256": "0ee9380e50bed02b81ec44c436bdf889217c2b04177b867dca4bf8778bb0de1d"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/cobalt_ui.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/bcde67cee765e1836ee62113ef2098dfa97dce20/python/postfiat_rpc/cobalt_ui.py",
    "bytes": 37745,
    "sha256": "9f165ec0d73b71069fcd282d9c10a7efa4f04a0c623967466b29bd3580f9fa17"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/cobalt_ui_assets/app.js",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/bcde67cee765e1836ee62113ef2098dfa97dce20/python/postfiat_rpc/cobalt_ui_assets/app.js",
    "bytes": 12164,
    "sha256": "a1936ba1c8dbbef343587a18bb488c35473886f2712691940f6fe1569fdcc249"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/cobalt_ui_assets/fonts/IBMPlexMono-Bold.ttf",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/bcde67cee765e1836ee62113ef2098dfa97dce20/python/postfiat_rpc/cobalt_ui_assets/fonts/IBMPlexMono-Bold.ttf",
    "bytes": 137784,
    "sha256": "ac27abd6450a64dd94467580a02fe6235156d5b92f2926ebbc8e7489df64e0be"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/cobalt_ui_assets/fonts/IBMPlexMono-OFL.txt",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/bcde67cee765e1836ee62113ef2098dfa97dce20/python/postfiat_rpc/cobalt_ui_assets/fonts/IBMPlexMono-OFL.txt",
    "bytes": 4362,
    "sha256": "d741e57d5f865e294df801f96b7b5161a88b211df65887e4358d271c9fc5fb4f"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/cobalt_ui_assets/fonts/IBMPlexMono-Regular.ttf",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/bcde67cee765e1836ee62113ef2098dfa97dce20/python/postfiat_rpc/cobalt_ui_assets/fonts/IBMPlexMono-Regular.ttf",
    "bytes": 135580,
    "sha256": "6a3412f058c7d8dfd9170c41e85ade48e5156ecb89356110ca57a0a27734af46"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/cobalt_ui_assets/fonts/RobotoCondensed-OFL.txt",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/bcde67cee765e1836ee62113ef2098dfa97dce20/python/postfiat_rpc/cobalt_ui_assets/fonts/RobotoCondensed-OFL.txt",
    "bytes": 4392,
    "sha256": "0b3098464626138c0e2b29b95239e9f27ffbe322c6256305852018d8a9587ede"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/cobalt_ui_assets/fonts/RobotoCondensed-Variable.ttf",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/bcde67cee765e1836ee62113ef2098dfa97dce20/python/postfiat_rpc/cobalt_ui_assets/fonts/RobotoCondensed-Variable.ttf",
    "bytes": 371616,
    "sha256": "dace262afcee68a5276f200d8026c57221735c0118ab5fda8c2c0d3dc409a8d0"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/cobalt_ui_assets/index.html",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/bcde67cee765e1836ee62113ef2098dfa97dce20/python/postfiat_rpc/cobalt_ui_assets/index.html",
    "bytes": 8939,
    "sha256": "ab76100f5629c5cdb0dc968b4db27edaa89dcf7136d59a57c20c77be1e63792e"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/cobalt_ui_assets/styles.css",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/bcde67cee765e1836ee62113ef2098dfa97dce20/python/postfiat_rpc/cobalt_ui_assets/styles.css",
    "bytes": 13414,
    "sha256": "70da0ca1b468f1e17e4e4b1459663edc8d1a790baa8c337d1da868e67ac66540"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/compact_votes.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/bcde67cee765e1836ee62113ef2098dfa97dce20/python/postfiat_rpc/compact_votes.py",
    "bytes": 4993,
    "sha256": "6d588c845113406a2d6d65492853aaa3f622aa3727b394ca36859dfdd2106c1b"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/external_lane_watcher.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/bcde67cee765e1836ee62113ef2098dfa97dce20/python/postfiat_rpc/external_lane_watcher.py",
    "bytes": 96210,
    "sha256": "36670dcb8a06ba6d6818fe9623c5f62fb46b61e8716c05ae91971d218551f8f5"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/fastpay_fence_status.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/bcde67cee765e1836ee62113ef2098dfa97dce20/python/postfiat_rpc/fastpay_fence_status.py",
    "bytes": 17869,
    "sha256": "a31e45007c273a34b7886eb2f536e42eeef68f906c97b5bcb7bd190f4388694e"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/genesis_registry.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/bcde67cee765e1836ee62113ef2098dfa97dce20/python/postfiat_rpc/genesis_registry.py",
    "bytes": 33321,
    "sha256": "c1a9ad14b43313a85772e770698be0c88f9d114295e69fe2f0f1982578807182"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/hyperliquid.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/bcde67cee765e1836ee62113ef2098dfa97dce20/python/postfiat_rpc/hyperliquid.py",
    "bytes": 7190,
    "sha256": "567355fa4ebb670f5124572c902425eea7166e10570273180ea1a19fc20358cf"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/institution_reputation.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/bcde67cee765e1836ee62113ef2098dfa97dce20/python/postfiat_rpc/institution_reputation.py",
    "bytes": 4062,
    "sha256": "d087cace51b79ab7ad74d02826eed1f68a5f11b4c93f8162e3de07913fe3d1da"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/latency.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/bcde67cee765e1836ee62113ef2098dfa97dce20/python/postfiat_rpc/latency.py",
    "bytes": 37341,
    "sha256": "810ee218b751b834d5036770f7576a1a3bbcd5a8b7f52fb7733456ff0f1b3761"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/message_protocol.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/bcde67cee765e1836ee62113ef2098dfa97dce20/python/postfiat_rpc/message_protocol.py",
    "bytes": 93338,
    "sha256": "5353e261ea970b55aa8be5c5db90e7bb4bb807068149b5685ee6cca586d887b0"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/navcoin.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/bcde67cee765e1836ee62113ef2098dfa97dce20/python/postfiat_rpc/navcoin.py",
    "bytes": 12599,
    "sha256": "743a58698416d8d01b3362dbccea3aacc70d25e0af3c110a16956945af7302cb"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/operation_schemas.json",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/bcde67cee765e1836ee62113ef2098dfa97dce20/python/postfiat_rpc/operation_schemas.json",
    "bytes": 31279,
    "sha256": "81ad0305c471421382f2aaf9b62c355b30c2ebe8ce0cf9995606ada7f82d94ec"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/persistent_client.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/bcde67cee765e1836ee62113ef2098dfa97dce20/python/postfiat_rpc/persistent_client.py",
    "bytes": 4884,
    "sha256": "0ccde36595be8dffbe8b9e17a8ae3437aa2eac32b9393526fc26752424a8d041"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/pft_token.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/bcde67cee765e1836ee62113ef2098dfa97dce20/python/postfiat_rpc/pft_token.py",
    "bytes": 12905,
    "sha256": "bd7205ca95ee84c08a17a94fb17416929ed51864dce05cd40fac5819f328cf8e"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/pft_token_ui.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/bcde67cee765e1836ee62113ef2098dfa97dce20/python/postfiat_rpc/pft_token_ui.py",
    "bytes": 5580,
    "sha256": "4fad920b9bd9d766b2b98114af10e5dd0b9f73a999ff14d00b6ad0546e0f54f7"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/pft_token_ui_assets/app.js",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/bcde67cee765e1836ee62113ef2098dfa97dce20/python/postfiat_rpc/pft_token_ui_assets/app.js",
    "bytes": 2875,
    "sha256": "14c79a05c5e26081dce58830403608837baf5bca39899da82b005e3fe9450e0b"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/pft_token_ui_assets/index.html",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/bcde67cee765e1836ee62113ef2098dfa97dce20/python/postfiat_rpc/pft_token_ui_assets/index.html",
    "bytes": 1521,
    "sha256": "b328d9eab4d9adb917adaf11292b8a1bc660a8134c34b26661ca8bada5db3a17"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/pft_token_ui_assets/styles.css",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/bcde67cee765e1836ee62113ef2098dfa97dce20/python/postfiat_rpc/pft_token_ui_assets/styles.css",
    "bytes": 2511,
    "sha256": "c0806279b6b840d211640299f58e5d551b67ea4f24e034340e3e2a61ebf3a350"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/pftl_transfer.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/bcde67cee765e1836ee62113ef2098dfa97dce20/python/postfiat_rpc/pftl_transfer.py",
    "bytes": 19918,
    "sha256": "587898e4f777c2311f84c899f3edc3e4a3ceb728deb3274ad2fb08ee503bdf55"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/placement_preflight.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/bcde67cee765e1836ee62113ef2098dfa97dce20/python/postfiat_rpc/placement_preflight.py",
    "bytes": 20535,
    "sha256": "13458da1e719edbfe1ae8db922090131885cdc36f42e0cc3a4901a103c608143"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/pq_browser.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/bcde67cee765e1836ee62113ef2098dfa97dce20/python/postfiat_rpc/pq_browser.py",
    "bytes": 31937,
    "sha256": "27ae7d464cf63e05135885ceb0f0ed3a45d5110ca76778580962a9ad437d8b53"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/pq_wallet.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/bcde67cee765e1836ee62113ef2098dfa97dce20/python/postfiat_rpc/pq_wallet.py",
    "bytes": 14613,
    "sha256": "76de3960af01cf101fc9a3fb05ad3261d16285da1a22742d6383cb92cdca3026"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/private_path_ui.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/bcde67cee765e1836ee62113ef2098dfa97dce20/python/postfiat_rpc/private_path_ui.py",
    "bytes": 14607,
    "sha256": "c338c1b1d5a5d5039e5944773c2706d112bd39442e6ef4d236f2061dbb84f7b3"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/private_path_ui_assets/app.js",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/bcde67cee765e1836ee62113ef2098dfa97dce20/python/postfiat_rpc/private_path_ui_assets/app.js",
    "bytes": 3007,
    "sha256": "7bd07457735e5c7e1b898874cc8d5346cbf8d0596aba9c29b079a7175fe3327b"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/private_path_ui_assets/index.html",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/bcde67cee765e1836ee62113ef2098dfa97dce20/python/postfiat_rpc/private_path_ui_assets/index.html",
    "bytes": 1318,
    "sha256": "60bd96357a619f8112e639234ee0904890125e407c3a2bd36c9a722c90b8bb47"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/private_path_ui_assets/styles.css",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/bcde67cee765e1836ee62113ef2098dfa97dce20/python/postfiat_rpc/private_path_ui_assets/styles.css",
    "bytes": 3365,
    "sha256": "cd91af932b3e005957845582233830beec7cbef1fa403b115072ac218d98a316"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/proto/postfiat/governance/v1/packet.proto",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/bcde67cee765e1836ee62113ef2098dfa97dce20/python/postfiat_rpc/proto/postfiat/governance/v1/packet.proto",
    "bytes": 13200,
    "sha256": "c47bfb87aef3a442e8c07e05a9d57320c49e4e6a5f6060faef09d7caccd377ed"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/proto/postfiat/message/v1/message.proto",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/bcde67cee765e1836ee62113ef2098dfa97dce20/python/postfiat_rpc/proto/postfiat/message/v1/message.proto",
    "bytes": 17327,
    "sha256": "db30ad9e7885b40b2a8ad7c635e7309ca7b3382e2cd94de6caff113897fa7a36"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/proto/postfiat/nft/v1/metadata.proto",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/bcde67cee765e1836ee62113ef2098dfa97dce20/python/postfiat_rpc/proto/postfiat/nft/v1/metadata.proto",
    "bytes": 8174,
    "sha256": "9fe0c3cc6eb43bcdc3dfac6dca3886127053a1e2d6c5aa7b81579be08f876990"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/rpc_probe.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/bcde67cee765e1836ee62113ef2098dfa97dce20/python/postfiat_rpc/rpc_probe.py",
    "bytes": 7315,
    "sha256": "b1d51745b8e0f5e63d0f48e32512e189f8251f95fd3627f8355e3d7ac9f2f9bf"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/solana.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/bcde67cee765e1836ee62113ef2098dfa97dce20/python/postfiat_rpc/solana.py",
    "bytes": 5291,
    "sha256": "1b06b3484f000f9cc5152ef4f846d4dba9e663b41e3c464e646b7c6e78fa127a"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/storage_scaling.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/bcde67cee765e1836ee62113ef2098dfa97dce20/python/postfiat_rpc/storage_scaling.py",
    "bytes": 196866,
    "sha256": "a9618872a8c250c31ff1a3e24bdbcabd4eb1bcf0c9efd4439f18672cb2f39a62"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/tasknode_unl.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/bcde67cee765e1836ee62113ef2098dfa97dce20/python/postfiat_rpc/tasknode_unl.py",
    "bytes": 19809,
    "sha256": "ba92eccd04bfd20e051183e0c72a6148071a0b519c626048a2607f76ec4b7526"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/tasknode_unl_accountability.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/bcde67cee765e1836ee62113ef2098dfa97dce20/python/postfiat_rpc/tasknode_unl_accountability.py",
    "bytes": 17377,
    "sha256": "ae2e7f25ff01458ab69ab64db79cc8322f9ecf8ef52ef94d38db86bb47d16863"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/tasknode_unl_binding.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/bcde67cee765e1836ee62113ef2098dfa97dce20/python/postfiat_rpc/tasknode_unl_binding.py",
    "bytes": 58680,
    "sha256": "d65740b776138b39a0c3953df3482b391fdecad615f18915f8a42646f7e76457"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/tasknode_unl_churn.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/bcde67cee765e1836ee62113ef2098dfa97dce20/python/postfiat_rpc/tasknode_unl_churn.py",
    "bytes": 31454,
    "sha256": "1b5d1546eb8e531ac9b0d44da5643e002d9ffb69fea24927ae365aa65e138e36"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/tasknode_unl_edges.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/bcde67cee765e1836ee62113ef2098dfa97dce20/python/postfiat_rpc/tasknode_unl_edges.py",
    "bytes": 41230,
    "sha256": "7419edf3e5ba4b548bcc27ebae525e60f053bf1c1e8159f33475abd063b84c30"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/tasknode_unl_policy.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/bcde67cee765e1836ee62113ef2098dfa97dce20/python/postfiat_rpc/tasknode_unl_policy.py",
    "bytes": 78594,
    "sha256": "f3d3992a58c86f2ef60d32c185971befdb79afa86c0da5a6e52aa900f0a87481"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/tasknode_unl_schema.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/bcde67cee765e1836ee62113ef2098dfa97dce20/python/postfiat_rpc/tasknode_unl_schema.py",
    "bytes": 9591,
    "sha256": "d73523d50cb0aebebae72faa2ecaa884b24fdece179c712ac37c521b6df11d24"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/tasknode_unl_trust_graph.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/bcde67cee765e1836ee62113ef2098dfa97dce20/python/postfiat_rpc/tasknode_unl_trust_graph.py",
    "bytes": 24777,
    "sha256": "4566ce406fd2764a5921805f6407ffbe65113bf736f5e86482b6b78fd2aace1d"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/tasknode_unl_v2.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/bcde67cee765e1836ee62113ef2098dfa97dce20/python/postfiat_rpc/tasknode_unl_v2.py",
    "bytes": 26495,
    "sha256": "d00280258db66745dc7e022a5d800d3d6bb60a3bb111b5b3f18b55afd088934b"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/tasknode_unl_v2_evidence.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/bcde67cee765e1836ee62113ef2098dfa97dce20/python/postfiat_rpc/tasknode_unl_v2_evidence.py",
    "bytes": 55816,
    "sha256": "b4208029e80d05a8e5bd4200fa7516c2633faa0954ba06c29a21d42fae514aa1"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/tasknode_unl_v2_policy.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/bcde67cee765e1836ee62113ef2098dfa97dce20/python/postfiat_rpc/tasknode_unl_v2_policy.py",
    "bytes": 54355,
    "sha256": "7b3332e34bdc87826c87dc73bed4a9406a8a9df99cfeac24a3b5aa4f9c89c999"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/tasknode_unl_v2_schema.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/bcde67cee765e1836ee62113ef2098dfa97dce20/python/postfiat_rpc/tasknode_unl_v2_schema.py",
    "bytes": 8906,
    "sha256": "6a058048012b166fca6f4dbe57defbe64bab8b0eee1087aa2312080228617ae4"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/tasknode_unl_work_digest.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/bcde67cee765e1836ee62113ef2098dfa97dce20/python/postfiat_rpc/tasknode_unl_work_digest.py",
    "bytes": 39331,
    "sha256": "f98d0f44b1e9b7c378b621e66147055e4dbcbeeb92b59603f103ee605defed30"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/testnet_path.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/bcde67cee765e1836ee62113ef2098dfa97dce20/python/postfiat_rpc/testnet_path.py",
    "bytes": 18431,
    "sha256": "953b20524c608cb0dc14d3c8c40716306d4ec85fa78f5b2ccc97170369d9414d"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/transaction_matrix.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/bcde67cee765e1836ee62113ef2098dfa97dce20/python/postfiat_rpc/transaction_matrix.py",
    "bytes": 21643,
    "sha256": "4e2230a900ae887f145da38988421835db6781db0398743fc67c4d5f6f89dd41"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/transparent_swap_latency.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/bcde67cee765e1836ee62113ef2098dfa97dce20/python/postfiat_rpc/transparent_swap_latency.py",
    "bytes": 27445,
    "sha256": "45440a5736d4cf89b3972e9026020ac1a0813678bd6e2e8678d91d6f20de7815"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/validator_entry_profile.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/bcde67cee765e1836ee62113ef2098dfa97dce20/python/postfiat_rpc/validator_entry_profile.py",
    "bytes": 10278,
    "sha256": "18191847385dc2f52b9479e9a6e822b43e4866b6570704e8239b47f594bcff00"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/vote_reliability.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/bcde67cee765e1836ee62113ef2098dfa97dce20/python/postfiat_rpc/vote_reliability.py",
    "bytes": 15178,
    "sha256": "1a6afe36705ea222b23b2ca2707c8c2efafec92a3c9653131781b916e09de7fb"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/wallet.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/bcde67cee765e1836ee62113ef2098dfa97dce20/python/postfiat_rpc/wallet.py",
    "bytes": 212667,
    "sha256": "08b8d70c5c3f480ad57c87bb318615a51d15ef053ccf95eb6dc72ca362dc3e4a"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/wan_preflight.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/bcde67cee765e1836ee62113ef2098dfa97dce20/python/postfiat_rpc/wan_preflight.py",
    "bytes": 15296,
    "sha256": "b0da33a28a0f89cef5a87bc211a49150062665b05b9703bf51d35c82c85c43d9"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/yolo_target.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/bcde67cee765e1836ee62113ef2098dfa97dce20/python/postfiat_rpc/yolo_target.py",
    "bytes": 9444,
    "sha256": "7df1131a694a32b50477b2dab418d64f534cf9f18aadd558e71c1bc6ffe0d61b"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/z3_composition.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/bcde67cee765e1836ee62113ef2098dfa97dce20/python/postfiat_rpc/z3_composition.py",
    "bytes": 32244,
    "sha256": "053d5e057d36a3c4031b81cbac0d2823dd17312177ef56fbc78cd37b0a6a86a0"
  },
  {
    "variant": "head",
    "path": "python/postfiat_rpc/z3_cycle.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/bcde67cee765e1836ee62113ef2098dfa97dce20/python/postfiat_rpc/z3_cycle.py",
    "bytes": 36901,
    "sha256": "63bb0c3845afaf349fa8c07d4934b2c148bc7ffc044c18519b5b517d5d6ad1ce"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/__init__.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/044fc97918d8f4e367bbf77842b88c88ecd253ef/python/postfiat_rpc/__init__.py",
    "bytes": 5367,
    "sha256": "ce029874b666e0c16f7077a96569d4aed82bee38dae023d6e79fb84fa2609ac9"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/__main__.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/044fc97918d8f4e367bbf77842b88c88ecd253ef/python/postfiat_rpc/__main__.py",
    "bytes": 27209,
    "sha256": "7a239f32d0e61e3d0d1911ab48934ebff7fd2c05af99f0254a52096eb2f9dd49"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/address.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/044fc97918d8f4e367bbf77842b88c88ecd253ef/python/postfiat_rpc/address.py",
    "bytes": 3948,
    "sha256": "aec1200c7e27b32e236f8ef7fd489a99d3787a0fd77ceb4dfc277da0cf78ef90"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/basis_policy.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/044fc97918d8f4e367bbf77842b88c88ecd253ef/python/postfiat_rpc/basis_policy.py",
    "bytes": 4877,
    "sha256": "24c7470c96d6da4d2bc76a1674654613fe0086e044cf4c6e90ebe181d8eca19d"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/client.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/044fc97918d8f4e367bbf77842b88c88ecd253ef/python/postfiat_rpc/client.py",
    "bytes": 176056,
    "sha256": "0ee9380e50bed02b81ec44c436bdf889217c2b04177b867dca4bf8778bb0de1d"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/cobalt_ui.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/044fc97918d8f4e367bbf77842b88c88ecd253ef/python/postfiat_rpc/cobalt_ui.py",
    "bytes": 37745,
    "sha256": "9f165ec0d73b71069fcd282d9c10a7efa4f04a0c623967466b29bd3580f9fa17"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/cobalt_ui_assets/app.js",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/044fc97918d8f4e367bbf77842b88c88ecd253ef/python/postfiat_rpc/cobalt_ui_assets/app.js",
    "bytes": 12164,
    "sha256": "a1936ba1c8dbbef343587a18bb488c35473886f2712691940f6fe1569fdcc249"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/cobalt_ui_assets/fonts/IBMPlexMono-Bold.ttf",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/044fc97918d8f4e367bbf77842b88c88ecd253ef/python/postfiat_rpc/cobalt_ui_assets/fonts/IBMPlexMono-Bold.ttf",
    "bytes": 137784,
    "sha256": "ac27abd6450a64dd94467580a02fe6235156d5b92f2926ebbc8e7489df64e0be"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/cobalt_ui_assets/fonts/IBMPlexMono-OFL.txt",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/044fc97918d8f4e367bbf77842b88c88ecd253ef/python/postfiat_rpc/cobalt_ui_assets/fonts/IBMPlexMono-OFL.txt",
    "bytes": 4362,
    "sha256": "d741e57d5f865e294df801f96b7b5161a88b211df65887e4358d271c9fc5fb4f"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/cobalt_ui_assets/fonts/IBMPlexMono-Regular.ttf",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/044fc97918d8f4e367bbf77842b88c88ecd253ef/python/postfiat_rpc/cobalt_ui_assets/fonts/IBMPlexMono-Regular.ttf",
    "bytes": 135580,
    "sha256": "6a3412f058c7d8dfd9170c41e85ade48e5156ecb89356110ca57a0a27734af46"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/cobalt_ui_assets/fonts/RobotoCondensed-OFL.txt",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/044fc97918d8f4e367bbf77842b88c88ecd253ef/python/postfiat_rpc/cobalt_ui_assets/fonts/RobotoCondensed-OFL.txt",
    "bytes": 4392,
    "sha256": "0b3098464626138c0e2b29b95239e9f27ffbe322c6256305852018d8a9587ede"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/cobalt_ui_assets/fonts/RobotoCondensed-Variable.ttf",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/044fc97918d8f4e367bbf77842b88c88ecd253ef/python/postfiat_rpc/cobalt_ui_assets/fonts/RobotoCondensed-Variable.ttf",
    "bytes": 371616,
    "sha256": "dace262afcee68a5276f200d8026c57221735c0118ab5fda8c2c0d3dc409a8d0"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/cobalt_ui_assets/index.html",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/044fc97918d8f4e367bbf77842b88c88ecd253ef/python/postfiat_rpc/cobalt_ui_assets/index.html",
    "bytes": 8939,
    "sha256": "ab76100f5629c5cdb0dc968b4db27edaa89dcf7136d59a57c20c77be1e63792e"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/cobalt_ui_assets/styles.css",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/044fc97918d8f4e367bbf77842b88c88ecd253ef/python/postfiat_rpc/cobalt_ui_assets/styles.css",
    "bytes": 13414,
    "sha256": "70da0ca1b468f1e17e4e4b1459663edc8d1a790baa8c337d1da868e67ac66540"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/compact_votes.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/044fc97918d8f4e367bbf77842b88c88ecd253ef/python/postfiat_rpc/compact_votes.py",
    "bytes": 4993,
    "sha256": "6d588c845113406a2d6d65492853aaa3f622aa3727b394ca36859dfdd2106c1b"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/external_lane_watcher.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/044fc97918d8f4e367bbf77842b88c88ecd253ef/python/postfiat_rpc/external_lane_watcher.py",
    "bytes": 96210,
    "sha256": "36670dcb8a06ba6d6818fe9623c5f62fb46b61e8716c05ae91971d218551f8f5"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/fastpay_fence_status.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/044fc97918d8f4e367bbf77842b88c88ecd253ef/python/postfiat_rpc/fastpay_fence_status.py",
    "bytes": 17869,
    "sha256": "a31e45007c273a34b7886eb2f536e42eeef68f906c97b5bcb7bd190f4388694e"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/genesis_registry.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/044fc97918d8f4e367bbf77842b88c88ecd253ef/python/postfiat_rpc/genesis_registry.py",
    "bytes": 33321,
    "sha256": "c1a9ad14b43313a85772e770698be0c88f9d114295e69fe2f0f1982578807182"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/hyperliquid.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/044fc97918d8f4e367bbf77842b88c88ecd253ef/python/postfiat_rpc/hyperliquid.py",
    "bytes": 7190,
    "sha256": "567355fa4ebb670f5124572c902425eea7166e10570273180ea1a19fc20358cf"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/institution_reputation.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/044fc97918d8f4e367bbf77842b88c88ecd253ef/python/postfiat_rpc/institution_reputation.py",
    "bytes": 4062,
    "sha256": "d087cace51b79ab7ad74d02826eed1f68a5f11b4c93f8162e3de07913fe3d1da"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/latency.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/044fc97918d8f4e367bbf77842b88c88ecd253ef/python/postfiat_rpc/latency.py",
    "bytes": 37341,
    "sha256": "810ee218b751b834d5036770f7576a1a3bbcd5a8b7f52fb7733456ff0f1b3761"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/message_protocol.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/044fc97918d8f4e367bbf77842b88c88ecd253ef/python/postfiat_rpc/message_protocol.py",
    "bytes": 93338,
    "sha256": "5353e261ea970b55aa8be5c5db90e7bb4bb807068149b5685ee6cca586d887b0"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/navcoin.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/044fc97918d8f4e367bbf77842b88c88ecd253ef/python/postfiat_rpc/navcoin.py",
    "bytes": 12599,
    "sha256": "743a58698416d8d01b3362dbccea3aacc70d25e0af3c110a16956945af7302cb"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/operation_schemas.json",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/044fc97918d8f4e367bbf77842b88c88ecd253ef/python/postfiat_rpc/operation_schemas.json",
    "bytes": 31279,
    "sha256": "81ad0305c471421382f2aaf9b62c355b30c2ebe8ce0cf9995606ada7f82d94ec"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/persistent_client.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/044fc97918d8f4e367bbf77842b88c88ecd253ef/python/postfiat_rpc/persistent_client.py",
    "bytes": 4884,
    "sha256": "0ccde36595be8dffbe8b9e17a8ae3437aa2eac32b9393526fc26752424a8d041"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/pft_token.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/044fc97918d8f4e367bbf77842b88c88ecd253ef/python/postfiat_rpc/pft_token.py",
    "bytes": 12905,
    "sha256": "bd7205ca95ee84c08a17a94fb17416929ed51864dce05cd40fac5819f328cf8e"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/pft_token_ui.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/044fc97918d8f4e367bbf77842b88c88ecd253ef/python/postfiat_rpc/pft_token_ui.py",
    "bytes": 5580,
    "sha256": "4fad920b9bd9d766b2b98114af10e5dd0b9f73a999ff14d00b6ad0546e0f54f7"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/pft_token_ui_assets/app.js",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/044fc97918d8f4e367bbf77842b88c88ecd253ef/python/postfiat_rpc/pft_token_ui_assets/app.js",
    "bytes": 2875,
    "sha256": "14c79a05c5e26081dce58830403608837baf5bca39899da82b005e3fe9450e0b"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/pft_token_ui_assets/index.html",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/044fc97918d8f4e367bbf77842b88c88ecd253ef/python/postfiat_rpc/pft_token_ui_assets/index.html",
    "bytes": 1521,
    "sha256": "b328d9eab4d9adb917adaf11292b8a1bc660a8134c34b26661ca8bada5db3a17"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/pft_token_ui_assets/styles.css",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/044fc97918d8f4e367bbf77842b88c88ecd253ef/python/postfiat_rpc/pft_token_ui_assets/styles.css",
    "bytes": 2511,
    "sha256": "c0806279b6b840d211640299f58e5d551b67ea4f24e034340e3e2a61ebf3a350"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/pftl_transfer.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/044fc97918d8f4e367bbf77842b88c88ecd253ef/python/postfiat_rpc/pftl_transfer.py",
    "bytes": 19918,
    "sha256": "587898e4f777c2311f84c899f3edc3e4a3ceb728deb3274ad2fb08ee503bdf55"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/placement_preflight.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/044fc97918d8f4e367bbf77842b88c88ecd253ef/python/postfiat_rpc/placement_preflight.py",
    "bytes": 20535,
    "sha256": "13458da1e719edbfe1ae8db922090131885cdc36f42e0cc3a4901a103c608143"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/pq_browser.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/044fc97918d8f4e367bbf77842b88c88ecd253ef/python/postfiat_rpc/pq_browser.py",
    "bytes": 31937,
    "sha256": "27ae7d464cf63e05135885ceb0f0ed3a45d5110ca76778580962a9ad437d8b53"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/pq_wallet.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/044fc97918d8f4e367bbf77842b88c88ecd253ef/python/postfiat_rpc/pq_wallet.py",
    "bytes": 14613,
    "sha256": "76de3960af01cf101fc9a3fb05ad3261d16285da1a22742d6383cb92cdca3026"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/private_path_ui.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/044fc97918d8f4e367bbf77842b88c88ecd253ef/python/postfiat_rpc/private_path_ui.py",
    "bytes": 14607,
    "sha256": "c338c1b1d5a5d5039e5944773c2706d112bd39442e6ef4d236f2061dbb84f7b3"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/private_path_ui_assets/app.js",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/044fc97918d8f4e367bbf77842b88c88ecd253ef/python/postfiat_rpc/private_path_ui_assets/app.js",
    "bytes": 3007,
    "sha256": "7bd07457735e5c7e1b898874cc8d5346cbf8d0596aba9c29b079a7175fe3327b"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/private_path_ui_assets/index.html",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/044fc97918d8f4e367bbf77842b88c88ecd253ef/python/postfiat_rpc/private_path_ui_assets/index.html",
    "bytes": 1318,
    "sha256": "60bd96357a619f8112e639234ee0904890125e407c3a2bd36c9a722c90b8bb47"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/private_path_ui_assets/styles.css",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/044fc97918d8f4e367bbf77842b88c88ecd253ef/python/postfiat_rpc/private_path_ui_assets/styles.css",
    "bytes": 3365,
    "sha256": "cd91af932b3e005957845582233830beec7cbef1fa403b115072ac218d98a316"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/proto/postfiat/governance/v1/packet.proto",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/044fc97918d8f4e367bbf77842b88c88ecd253ef/python/postfiat_rpc/proto/postfiat/governance/v1/packet.proto",
    "bytes": 13200,
    "sha256": "c47bfb87aef3a442e8c07e05a9d57320c49e4e6a5f6060faef09d7caccd377ed"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/proto/postfiat/message/v1/message.proto",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/044fc97918d8f4e367bbf77842b88c88ecd253ef/python/postfiat_rpc/proto/postfiat/message/v1/message.proto",
    "bytes": 17327,
    "sha256": "db30ad9e7885b40b2a8ad7c635e7309ca7b3382e2cd94de6caff113897fa7a36"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/proto/postfiat/nft/v1/metadata.proto",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/044fc97918d8f4e367bbf77842b88c88ecd253ef/python/postfiat_rpc/proto/postfiat/nft/v1/metadata.proto",
    "bytes": 8174,
    "sha256": "9fe0c3cc6eb43bcdc3dfac6dca3886127053a1e2d6c5aa7b81579be08f876990"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/rpc_probe.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/044fc97918d8f4e367bbf77842b88c88ecd253ef/python/postfiat_rpc/rpc_probe.py",
    "bytes": 7315,
    "sha256": "b1d51745b8e0f5e63d0f48e32512e189f8251f95fd3627f8355e3d7ac9f2f9bf"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/solana.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/044fc97918d8f4e367bbf77842b88c88ecd253ef/python/postfiat_rpc/solana.py",
    "bytes": 5291,
    "sha256": "1b06b3484f000f9cc5152ef4f846d4dba9e663b41e3c464e646b7c6e78fa127a"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/storage_scaling.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/044fc97918d8f4e367bbf77842b88c88ecd253ef/python/postfiat_rpc/storage_scaling.py",
    "bytes": 196866,
    "sha256": "a9618872a8c250c31ff1a3e24bdbcabd4eb1bcf0c9efd4439f18672cb2f39a62"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/tasknode_unl.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/044fc97918d8f4e367bbf77842b88c88ecd253ef/python/postfiat_rpc/tasknode_unl.py",
    "bytes": 19809,
    "sha256": "ba92eccd04bfd20e051183e0c72a6148071a0b519c626048a2607f76ec4b7526"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/tasknode_unl_accountability.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/044fc97918d8f4e367bbf77842b88c88ecd253ef/python/postfiat_rpc/tasknode_unl_accountability.py",
    "bytes": 17377,
    "sha256": "ae2e7f25ff01458ab69ab64db79cc8322f9ecf8ef52ef94d38db86bb47d16863"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/tasknode_unl_binding.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/044fc97918d8f4e367bbf77842b88c88ecd253ef/python/postfiat_rpc/tasknode_unl_binding.py",
    "bytes": 58680,
    "sha256": "d65740b776138b39a0c3953df3482b391fdecad615f18915f8a42646f7e76457"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/tasknode_unl_churn.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/044fc97918d8f4e367bbf77842b88c88ecd253ef/python/postfiat_rpc/tasknode_unl_churn.py",
    "bytes": 31454,
    "sha256": "1b5d1546eb8e531ac9b0d44da5643e002d9ffb69fea24927ae365aa65e138e36"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/tasknode_unl_edges.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/044fc97918d8f4e367bbf77842b88c88ecd253ef/python/postfiat_rpc/tasknode_unl_edges.py",
    "bytes": 41230,
    "sha256": "7419edf3e5ba4b548bcc27ebae525e60f053bf1c1e8159f33475abd063b84c30"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/tasknode_unl_policy.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/044fc97918d8f4e367bbf77842b88c88ecd253ef/python/postfiat_rpc/tasknode_unl_policy.py",
    "bytes": 78594,
    "sha256": "f3d3992a58c86f2ef60d32c185971befdb79afa86c0da5a6e52aa900f0a87481"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/tasknode_unl_schema.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/044fc97918d8f4e367bbf77842b88c88ecd253ef/python/postfiat_rpc/tasknode_unl_schema.py",
    "bytes": 9591,
    "sha256": "d73523d50cb0aebebae72faa2ecaa884b24fdece179c712ac37c521b6df11d24"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/tasknode_unl_trust_graph.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/044fc97918d8f4e367bbf77842b88c88ecd253ef/python/postfiat_rpc/tasknode_unl_trust_graph.py",
    "bytes": 24777,
    "sha256": "4566ce406fd2764a5921805f6407ffbe65113bf736f5e86482b6b78fd2aace1d"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/tasknode_unl_v2.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/044fc97918d8f4e367bbf77842b88c88ecd253ef/python/postfiat_rpc/tasknode_unl_v2.py",
    "bytes": 26495,
    "sha256": "d00280258db66745dc7e022a5d800d3d6bb60a3bb111b5b3f18b55afd088934b"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/tasknode_unl_v2_evidence.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/044fc97918d8f4e367bbf77842b88c88ecd253ef/python/postfiat_rpc/tasknode_unl_v2_evidence.py",
    "bytes": 55816,
    "sha256": "b4208029e80d05a8e5bd4200fa7516c2633faa0954ba06c29a21d42fae514aa1"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/tasknode_unl_v2_policy.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/044fc97918d8f4e367bbf77842b88c88ecd253ef/python/postfiat_rpc/tasknode_unl_v2_policy.py",
    "bytes": 54355,
    "sha256": "7b3332e34bdc87826c87dc73bed4a9406a8a9df99cfeac24a3b5aa4f9c89c999"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/tasknode_unl_v2_schema.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/044fc97918d8f4e367bbf77842b88c88ecd253ef/python/postfiat_rpc/tasknode_unl_v2_schema.py",
    "bytes": 8906,
    "sha256": "6a058048012b166fca6f4dbe57defbe64bab8b0eee1087aa2312080228617ae4"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/tasknode_unl_work_digest.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/044fc97918d8f4e367bbf77842b88c88ecd253ef/python/postfiat_rpc/tasknode_unl_work_digest.py",
    "bytes": 39331,
    "sha256": "f98d0f44b1e9b7c378b621e66147055e4dbcbeeb92b59603f103ee605defed30"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/testnet_path.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/044fc97918d8f4e367bbf77842b88c88ecd253ef/python/postfiat_rpc/testnet_path.py",
    "bytes": 18431,
    "sha256": "953b20524c608cb0dc14d3c8c40716306d4ec85fa78f5b2ccc97170369d9414d"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/transaction_matrix.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/044fc97918d8f4e367bbf77842b88c88ecd253ef/python/postfiat_rpc/transaction_matrix.py",
    "bytes": 21643,
    "sha256": "4e2230a900ae887f145da38988421835db6781db0398743fc67c4d5f6f89dd41"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/transparent_swap_latency.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/044fc97918d8f4e367bbf77842b88c88ecd253ef/python/postfiat_rpc/transparent_swap_latency.py",
    "bytes": 27445,
    "sha256": "45440a5736d4cf89b3972e9026020ac1a0813678bd6e2e8678d91d6f20de7815"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/validator_entry_profile.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/044fc97918d8f4e367bbf77842b88c88ecd253ef/python/postfiat_rpc/validator_entry_profile.py",
    "bytes": 10278,
    "sha256": "18191847385dc2f52b9479e9a6e822b43e4866b6570704e8239b47f594bcff00"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/vote_reliability.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/044fc97918d8f4e367bbf77842b88c88ecd253ef/python/postfiat_rpc/vote_reliability.py",
    "bytes": 15178,
    "sha256": "1a6afe36705ea222b23b2ca2707c8c2efafec92a3c9653131781b916e09de7fb"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/wallet.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/044fc97918d8f4e367bbf77842b88c88ecd253ef/python/postfiat_rpc/wallet.py",
    "bytes": 212667,
    "sha256": "08b8d70c5c3f480ad57c87bb318615a51d15ef053ccf95eb6dc72ca362dc3e4a"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/wan_preflight.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/044fc97918d8f4e367bbf77842b88c88ecd253ef/python/postfiat_rpc/wan_preflight.py",
    "bytes": 15296,
    "sha256": "b0da33a28a0f89cef5a87bc211a49150062665b05b9703bf51d35c82c85c43d9"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/yolo_target.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/044fc97918d8f4e367bbf77842b88c88ecd253ef/python/postfiat_rpc/yolo_target.py",
    "bytes": 9444,
    "sha256": "7df1131a694a32b50477b2dab418d64f534cf9f18aadd558e71c1bc6ffe0d61b"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/z3_composition.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/044fc97918d8f4e367bbf77842b88c88ecd253ef/python/postfiat_rpc/z3_composition.py",
    "bytes": 32244,
    "sha256": "053d5e057d36a3c4031b81cbac0d2823dd17312177ef56fbc78cd37b0a6a86a0"
  },
  {
    "variant": "base",
    "path": "python/postfiat_rpc/z3_cycle.py",
    "url": "https://raw.githubusercontent.com/postfiatorg/postfiatl1v2/044fc97918d8f4e367bbf77842b88c88ecd253ef/python/postfiat_rpc/z3_cycle.py",
    "bytes": 36901,
    "sha256": "63bb0c3845afaf349fa8c07d4934b2c148bc7ffc044c18519b5b517d5d6ad1ce"
  }
]
```
<!-- END FILE -->

<!-- BEGIN FILE logs/base-unchanged-tests.json -->
```json
{
  "name": "base-unchanged-tests",
  "command": [
    "<PYTHON_PREFIX>/bin/python3",
    "base/python/tests/test_block_byte_account.py",
    "-v"
  ],
  "exitCode": 0,
  "expectedExitCode": 0,
  "seconds": 0.231,
  "stdoutFile": "logs/base-unchanged-tests.stdout",
  "stderrFile": "logs/base-unchanged-tests.stderr"
}
```
<!-- END FILE -->

<!-- BEGIN FILE logs/base-unchanged-tests.stderr -->
```text
test_compact_vote_field_sizes_include_all_four_certificate_kinds (__main__.BlockByteAccountTest.test_compact_vote_field_sizes_include_all_four_certificate_kinds) ... ok
test_parts_and_vote_fields_add_up_to_the_record (__main__.BlockByteAccountTest.test_parts_and_vote_fields_add_up_to_the_record) ... ok
test_reads_an_authenticated_jsonl_log_and_picks_the_height (__main__.BlockByteAccountTest.test_reads_an_authenticated_jsonl_log_and_picks_the_height) ... ok

----------------------------------------------------------------------
Ran 3 tests in 0.124s

OK
```
<!-- END FILE -->

<!-- BEGIN FILE logs/base-unchanged-tests.stdout -->
```text

```
<!-- END FILE -->

<!-- BEGIN FILE logs/head-tests-on-base.json -->
```json
{
  "name": "head-tests-on-base",
  "command": [
    "<PYTHON_PREFIX>/bin/python3",
    "cross-base-tests.py"
  ],
  "exitCode": 1,
  "expectedExitCode": 1,
  "seconds": 0.21,
  "stdoutFile": "logs/head-tests-on-base.stdout",
  "stderrFile": "logs/head-tests-on-base.stderr"
}
```
<!-- END FILE -->

<!-- BEGIN FILE logs/head-tests-on-base.stderr -->
```text
test_appended_block_must_match_or_extend_blocks_json (cross_tests.BlockByteAccountTest.test_appended_block_must_match_or_extend_blocks_json) ... FAIL
test_compact_vote_field_sizes_include_all_four_certificate_kinds (cross_tests.BlockByteAccountTest.test_compact_vote_field_sizes_include_all_four_certificate_kinds) ... ok
test_data_folder_merges_tagged_blocks_json_and_the_append_log (cross_tests.BlockByteAccountTest.test_data_folder_merges_tagged_blocks_json_and_the_append_log) ... FAIL
test_default_batch_lookup_reads_tagged_archive_beside_the_append_archive (cross_tests.BlockByteAccountTest.test_default_batch_lookup_reads_tagged_archive_beside_the_append_archive) ... FAIL
test_parts_and_vote_fields_add_up_to_the_record (cross_tests.BlockByteAccountTest.test_parts_and_vote_fields_add_up_to_the_record) ... ok
test_reads_an_authenticated_jsonl_log_and_picks_the_height (cross_tests.BlockByteAccountTest.test_reads_an_authenticated_jsonl_log_and_picks_the_height) ... ok
test_tagged_blocks_json_without_an_append_log_loads (cross_tests.BlockByteAccountTest.test_tagged_blocks_json_without_an_append_log_loads) ... ERROR

======================================================================
ERROR: test_tagged_blocks_json_without_an_append_log_loads (cross_tests.BlockByteAccountTest.test_tagged_blocks_json_without_an_append_log_loads)
----------------------------------------------------------------------
Traceback (most recent call last):
  File "<REVIEW_ROOT>/head/python/tests/test_block_byte_account.py", line 145, in test_tagged_blocks_json_without_an_append_log_loads
    blocks = module.load_blocks(Path(folder))
  File "<REVIEW_ROOT>/base/scripts/block-byte-account", line 78, in load_blocks
    return load_blocks(path / name)
  File "<REVIEW_ROOT>/base/scripts/block-byte-account", line 84, in load_blocks
    data = json.loads(path.read_text())
  File "<PYTHON_PREFIX>/lib/python3.13/json/__init__.py", line 346, in loads
    return _default_decoder.decode(s)
           ~~~~~~~~~~~~~~~~~~~~~~~^^^
  File "<PYTHON_PREFIX>/lib/python3.13/json/decoder.py", line 347, in decode
    raise JSONDecodeError("Extra data", s, end)
json.decoder.JSONDecodeError: Extra data: line 247 column 1 (char 64763)

======================================================================
FAIL: test_appended_block_must_match_or_extend_blocks_json (cross_tests.BlockByteAccountTest.test_appended_block_must_match_or_extend_blocks_json)
----------------------------------------------------------------------
Traceback (most recent call last):
  File "<REVIEW_ROOT>/head/python/tests/test_block_byte_account.py", line 156, in test_appended_block_must_match_or_extend_blocks_json
    with self.assertRaisesRegex(SystemExit, "appended block height 2 conflicts"):
         ~~~~~~~~~~~~~~~~~~~~~~^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
AssertionError: SystemExit not raised

======================================================================
FAIL: test_data_folder_merges_tagged_blocks_json_and_the_append_log (cross_tests.BlockByteAccountTest.test_data_folder_merges_tagged_blocks_json_and_the_append_log)
----------------------------------------------------------------------
Traceback (most recent call last):
  File "<REVIEW_ROOT>/head/python/tests/test_block_byte_account.py", line 139, in test_data_folder_merges_tagged_blocks_json_and_the_append_log
    self.assertEqual([b["header"]["height"] for b in blocks], [1, 2, 3])
    ~~~~~~~~~~~~~~~~^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
AssertionError: Lists differ: [2, 3] != [1, 2, 3]

First differing element 0:
2
1

Second list contains 1 additional elements.
First extra element 2:
3

- [2, 3]
+ [1, 2, 3]
?  +++


======================================================================
FAIL: test_default_batch_lookup_reads_tagged_archive_beside_the_append_archive (cross_tests.BlockByteAccountTest.test_default_batch_lookup_reads_tagged_archive_beside_the_append_archive)
----------------------------------------------------------------------
Traceback (most recent call last):
  File "<REVIEW_ROOT>/head/python/tests/test_block_byte_account.py", line 172, in test_default_batch_lookup_reads_tagged_archive_beside_the_append_archive
    self.assertEqual(module.find_batch(Path(folder), batch["batch_id"]), batch)
    ~~~~~~~~~~~~~~~~^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
AssertionError: None != {'batch_kind': 'transfer', 'batch_id': 'x[121 chars]b"}'}

----------------------------------------------------------------------
Ran 7 tests in 0.060s

FAILED (failures=3, errors=1)
```
<!-- END FILE -->

<!-- BEGIN FILE logs/head-tests-on-base.stdout -->
```text

```
<!-- END FILE -->

<!-- BEGIN FILE logs/head-unchanged-tests.json -->
```json
{
  "name": "head-unchanged-tests",
  "command": [
    "<PYTHON_PREFIX>/bin/python3",
    "head/python/tests/test_block_byte_account.py",
    "-v"
  ],
  "exitCode": 0,
  "expectedExitCode": 0,
  "seconds": 0.209,
  "stdoutFile": "logs/head-unchanged-tests.stdout",
  "stderrFile": "logs/head-unchanged-tests.stderr"
}
```
<!-- END FILE -->

<!-- BEGIN FILE logs/head-unchanged-tests.stderr -->
```text
test_appended_block_must_match_or_extend_blocks_json (__main__.BlockByteAccountTest.test_appended_block_must_match_or_extend_blocks_json) ... ok
test_compact_vote_field_sizes_include_all_four_certificate_kinds (__main__.BlockByteAccountTest.test_compact_vote_field_sizes_include_all_four_certificate_kinds) ... ok
test_data_folder_merges_tagged_blocks_json_and_the_append_log (__main__.BlockByteAccountTest.test_data_folder_merges_tagged_blocks_json_and_the_append_log) ... ok
test_default_batch_lookup_reads_tagged_archive_beside_the_append_archive (__main__.BlockByteAccountTest.test_default_batch_lookup_reads_tagged_archive_beside_the_append_archive) ... ok
test_parts_and_vote_fields_add_up_to_the_record (__main__.BlockByteAccountTest.test_parts_and_vote_fields_add_up_to_the_record) ... ok
test_reads_an_authenticated_jsonl_log_and_picks_the_height (__main__.BlockByteAccountTest.test_reads_an_authenticated_jsonl_log_and_picks_the_height) ... ok
test_tagged_blocks_json_without_an_append_log_loads (__main__.BlockByteAccountTest.test_tagged_blocks_json_without_an_append_log_loads) ... ok

----------------------------------------------------------------------
Ran 7 tests in 0.139s

OK
```
<!-- END FILE -->

<!-- BEGIN FILE logs/head-unchanged-tests.stdout -->
```text

```
<!-- END FILE -->

<!-- BEGIN FILE logs/independent-controls.json -->
```json
{
  "name": "independent-controls",
  "command": [
    "<PYTHON_PREFIX>/bin/python3",
    "independent-controls.py"
  ],
  "exitCode": 0,
  "expectedExitCode": 0,
  "seconds": 0.139,
  "stdoutFile": "logs/independent-controls.stdout",
  "stderrFile": "logs/independent-controls.stderr"
}
```
<!-- END FILE -->

<!-- BEGIN FILE logs/independent-controls.stderr -->
```text
test_append_only_start_and_snapshot_duplicate_extension (__main__.Independent.test_append_only_start_and_snapshot_duplicate_extension) ... ok
test_archive_absent_empty_direct_inputs (__main__.Independent.test_archive_absent_empty_direct_inputs) ... ok
test_archive_union_duplicate_conflict_and_kind_key (__main__.Independent.test_archive_union_duplicate_conflict_and_kind_key) ... ok
test_bad_trailers_are_refused (__main__.Independent.test_bad_trailers_are_refused) ... ok
test_cli_old_and_new_heights_and_explicit_archive_folder (__main__.Independent.test_cli_old_and_new_heights_and_explicit_archive_folder) ... ok
test_crlf_translation_differs_from_byte_reference (__main__.Independent.test_crlf_translation_differs_from_byte_reference) ... ok
test_downstream_compact_model_uses_merged_latest_block (__main__.Independent.test_downstream_compact_model_uses_merged_latest_block) ... ok
test_duplicate_gap_and_backstep_refusals (__main__.Independent.test_duplicate_gap_and_backstep_refusals) ... ok
test_empty_missing_and_single_record_inputs (__main__.Independent.test_empty_missing_and_single_record_inputs) ... ok
test_incomplete_envelope_remains_legacy_and_cannot_load_as_block (__main__.Independent.test_incomplete_envelope_remains_legacy_and_cannot_load_as_block) ... ok
test_internal_marker_does_not_become_valid_json (__main__.Independent.test_internal_marker_does_not_become_valid_json) ... ok
test_json_field_order_does_not_make_a_conflict (__main__.Independent.test_json_field_order_does_not_make_a_conflict) ... ok
test_jsonl_legacy_wrapped_blank_and_unverified_mac (__main__.Independent.test_jsonl_legacy_wrapped_blank_and_unverified_mac) ... ok
test_malformed_json_is_not_silently_skipped (__main__.Independent.test_malformed_json_is_not_silently_skipped) ... ok
test_nonterminated_jsonl_is_accepted_diagnostic_limit (__main__.Independent.test_nonterminated_jsonl_is_accepted_diagnostic_limit) ... ok
test_numeric_json_values_are_not_rust_u64_validation (__main__.Independent.test_numeric_json_values_are_not_rust_u64_validation) ... ok
test_state_framing_plain_tagged_and_no_final_lf (__main__.Independent.test_state_framing_plain_tagged_and_no_final_lf) ... ok

----------------------------------------------------------------------
Ran 17 tests in 0.029s

OK
```
<!-- END FILE -->

<!-- BEGIN FILE logs/independent-controls.stdout -->
```text
CLI height=1 payload_json_bytes=15
CLI height=2 payload_json_bytes=15
CLI height=3 payload_json_bytes=15
LIMIT CRLF state input accepted after text newline translation; byte reference refuses trailer
BOUNDARY synthetic MAC strings are parsed, not authenticated
LIMIT valid JSON record without final LF accepted; Rust read_jsonl_records_once refuses a partial suffix
LIMIT accepts float height2.0 and 2^64; Rust BlockHeader.height is u64 with checked_add
```
<!-- END FILE -->

<!-- BEGIN FILE packet-sha256.json -->
```json
{
  "independent-controls.py": "9954b05855a23594981d5ffce7fa18332c0d65493c5f24d5df7ad39e31e02949",
  "cross-base-tests.py": "fd658e358ce2c9bf77842b92da8e533db66aa8b83a9254532b2fc7f4b3b8c0a0",
  "replay.py": "bdd017411c04e6512846408af0f1480f7537e25029c9f43fc4e0153f43ff11e2",
  "run-focused.py": "89ea586f91fb46f19f8303183a981b29ced026a890a273cb6d4b0d5b46e6a773",
  "source-manifest.json": "2f0844604eff7692076afb5977d4232b1c9d18db8dfaed1f384b0d8ad2624355",
  "logs/base-unchanged-tests.json": "1d99bb9cbbcc21313d7a7b0dca8dc5a3423a7803ab1395d6f81f29770aee4c92",
  "logs/base-unchanged-tests.stderr": "e4b483cf1a7ee3480088778fbd1fa317c991eae258a3318569a18cdc11863586",
  "logs/base-unchanged-tests.stdout": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
  "logs/head-tests-on-base.json": "881f417fb1500db31dc0feae5d20a36ba57fdb5d1ba67604c134889cf51c7839",
  "logs/head-tests-on-base.stderr": "3982fde0e40d2d98b37eb5f08068006973191157fa56becd15d223b5ee83c00d",
  "logs/head-tests-on-base.stdout": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
  "logs/head-unchanged-tests.json": "5b0b257ab01b4d33cce973f1bb2732cc892b98b0d8c162aa4b7f7eb67c4f7a9c",
  "logs/head-unchanged-tests.stderr": "5ab40d240e9c68d221fd1db83a9ed417f76f5c9bd5aaf97b27fe8c68e973cec2",
  "logs/head-unchanged-tests.stdout": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
  "logs/independent-controls.json": "f4aa10f5864feef2bc489c4d12d8dbb80ea390fa323003531aaa92738492676f",
  "logs/independent-controls.stderr": "9b37b75f1d48a3586be4e869d60d8845f6f4f71e4b32b4fd44e38c55130f7470",
  "logs/independent-controls.stdout": "1136ee59ed753d48f0e36f59b8efd73c78d044e61180e0d4e8f5d108253a2bd0"
}
```
<!-- END FILE -->

