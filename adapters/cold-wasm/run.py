from pathlib import Path
import subprocess,json,sys,hashlib
root=Path.cwd();packages=Path(sys.argv[1]).resolve();corpus=Path(sys.argv[2]).resolve();fixtures=Path(sys.argv[3]).resolve();out=Path(sys.argv[4]).resolve();out.mkdir()
assert not subprocess.check_output(['git','status','--porcelain'],text=True).strip();revision=subprocess.check_output(['git','rev-parse','HEAD'],text=True).strip()
reference=root/'target/exp024-reports/default-warm-r1.json';names=['default-warm','default-cold','sparse-warm','sparse-cold'];builds={n:json.loads((packages/n/'build.json').read_text(encoding='utf-8'))for n in names}
orders=[['default-warm','sparse-cold','sparse-warm','default-cold'],['sparse-cold','default-warm','default-cold','sparse-warm'],['default-cold','sparse-warm','default-warm','sparse-cold']]
meta={'experiment':'MISER-EXP-025','completed':False,'producer_source':revision,'native_reference_sha256':hashlib.sha256(reference.read_bytes()).hexdigest(),'query_fixture_sha256':hashlib.sha256((fixtures/'queries.json').read_bytes()).hexdigest(),'builds':builds,'orders':orders,'reports':[]};provenance=out.parent/'exp025-run-provenance.json';assert not provenance.exists()
for repetition,order in enumerate(orders,1):
 for variant in order:
  for mode in ['lifecycle','first_eight','all75']:
   assert not subprocess.check_output(['git','status','--porcelain'],text=True).strip();assert subprocess.check_output(['git','rev-parse','HEAD'],text=True).strip()==revision
   for name,key in [('icelines_wasm.js','javascript_sha256'),('icelines_wasm_bg.wasm','wasm_sha256')]:assert hashlib.sha256((packages/variant/'web'/name).read_bytes()).hexdigest()==builds[variant]['targets']['web'][key]
   name=f'{variant}-{mode}-r{repetition}';report=out/(name+'.json');assert not report.exists()
   with (out/(name+'.log')).open('xb')as log:p=subprocess.run(['node','adapters/cold-wasm/replay.mjs',str(packages/variant/'web'),str(corpus),str(reference),str(fixtures),mode,str(report)],stdout=log,stderr=subprocess.STDOUT)
   if p.returncode:raise RuntimeError(name+' failed; preserve log/instance')
   meta['reports'].append(report.name);provenance.write_text(json.dumps(meta,indent=2)+'\n',encoding='utf-8');print(name,flush=True)
meta['completed']=True;provenance.write_text(json.dumps(meta,indent=2)+'\n',encoding='utf-8')
