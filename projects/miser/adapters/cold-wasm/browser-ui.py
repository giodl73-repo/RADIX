"""Run existing consumer Chromium acceptance tools against a qualified lab artifact."""
from pathlib import Path
import hashlib,json,shutil,subprocess,sys
consumer=Path('C:/Users/giodl/.codex/worktrees/miser-read/icelines')
artifact,out=map(lambda p:Path(p).resolve(),sys.argv[1:]);out.mkdir()
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
revision=subprocess.check_output(['git','rev-parse','HEAD'],text=True).strip()
assert not subprocess.check_output(['git','status','--porcelain'],text=True).strip()
jobs=[('viewport','viewport-browser-'),('resident-library','resident-library-'),('catalog-context','catalog-context-'),('persisted-catalog-context','persisted-catalog-context-'),('offline-reopen','browser-acceptance-')]
meta={'experiment':'MISER-EXP-026','scope':'Existing consumer UI/real-browser semantics; separate from normal memory captures','analysis_source':revision,'artifact_info_sha256':sha(artifact/'build-info.json'),'completed':False,'checks':[]}
for name,prefix in jobs:
    script=consumer/'icelines-browser/e2e'/(name+'.mjs');before=set((consumer/'target').glob(prefix+'*'));digest=sha(script)
    cmd=['node',str(script),'--artifact',str(artifact)]
    if name=='offline-reopen':cmd+=['--verify-attached-rows']
    with (out/(name+'.log')).open('xb')as log:p=subprocess.run(cmd,stdout=log,stderr=subprocess.STDOUT)
    created=set((consumer/'target').glob(prefix+'*'))-before;assert len(created)==1
    evidence=created.pop();dest=out/name;shutil.copytree(evidence,dest)
    report=json.loads((dest/'report.json').read_text(encoding='utf-8'))
    meta['checks'].append({'name':name,'script_sha256':digest,'command':cmd,'exit_code':p.returncode,'report':str(dest/'report.json'),'verified':report['verified']})
    (out/'provenance.json').write_text(json.dumps(meta,indent=2)+'\n',encoding='utf-8')
    assert p.returncode==0 and report['verified'] is True and sha(script)==digest,name
    print(name+' verified',flush=True)
meta['completed']=True;(out/'provenance.json').write_text(json.dumps(meta,indent=2)+'\n',encoding='utf-8')
