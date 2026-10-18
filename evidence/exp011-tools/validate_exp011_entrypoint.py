from pathlib import Path
import subprocess,os,json,hashlib,shutil
root=Path.cwd();consumer=Path(r'C:/Users/giodl/.codex/worktrees/miser-read/icelines');sha=lambda b:hashlib.sha256(b).hexdigest()
assert (root/'target/exp011-diagnostic-location.json').exists(),'Finish all OS measurements before build activity'
assert subprocess.check_output(['git','-C',str(consumer),'status','--porcelain'],text=True).strip()==''
source=root/'target/read-facade';target=consumer/'target/browser'
assert not target.exists()
# Reuse only artifacts from the same checkout, with unchanged Rust/manifests/lock;
# this avoids the cross-worktree relative-path cache mismatch retained in EXP010.
for relative in ['browser-release','wasm32-unknown-unknown/browser-release']:
    shutil.copytree(source/relative,target/relative)
cli=consumer/'target/browser-tools/bin/wasm-bindgen.exe';cli.parent.mkdir(parents=True,exist_ok=True)
shutil.copy2(Path(r'C:/Users/giodl/.codex/worktrees/browser-wasm/icelines/target/browser-tools/bin/wasm-bindgen.exe'),cli)
env=os.environ.copy();env.update(CARGO_INCREMENTAL='0',CARGO_BUILD_JOBS='1')
command=['node','scripts/build-browser.mjs','--sparse-storage','--offline']
with (root/'target/exp011-standard-entrypoint.log').open('xb') as stream:r=subprocess.run(command,cwd=consumer,env=env,stdout=stream,stderr=subprocess.STDOUT)
assert r.returncode==0,'Standard build failed; preserve log'
dist=consumer/'icelines-browser/dist';info=json.loads((dist/'build-info.json').read_text(encoding='utf-8'))
assert info['wasm_features']==['sparse-storage'] and info['working_tree_dirty'] is False
assert sha((dist/'pkg/icelines_wasm_bg.wasm').read_bytes())==info['wasm_sha256']
retained=json.loads((root/'target/exp011-artifacts/sparse/build-info.json').read_text(encoding='utf-8'))
assert info['wasm_sha256']==retained['wasm_sha256'],'Standard entrypoint must produce the same measured sparse WASM bytes'
report={'command':command,'source':info['commit'],'features':info['wasm_features'],'wasm_sha256':info['wasm_sha256'],'matches_measured_sparse_wasm':True,'production_builder_and_verifier_pass':True,'cache_scope':'Warm browser-release artifacts copied from the same source checkout with unchanged Rust/manifests/lock; Cargo revalidates fingerprints. All OS sampling completed before build.'}
(root/'target/exp011-standard-entrypoint.json').write_text(json.dumps(report,indent=2)+'\n',encoding='utf-8',newline='\n')
print(json.dumps(report))
