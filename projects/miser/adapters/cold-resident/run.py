from pathlib import Path
import subprocess,hashlib,json,sys
root=Path.cwd();corpus=Path(sys.argv[1]).resolve();out=Path(sys.argv[2]).resolve();out.mkdir()
rev=subprocess.check_output(['git','rev-parse','HEAD'],text=True).strip();assert not subprocess.check_output(['git','status','--porcelain'],text=True).strip()
bins={name:root/'target/exp024-bins-v2'/(name+'.exe') for name in ['default-warm','default-cold','sparse-warm','sparse-cold']}
hashes={n:hashlib.sha256(p.read_bytes()).hexdigest() for n,p in bins.items()}
orders=[['default-warm','sparse-cold','sparse-warm','default-cold'],['sparse-cold','default-warm','default-cold','sparse-warm'],['default-cold','sparse-warm','default-warm','sparse-cold']]
meta={'experiment':'MISER-EXP-024','completed':False,'producer_source':rev,'binaries':hashes,'orders':orders,'source':json.loads(Path('target/exp024-final/source.json').read_text(encoding='utf-8')),'rustc':subprocess.check_output(['rustc','+1.95.0','--version'],text=True).strip(),'profile':'debug; no incremental/debug symbols; one build job; original consumer lock','reports':[]}
provenance=out.parent/'exp024-run-provenance.json';assert not provenance.exists()
for repetition,order in enumerate(orders,1):
 for variant in order:
  assert not subprocess.check_output(['git','status','--porcelain'],text=True).strip();assert subprocess.check_output(['git','rev-parse','HEAD'],text=True).strip()==rev
  assert hashlib.sha256(bins[variant].read_bytes()).hexdigest()==hashes[variant]
  name=f'{variant}-r{repetition}';report=out/(name+'.json');assert not report.exists()
  with (out/(name+'.log')).open('xb') as stream:p=subprocess.run([str(bins[variant]),str(corpus),str(report)],stdout=stream,stderr=subprocess.STDOUT)
  if p.returncode:raise RuntimeError(f'{name} failed; preserve log')
  meta['reports'].append(report.name);provenance.write_text(json.dumps(meta,indent=2)+'\n',encoding='utf-8');print(name,flush=True)
meta['completed']=True;provenance.write_text(json.dumps(meta,indent=2)+'\n',encoding='utf-8')
