"""Two fresh immutable-artifact full workloads with a separate40s idle tail."""
from pathlib import Path
import hashlib,json,subprocess,sys

ROOT=Path.cwd()
CONSUMER=Path('C:/Users/giodl/.codex/worktrees/miser-read/icelines')
ARTIFACT=ROOT/'target/exp026-artifacts-final/sparse-warm'
ARCHIVE=Path('C:/src/icelines/target/browser-releases/data-20242025.tar.gz')
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
filemap=lambda root:{p.relative_to(root).as_posix():sha(p) for p in root.rglob('*') if p.is_file()}


def main(out):
    def source():
        assert not subprocess.check_output(['git','status','--porcelain'],text=True).strip()
        return subprocess.check_output(['git','rev-parse','HEAD'],text=True).strip()
    revision=source();out.mkdir()
    original=(ROOT/'adapters/browser/normal-post-binding.mjs').read_text()
    old="import { bindProcesses } from './post-binding.mjs';"
    new="import { bindProcesses } from '"+(ROOT/'adapters/browser/post-binding.mjs').as_uri()+"';"
    insertion="  report.idle_tail = await collectIdleTail(browserServer.process(), resolve(repository, 'icelines-browser/e2e/sample-browser-memory.ps1'), output, samples.length);\n  if (samples.length !== report.normal_boundary.sample_count) throw Error('Normal samples changed during tail');\n"
    marker="  phase='post_measurement_binding';"
    assert original.count(old)==original.count(marker)==1
    prefix="import { collectIdleTail } from '"+(ROOT/'adapters/browser/idle-tail.mjs').as_uri()+"';\n"
    code=prefix+original.replace(old,new).replace(marker,insertion+marker)
    assert code.removeprefix(prefix).replace(new,old).replace(insertion,'')==original
    script=out/'normal-with-idle-tail.mjs';script.write_text(code,encoding='utf-8')
    paths=[Path(__file__).resolve(),ROOT/'adapters/browser/idle-tail.mjs',ROOT/'adapters/browser/normal-post-binding.mjs',ROOT/'adapters/browser/post-binding.mjs',CONSUMER/'icelines-browser/e2e/memory.mjs',CONSUMER/'icelines-browser/e2e/memory-scope.mjs',CONSUMER/'icelines-browser/e2e/sample-browser-memory.ps1',CONSUMER/'scripts/verify-browser-artifact.py',script]
    dependencies={str(p):sha(p) for p in paths};files=filemap(ARTIFACT)
    meta={'experiment':'MISER-EXP-034','producer_source':revision,'diagnostic_tail':True,'normal_prefix_reversibly_unchanged':True,'legacy_normal_experiment':'MISER-EXP-020','dependencies':dependencies,'artifact_files':files,'archive_sha256':sha(ARCHIVE),'completed':False,'runs':[]}
    def save():(out/'provenance.json').write_text(json.dumps(meta,indent=2)+'\n')
    save()
    for index in [1,2]:
        assert source()==revision and filemap(ARTIFACT)==files
        assert all(sha(Path(p))==value for p,value in dependencies.items())
        dest=out/f'run{index}';cmd=['node',str(script),'--consumer',str(CONSUMER),'--artifact',str(ARTIFACT),'--archive',str(ARCHIVE),'--output',str(dest)]
        with (out/f'run{index}.log').open('xb')as log:r=subprocess.run(cmd,stdout=log,stderr=subprocess.STDOUT)
        meta['runs'].append({'directory':dest.name,'command':cmd,'exit_code':r.returncode});save()
        assert r.returncode==0,'Preserve failed run; do not retry for preferred outcome'
        assert filemap(ARTIFACT)==files
        print(dest.name+' completed',flush=True)
    assert source()==revision and all(sha(Path(p))==value for p,value in dependencies.items())
    meta['completed']=True;save()


if __name__=='__main__':main(Path(sys.argv[1]).resolve())
