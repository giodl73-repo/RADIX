from pathlib import Path
import subprocess,os,hashlib,json
base=Path.cwd(); bindgen=Path(r'C:/Users/giodl/.codex/worktrees/browser-wasm/icelines/target/browser-tools/bin/wasm-bindgen.exe')
variants=[('control',Path('target/icelines-query-control').resolve(),False),('sparse',Path(r'C:/Users/giodl/.codex/worktrees/miser-read/icelines'),True)]
env=os.environ.copy();env['CARGO_INCREMENTAL']='0';env['CARGO_TARGET_DIR']=str(base/'target/read-facade')
for variant,consumer,sparse in variants:
  revision=subprocess.check_output(['git','-C',str(consumer),'rev-parse','HEAD'],text=True).strip()
  assert subprocess.check_output(['git','-C',str(consumer),'status','--porcelain'],text=True)==''
  output=base/'target/browser-storage-wasm'/variant;output.mkdir(parents=True,exist_ok=False)
  command=['cargo','+1.95.0','build','-p','icelines-wasm','--target','wasm32-unknown-unknown','--profile','browser-release','--locked','-j','1']
  if sparse:command+=['--features','sparse-storage']
  with (output/'build.log').open('wb') as stream: result=subprocess.run(command,cwd=consumer,env=env,stdout=stream,stderr=subprocess.STDOUT)
  if result.returncode:raise RuntimeError(f'{variant} build failed; raw log preserved')
  wasm=base/'target/read-facade/wasm32-unknown-unknown/browser-release/icelines_wasm.wasm'
  subprocess.run([str(bindgen),'--target','nodejs','--out-dir',str(output),str(wasm)],check=True)
  assert subprocess.check_output(['git','-C',str(consumer),'rev-parse','HEAD'],text=True).strip()==revision
  assert subprocess.check_output(['git','-C',str(consumer),'status','--porcelain'],text=True)==''
  meta={'variant':variant,'consumer_revision':revision,'source_clean':True,'profile':'browser-release','features':['sparse-storage'] if sparse else [],'rustc':subprocess.check_output(['rustc','--version'],text=True).strip(),'bindgen':subprocess.check_output([str(bindgen),'--version'],text=True).strip(),'consumer_lock_sha256':hashlib.sha256((consumer/'Cargo.lock').read_bytes()).hexdigest(),'raw_wasm_sha256':hashlib.sha256(wasm.read_bytes()).hexdigest(),'bound_wasm_sha256':hashlib.sha256((output/'icelines_wasm_bg.wasm').read_bytes()).hexdigest(),'bound_wasm_bytes':(output/'icelines_wasm_bg.wasm').stat().st_size,'javascript_sha256':hashlib.sha256((output/'icelines_wasm.js').read_bytes()).hexdigest(),'command':command}
  (output/'build.json').write_text(json.dumps(meta,indent=2)+'\n',encoding='utf-8',newline='\n')
  print(json.dumps(meta),flush=True)
