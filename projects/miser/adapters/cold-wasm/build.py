# Four actual wasm32 variants, original product lock/profile, no consumer mutations.
from pathlib import Path
import subprocess,hashlib,os,json,sys
producer=subprocess.check_output(['git','rev-parse','HEAD'],text=True).strip();assert not subprocess.check_output(['git','status','--porcelain'],text=True).strip()
root=Path.cwd();snapshot=(root/'target/exp024-final').resolve();output=Path(sys.argv[1]).resolve();output.mkdir()
bindgen=Path(r'C:/Users/giodl/.codex/worktrees/browser-wasm/icelines/target/browser-tools/bin/wasm-bindgen.exe')
assert subprocess.check_output([str(bindgen),'--version'],text=True).strip()=='wasm-bindgen 0.2.118'
source=json.loads((snapshot/'source.json').read_text(encoding='utf-8'))
for file,key in [('icelines-wasm/src/lib.rs','candidate_lib_sha256'),('icelines-wasm/Cargo.toml','manifest_sha256'),('Cargo.lock','original_lock_sha256')]:assert hashlib.sha256((snapshot/file).read_bytes()).hexdigest()==source[key]
env=os.environ.copy();env.update(CARGO_INCREMENTAL='0',CARGO_BUILD_JOBS='1',RUSTFLAGS='')
matrix=[('default-warm',[]),('default-cold',['cold-residents']),('sparse-warm',['sparse-storage']),('sparse-cold',['sparse-storage','cold-residents'])]
for variant,features in matrix:
 assert subprocess.check_output(['git','rev-parse','HEAD'],text=True).strip()==producer;assert not subprocess.check_output(['git','status','--porcelain'],text=True).strip()
 out=output/variant;out.mkdir();command=['cargo','+1.95.0','build','--manifest-path',str(snapshot/'icelines-wasm/Cargo.toml'),'--lib','--target','wasm32-unknown-unknown','--profile','browser-release','--locked','--offline','--target-dir',str(root/'target/read-facade'),'-j','1']+(['--features',','.join(features)]if features else[])
 with (out/'build.log').open('xb')as log:p=subprocess.run(command,env=env,stdout=log,stderr=subprocess.STDOUT)
 if p.returncode:raise RuntimeError(variant+' wasm build failed; retain log')
 wasm=root/'target/read-facade/wasm32-unknown-unknown/browser-release/icelines_wasm.wasm'
 hashes={}
 for target in ['web']:
  dest=out/target;subprocess.run([str(bindgen),str(wasm),'--target',target,'--out-dir',str(dest),'--out-name','icelines_wasm'],check=True)
  hashes[target]={'wasm_sha256':hashlib.sha256((dest/'icelines_wasm_bg.wasm').read_bytes()).hexdigest(),'wasm_bytes':(dest/'icelines_wasm_bg.wasm').stat().st_size,'javascript_sha256':hashlib.sha256((dest/'icelines_wasm.js').read_bytes()).hexdigest()}
 meta={'experiment':'MISER-EXP-025','variant':variant,'features':features,'coordinator_source':producer,'build_script_sha256':hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),'snapshot_source':source,'raw_wasm_sha256':hashlib.sha256(wasm.read_bytes()).hexdigest(),'targets':hashes,'command':command,'profile':'browser-release; original profile; incremental0/jobs1; no RUSTFLAGS','rustc':subprocess.check_output(['rustc','+1.95.0','--version'],text=True).strip(),'bindgen_sha256':hashlib.sha256(bindgen.read_bytes()).hexdigest()}
 for file,key in [('icelines-wasm/src/lib.rs','candidate_lib_sha256'),('icelines-wasm/Cargo.toml','manifest_sha256'),('Cargo.lock','original_lock_sha256')]:assert hashlib.sha256((snapshot/file).read_bytes()).hexdigest()==source[key]
 assert not subprocess.check_output(['git','status','--porcelain'],text=True).strip()
 (out/'build.json').write_text(json.dumps(meta,indent=2)+'\n',encoding='utf-8');print(variant,hashes,flush=True)
