"""Stage exact EXP025 browser bytes, then run the unchanged normal sampler ABBA.

These are composite lab artifacts, not clean production builds or publication.
The verifier certifies byte integrity; separate provenance identifies each source.
"""
from pathlib import Path
import gzip, hashlib, json, re, shutil, subprocess, sys

ROOT = Path.cwd()
CONSUMER = Path('C:/Users/giodl/.codex/worktrees/miser-read/icelines')
TEMPLATE = ROOT/'target/exp018-artifacts/restored'
BUILDS = ROOT/'target/exp025-wasm'
ARCHIVE = Path('C:/src/icelines/target/browser-releases/data-20242025.tar.gz')
sha = lambda p: hashlib.sha256(p.read_bytes()).hexdigest()
read = lambda p: json.loads(p.read_text(encoding='utf-8'))
write = lambda p,v: p.write_text(json.dumps(v,indent=2)+'\n',encoding='utf-8')
compact = lambda v: json.dumps(v,separators=(',',':'),ensure_ascii=False)
def source():
    assert not subprocess.check_output(['git','status','--porcelain'],text=True).strip()
    return subprocess.check_output(['git','rev-parse','HEAD'],text=True).strip()
def verify(path):
    p=subprocess.run(['python',str(CONSUMER/'scripts/verify-browser-artifact.py'),str(path),read(path/'build-info.json')['commit'],read(path/'shell-manifest.json')['build']],capture_output=True,check=True)
    return json.loads(p.stdout)
def filemap(path):
    return {p.relative_to(path).as_posix():sha(p) for p in path.rglob('*') if p.is_file()}
def stage(out):
    revision=source();out.mkdir();original=filemap(TEMPLATE);verify(TEMPLATE)
    provenance={'experiment':'MISER-EXP-026','composite_lab_artifacts':True,'producer_source':revision,'template':original,'variants':{}}
    sw=(TEMPLATE/'sw.js').read_bytes().decode('utf-8');match=re.search(r'^const manifest = (.+);\r?$',sw,re.MULTILINE);assert match
    template=sw[:match.start(1)]+'__SHELL_MANIFEST__'+sw[match.end(1):]
    assert hashlib.sha256(template.encode()).hexdigest()==read(TEMPLATE/'shell-manifest.json')['worker_sha256']
    for variant in ['sparse-warm','sparse-cold']:
        dest=out/variant;shutil.copytree(TEMPLATE,dest);build=read(BUILDS/variant/'build.json')
        assert sha(BUILDS/variant/'web/icelines_wasm_bg.wasm')==build['targets']['web']['wasm_sha256']
        assert sha(BUILDS/variant/'web/icelines_wasm.js')==build['targets']['web']['javascript_sha256']
        for name in ['icelines_wasm.js','icelines_wasm_bg.wasm','icelines_wasm.d.ts','icelines_wasm_bg.wasm.d.ts']:
            shutil.copyfile(BUILDS/variant/'web'/name,dest/'pkg'/name)
        info=read(dest/'build-info.json');info.update(commit=revision,wasm_features=build['features'],wasm_sha256=build['targets']['web']['wasm_sha256'],miser_experiment='MISER-EXP-026',composite_lab_artifact=True,template_consumer_commit=read(TEMPLATE/'build-info.json')['commit'],wasm_producer_source=build['coordinator_source'],wasm_snapshot_source=build['snapshot_source'])
        write(dest/'build-info.json',info)
        shell=read(dest/'shell-manifest.json')
        for asset in shell['assets']:
            b=(dest/asset['path']).read_bytes()
            asset.update(sha256=hashlib.sha256(b).hexdigest(),bytes=len(b),gzip_bytes=len(gzip.compress(b,compresslevel=9,mtime=0)))
        shell['build']=hashlib.sha256(compact({'assets':shell['assets'],'worker_sha256':shell['worker_sha256']}).encode()).hexdigest()
        write(dest/'shell-manifest.json',shell)
        (dest/'sw.js').write_bytes(template.replace('__SHELL_MANIFEST__',compact(shell)).encode())
        actual=filemap(dest);assert actual.keys()==original.keys()
        changed=[p for p in actual if actual[p]!=original[p]]
        assert set(changed)<={'build-info.json','shell-manifest.json','sw.js','pkg/icelines_wasm.js','pkg/icelines_wasm_bg.wasm','pkg/icelines_wasm.d.ts','pkg/icelines_wasm_bg.wasm.d.ts'}
        provenance['variants'][variant]={'files':actual,'changed_from_template':changed,'artifact_verification':verify(dest),'wasm_build':build}
    assert filemap(TEMPLATE)==original and source()==revision
    write(out/'provenance.json',provenance);print(json.dumps({k:v['changed_from_template'] for k,v in provenance['variants'].items()}))
def run(staged,out):
    revision=source();meta=read(staged/'provenance.json');assert meta['producer_source']==revision
    out.mkdir();order=['sparse-warm','sparse-cold','sparse-cold','sparse-warm']
    dependencies=[ROOT/'adapters/browser/normal-post-binding.mjs',ROOT/'adapters/browser/post-binding.mjs',CONSUMER/'icelines-browser/e2e/memory.mjs',CONSUMER/'icelines-browser/e2e/memory-scope.mjs',CONSUMER/'icelines-browser/e2e/sample-browser-memory.ps1',CONSUMER/'scripts/verify-browser-artifact.py']
    dependency_hashes={str(p):sha(p) for p in dependencies}
    provenance={'experiment':'MISER-EXP-026','completed':False,'producer_source':revision,'legacy_report_experiment':'MISER-EXP-020 (unchanged producer reused)','order':order,'dependencies':dependency_hashes,'staging_provenance_sha256':sha(staged/'provenance.json'),'archive_sha256':sha(ARCHIVE),'runs':[]}
    for index,variant in enumerate(order,1):
        assert source()==revision
        assert all(sha(Path(p))==h for p,h in dependency_hashes.items())
        assert filemap(staged/variant)==meta['variants'][variant]['files'];verify(staged/variant)
        dest=out/f'{index}-{variant}';log=out/f'{index}-{variant}.log'
        cmd=['node','adapters/browser/normal-post-binding.mjs','--consumer',str(CONSUMER),'--artifact',str(staged/variant),'--archive',str(ARCHIVE),'--output',str(dest)]
        write(out/'provenance.json',provenance)
        with log.open('xb') as stream:p=subprocess.run(cmd,stdout=stream,stderr=subprocess.STDOUT)
        provenance['runs'].append({'order':index,'variant':variant,'directory':dest.name,'command':cmd,'exit_code':p.returncode});write(out/'provenance.json',provenance)
        if p.returncode:raise RuntimeError(f'{variant} failed; preserve raw log and partial output')
        assert read(dest/'report.json')['completed'] is True
        print(dest.name,flush=True)
    assert all(sha(Path(p))==h for p,h in dependency_hashes.items())
    provenance['completed']=True;write(out/'provenance.json',provenance)
if sys.argv[1]=='stage':stage(Path(sys.argv[2]).resolve())
elif sys.argv[1]=='run':run(Path(sys.argv[2]).resolve(),Path(sys.argv[3]).resolve())
else:raise ValueError('stage fresh-output | run staged-root fresh-output')
