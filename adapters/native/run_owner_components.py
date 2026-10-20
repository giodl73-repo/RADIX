from pathlib import Path
import subprocess,json,hashlib,sys
root=Path.cwd();corpus=Path(sys.argv[1]).resolve();out=Path(sys.argv[2]).resolve();out.mkdir()
revision=subprocess.check_output(['git','rev-parse','HEAD'],text=True).strip()
assert not subprocess.check_output(['git','status','--porcelain'],text=True).strip()
source=json.loads(Path('target/exp023-consumer-v2/probe-source.json').read_text(encoding='utf-8'))
bins={b:root/'target/exp023-bins'/f'{b}.exe' for b in ['default','sparse']}
hashes={b:hashlib.sha256(p.read_bytes()).hexdigest() for b,p in bins.items()}
orders=[ [('default','repositories-first'),('sparse','sources-first'),('sparse','repositories-first'),('default','sources-first')], [('sparse','sources-first'),('default','repositories-first'),('default','sources-first'),('sparse','repositories-first')], [('default','sources-first'),('sparse','repositories-first'),('sparse','sources-first'),('default','repositories-first')] ]
meta={'experiment':'MISER-EXP-023','completed':False,'miser_source':revision,'consumer':source,'binaries':hashes,'rustc':subprocess.check_output(['rustc','+1.95.0','--version'],text=True).strip(),'profile':'debug; incremental0/debug0/jobs1; original consumer lock','fresh_process_order':orders,'completed_reports':[]}
provenance=out.parent/'exp023-run-provenance.json'
assert not provenance.exists()
for repetition,order in enumerate(orders,1):
 for backend,release in order:
  assert not subprocess.check_output(['git','status','--porcelain'],text=True).strip()
  assert subprocess.check_output(['git','rev-parse','HEAD'],text=True).strip()==revision
  assert hashlib.sha256(bins[backend].read_bytes()).hexdigest()==hashes[backend]
  name=f'{backend}-{release}-r{repetition}';report=out/(name+'.json');assert not report.exists()
  with (out/(name+'.log')).open('xb') as log:p=subprocess.run([str(bins[backend]),str(corpus),release,backend,str(report)],stdout=log,stderr=subprocess.STDOUT)
  if p.returncode:raise RuntimeError(f'capture failed:{name}; preserve log')
  meta['completed_reports'].append(report.name);provenance.write_text(json.dumps(meta,indent=2)+'\n',encoding='utf-8');print(name,flush=True)
meta['completed']=True;provenance.write_text(json.dumps(meta,indent=2)+'\n',encoding='utf-8')
