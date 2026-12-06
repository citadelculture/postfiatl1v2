#!/usr/bin/env python3
"""Replay the self-contained PR559 review packet against its pinned public source."""
import argparse,hashlib,json,os,pathlib,platform,subprocess,sys
p=argparse.ArgumentParser();p.add_argument('--report',type=pathlib.Path,required=True);p.add_argument('--source',type=pathlib.Path,required=True);p.add_argument('--full',action='store_true');a=p.parse_args()
report=a.report.read_text();packet=json.loads(report.split('<!-- BEGIN REPLAY_BUNDLE -->\n```json\n',1)[1].split('\n```\n<!-- END REPLAY_BUNDLE -->',1)[0]);source=a.source.resolve();out=a.report.resolve().parent/'downloaded-replay';out.mkdir(exist_ok=True)
assert subprocess.check_output(['git','rev-parse','HEAD'],cwd=source,text=True).strip()==packet['head']
for record in packet['sourceAudit']['files']:
    path=source/record['path'];assert hashlib.sha256(path.read_bytes()).hexdigest()==record['sha256'],record['path']
for name,entry in packet['files'].items():
    assert not pathlib.PurePosixPath(name).is_absolute() and '..' not in pathlib.PurePosixPath(name).parts
    assert hashlib.sha256(entry['content'].encode()).hexdigest()==entry['sha256'],name
def install(name,dest):
    content=packet['files'][name]['content'];dest.parent.mkdir(parents=True,exist_ok=True)
    if dest.exists():assert dest.read_text()==content,str(dest)
    else:dest.write_text(content)
install('original_controls.rs',source/'crates/types/tests/review559_controls.rs')
commands=[['cargo','test','--offline','--locked','-p','postfiat-types','--features','keyed-ledger','--test','review559_controls','--','--nocapture']]
if a.full:
    commands += [['cargo','test','--offline','--locked','-p','postfiat-types','--features','keyed-ledger','--test','keyed_ledger','--','--nocapture'],['cargo','test','--offline','--locked','-p','postfiat-types','--features','keyed-ledger','--lib','keyed_ledger::tracked::tests','--','--nocapture']]
env=os.environ.copy();env['PROPTEST_RNG_SEED']='5592026';results=[]
for i,cmd in enumerate(commands):
    result=subprocess.run(cmd,cwd=source,env=env,capture_output=True)
    (out/f'{i}.stdout').write_bytes(result.stdout);(out/f'{i}.stderr').write_bytes(result.stderr)
    rec=dict(argv=cmd,exitCode=result.returncode,stdoutSha256=hashlib.sha256(result.stdout).hexdigest(),stderrSha256=hashlib.sha256(result.stderr).hexdigest());results.append(rec)
    print(json.dumps(rec));sys.stdout.buffer.write(result.stdout);sys.stdout.flush()
    if result.returncode:sys.stderr.buffer.write(result.stderr);sys.exit(result.returncode)
(out/'result.json').write_text(json.dumps({'sourceFilesVerified':54,'head':packet['head'],'results':results,'platform':platform.system(),'linuxEngineReplay':'see embedded workflow and engine_controls.rs; Linux CI result recorded separately'},indent=2)+'\n')
print('PASS: 54 pinned source hashes, embedded file hashes, and downloaded original native controls')
