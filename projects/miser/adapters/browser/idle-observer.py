"""EXP036: ABBA late observers; immutable normal prefix and idle helper."""
from pathlib import Path
import hashlib,json,subprocess,sys
ROOT=Path.cwd()
CONSUMER=Path('C:/Users/giodl/.codex/worktrees/miser-read/icelines')
ARTIFACT=ROOT/'target/exp026-artifacts-final/sparse-warm'
ARCHIVE=Path('C:/src/icelines/target/browser-releases/data-20242025.tar.gz')
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
filemap=lambda:{p.relative_to(ARTIFACT).as_posix():sha(p)for p in ARTIFACT.rglob('*')if p.is_file()}


def main(out):
    def source():
        assert not subprocess.check_output(['git','status','--porcelain'],text=True).strip()
        return subprocess.check_output(['git','rev-parse','HEAD'],text=True).strip()
    revision=source();out.mkdir()
    original=(ROOT/'adapters/browser/normal-post-binding.mjs').read_text()
    old="import { bindProcesses } from './post-binding.mjs';"
    new="import { bindProcesses } from '"+(ROOT/'adapters/browser/post-binding.mjs').as_uri()+"';"
    prefix="import { observeIdle } from '"+(ROOT/'adapters/browser/idle-observer.mjs').as_uri()+"';\n"
    marker="  phase='post_measurement_binding';"
    insertion="  const observed=await observeIdle(browser,browserServer.process(),resolve(repository,'icelines-browser/e2e/sample-browser-memory.ps1'),output,samples.length,option('--observer-condition'));\n  report.idle_tail=observed.tail;report.observer_idle=observed.observer;\n  if(samples.length!==report.normal_boundary.sample_count)throw Error('Normal samples changed during tail');\n"
    assert original.count(old)==original.count(marker)==1
    code=prefix+original.replace(old,new).replace(marker,insertion+marker)
    assert code.removeprefix(prefix).replace(new,old).replace(insertion,'')==original
    script=out/'normal-observer-idle.mjs';script.write_text(code,encoding='utf-8')
    paths=[Path(__file__).resolve(),ROOT/'adapters/browser/idle-observer.mjs',ROOT/'adapters/browser/idle-tail.mjs',ROOT/'adapters/browser/normal-post-binding.mjs',ROOT/'adapters/browser/post-binding.mjs',CONSUMER/'icelines-browser/e2e/memory.mjs',CONSUMER/'icelines-browser/e2e/memory-scope.mjs',CONSUMER/'icelines-browser/e2e/sample-browser-memory.ps1',CONSUMER/'scripts/verify-browser-artifact.py',script]
    deps={str(p):sha(p)for p in paths};files=filemap()
    meta={'experiment':'MISER-EXP-036','producer_source':revision,'completed':False,'normal_prefix_reversibly_unchanged':True,'conditions':['A','B','B','A'],'artifact_files':files,'dependencies':deps,'archive_sha256':sha(ARCHIVE),'runs':[]}
    def save():(out/'provenance.json').write_text(json.dumps(meta,indent=2)+'\n')
    save()
    for i,condition in enumerate(meta['conditions'],1):
        assert source()==revision and filemap()==files and all(sha(Path(p))==h for p,h in deps.items())
        dest=out/f'run{i}';cmd=['node',str(script),'--consumer',str(CONSUMER),'--artifact',str(ARTIFACT),'--archive',str(ARCHIVE),'--output',str(dest),'--observer-condition',condition]
        with(out/f'run{i}.log').open('xb')as log:r=subprocess.run(cmd,stdout=log,stderr=subprocess.STDOUT)
        meta['runs'].append({'directory':dest.name,'condition':condition,'command':cmd,'exit_code':r.returncode});save()
        assert r.returncode==0,'Retain failed run; no preferred retries'
        assert filemap()==files
        print(dest.name+' '+condition+' completed',flush=True)
    assert source()==revision and all(sha(Path(p))==h for p,h in deps.items())
    meta['completed']=True;save()


if __name__=='__main__':main(Path(sys.argv[1]).resolve())
