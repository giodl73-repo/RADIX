"""EXP035 native-provider idle diagnostic, not normal memory acceptance."""
from pathlib import Path
import hashlib,json,subprocess,sys
ROOT=Path.cwd()
CONSUMER=Path('C:/Users/giodl/.codex/worktrees/miser-read/icelines')
ARTIFACT=ROOT/'target/exp026-artifacts-final/sparse-warm'
ARCHIVE=Path('C:/src/icelines/target/browser-releases/data-20242025.tar.gz')
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
files=lambda:{p.relative_to(ARTIFACT).as_posix():sha(p)for p in ARTIFACT.rglob('*')if p.is_file()}


def main(out):
    def source():
        assert not subprocess.check_output(['git','status','--porcelain'],text=True).strip()
        return subprocess.check_output(['git','rev-parse','HEAD'],text=True).strip()
    revision=source();out.mkdir()
    def patch(text,old,new):
        assert text.count(old)==1,old
        return text.replace(old,new)
    code=(ROOT/'adapters/browser/startup.mjs').read_text()
    code=patch(code,"await import('./full-workload.mjs')","await import('"+(ROOT/'adapters/browser/full-workload.mjs').as_uri()+"')")
    original=CONSUMER/'icelines-browser/e2e/sample-browser-memory.ps1'
    sampler=patch(original.read_text(),'-lt 180000','-lt 300000')
    sampler=patch(sampler,'-ge 180000','-ge 300000')
    sampler=patch(sampler,'180-second limit','300-second limit')
    sampler_path=out/'sample-diagnostic.ps1';sampler_path.write_text(sampler,encoding='utf-8')
    code=patch(code,"resolve(consumer, 'icelines-browser/e2e/sample-browser-memory.ps1')",json.dumps(str(sampler_path)))
    code=patch(code,'const report = { completed: false,',"const report = { experiment:'MISER-EXP-035', diagnostic:true, acceptance_eligible:false, diagnostic_sampler_limit_ms:300000, completed: false,")
    code=patch(code,'  report.completed = true;',"""  const idle = {diagnostic:true, acceptance_eligible:false, requested_ms:40000, root_alive_before:browserServer.process().exitCode===null, started_monotonic_ns:process.hrtime.bigint().toString()};
  await snapshot('diagnostic_restart_idle_40s', async () => {
    await pause(40000);
    idle.finished_monotonic_ns=process.hrtime.bigint().toString();
    idle.root_alive_after=browserServer.process().exitCode===null;
  });
  report.allocator_idle=idle;
  report.completed = true;""")
    script=out/'diagnostic.mjs';script.write_text(code,encoding='utf-8')
    paths=[Path(__file__).resolve(),ROOT/'adapters/browser/startup.mjs',ROOT/'adapters/browser/full-workload.mjs',original,CONSUMER/'icelines-browser/e2e/memory.mjs',script,sampler_path]
    deps={str(p):sha(p)for p in paths};original_files=files()
    meta={'experiment':'MISER-EXP-035','producer_source':revision,'completed':False,'artifact_files':original_files,'dependencies':deps,'archive_sha256':sha(ARCHIVE),'runs':[]}
    def save():(out/'provenance.json').write_text(json.dumps(meta,indent=2)+'\n')
    save()
    for index in [1,2]:
        assert source()==revision and files()==original_files and all(sha(Path(p))==s for p,s in deps.items())
        dest=out/f'run{index}';cmd=['node',str(script),'--consumer',str(CONSUMER),'--artifact',str(ARTIFACT),'--archive',str(ARCHIVE),'--output',str(dest),'--allocator-dumps','--full-workload','--retain-failed-dumps']
        with(out/f'run{index}.log').open('xb')as log:r=subprocess.run(cmd,stdout=log,stderr=subprocess.STDOUT)
        meta['runs'].append({'directory':dest.name,'command':cmd,'exit_code':r.returncode});save()
        assert r.returncode==0,'Preserve failed diagnostic'
        assert files()==original_files
        print(dest.name+' completed',flush=True)
    assert source()==revision and all(sha(Path(p))==s for p,s in deps.items())
    meta['completed']=True;save()


if __name__=='__main__':main(Path(sys.argv[1]).resolve())
