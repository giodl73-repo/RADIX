from pathlib import Path
import subprocess,os,json,hashlib,shutil
root=Path.cwd(); consumer=Path(r'C:/Users/giodl/.codex/worktrees/miser-read/icelines')
corpus=Path(r'C:/Users/giodl/.codex/worktrees/browser-wasm/icelines/target/wasm-validation-75e6ba97')
bindgen=Path(r'C:/Users/giodl/.codex/worktrees/browser-wasm/icelines/target/browser-tools/bin/wasm-bindgen.exe')
sha=lambda b:hashlib.sha256(b).hexdigest()
def git(*args):return subprocess.check_output(['git','-C',str(consumer),*args],text=True).strip()
assert git('status','--porcelain')=='';revision=git('rev-parse','HEAD')
old='fc0d320be5c10257e676f26eca963c6229a674e9'
assert not any(p.endswith(('.rs','.toml','.lock')) for p in git('diff','--name-only',old,'HEAD').splitlines())
output=root/'target/exp011-artifacts';output.mkdir(exist_ok=False)
raw=root/'target/read-facade/wasm32-unknown-unknown/browser-release/icelines_wasm.wasm'
sparse_meta=json.loads((root/'target/browser-storage-wasm/sparse-recovery/build.json').read_text(encoding='utf-8'))
assert sha(raw.read_bytes())==sparse_meta['raw_wasm_sha256']
shutil.copy2(raw,output/'sparse-raw.wasm')
def run(command,cwd,log,env=None):
    with log.open('xb') as stream:r=subprocess.run(command,cwd=cwd,env=env,stdout=stream,stderr=subprocess.STDOUT)
    if r.returncode:raise RuntimeError(f'Failed: {log}')
for variant,wasm in [('sparse',output/'sparse-raw.wasm')]:
    run([str(bindgen),str(wasm),'--target','web','--out-dir',str(output/('bindings-'+variant)),'--out-name','icelines_wasm'],consumer,output/(variant+'-bindgen.log'))
env=os.environ.copy();env.update(CARGO_INCREMENTAL='0',CARGO_TARGET_DIR=str(root/'target/read-facade'))
command=['cargo','+1.95.0','build','-p','icelines-wasm','--target','wasm32-unknown-unknown','--profile','browser-release','--locked','-j','1']
run(command,consumer,output/'default-cargo.log',env)
shutil.copy2(raw,output/'default-raw.wasm')
run([str(bindgen),str(output/'default-raw.wasm'),'--target','web','--out-dir',str(output/'bindings-default'),'--out-name','icelines_wasm'],consumer,output/'default-bindgen.log')
public=consumer/'icelines-browser/public';public.mkdir(exist_ok=True)
catalog_bytes=(corpus/'catalog.json').read_bytes();assert sha(catalog_bytes)=='8d18e4e646d40197bde3048a0d1b3c8dffa7258aeb6d921ebd237088f542dab6'
catalog=json.loads(catalog_bytes);assert len(catalog['packages'])==75
(public/'catalog.json').write_bytes(catalog_bytes)
for entry in catalog['packages']:
    source=corpus/entry['url'];data=source.read_bytes();assert len(data)==entry['bytes'] and sha(data)==entry['sha256']
    destination=public/entry['url'];assert destination.resolve().is_relative_to(public.resolve());destination.parent.mkdir(parents=True,exist_ok=True);destination.write_bytes(data)
results=[]
for variant in ['default','sparse']:
    binding=output/('bindings-'+variant)
    shutil.copytree(binding,public/'pkg',dirs_exist_ok=True)
    wasm=(binding/'icelines_wasm_bg.wasm').read_bytes()
    info={'schema_version':1,'commit':revision,'working_tree_dirty':False,'wasm_features':['sparse-storage'] if variant=='sparse' else [],'tools':{'rust':subprocess.check_output(['rustc','--version'],text=True).strip(),'node':subprocess.check_output(['node','--version'],text=True).strip(),'wasm_bindgen':subprocess.check_output([str(bindgen),'--version'],text=True).strip()},'wasm_sha256':sha(wasm),'measurement_build':{'profile':'browser-release','corpus':'pinned75','engine_source_revision':old if variant=='sparse' else revision,'sparse_raw_reuse_verified_unchanged_rust_manifests_lock':variant=='sparse'}}
    (public/'build-info.json').write_text(json.dumps(info,indent=2)+'\n',encoding='utf-8',newline='\n')
    assert git('status','--porcelain')=='' and git('rev-parse','HEAD')==revision
    run(['node','icelines-browser/build.mjs'],consumer,output/(variant+'-frontend.log'))
    run(['node','scripts/verify-browser-dist.mjs'],consumer,output/(variant+'-verify.log'))
    artifact=output/variant;shutil.copytree(consumer/'icelines-browser/dist',artifact)
    shell=json.loads((artifact/'shell-manifest.json').read_text(encoding='utf-8'))
    run(['python','scripts/verify-browser-artifact.py',str(artifact),revision,shell['build']],consumer,output/(variant+'-artifact-check.log'))
    results.append({'variant':variant,'path':str(artifact),'source':revision,'shell_build':shell['build'],'wasm_sha256':sha(wasm),'features':info['wasm_features'],'files':{p.relative_to(artifact).as_posix():sha(p.read_bytes()) for p in artifact.rglob('*') if p.is_file()}})
    print(f'{variant}: verified75 packages; shell={shell["build"]}',flush=True)
assert results[0]['files'].keys()==results[1]['files'].keys()
differences=[p for p in results[0]['files'] if results[0]['files'][p]!=results[1]['files'][p]]
assert set(differences)=={'build-info.json','pkg/icelines_wasm_bg.wasm','shell-manifest.json','sw.js'},differences
assert git('status','--porcelain')=='' and git('rev-parse','HEAD')==revision
record={'experiment':'MISER-EXP-011','source':revision,'artifacts':results,'differing_files':differences,'native_wasm_source_equivalence_verified':True,'sparse_build_source':sparse_meta,'default_cargo_command':command,'boundary':'Manual equivalent compile/bind/frontend pipeline preserves pinned75 corpus rather than regenerating different local LFS inputs; standard build frontend and verifiers unchanged.'}
(output/'custody.json').write_text(json.dumps(record,indent=2)+'\n',encoding='utf-8',newline='\n')
print(json.dumps({'source':revision,'differences':differences}))
