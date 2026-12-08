from pathlib import Path
import subprocess,json,re,hashlib
root=Path.cwd();consumer=Path(r'C:/Users/giodl/.codex/worktrees/miser-read/icelines')
assert (root/'target/exp011-browser-locations.json').exists(),'Complete the normal ABBA series before diagnostic intervention'
command=['node','icelines-browser/e2e/memory.mjs','--artifact',str(root/'target/exp011-artifacts/sparse'),'--archive',r'C:/src/icelines/target/browser-releases/data-20242025.tar.gz','--diagnose-gc']
log=root/'target/exp011-sparse-diagnostic.log'
with log.open('xb') as stream:result=subprocess.run(command,cwd=consumer,stdout=stream,stderr=subprocess.STDOUT)
text=log.read_text(encoding='utf-8');paths=re.findall(r'Memory report: (.+)',text)
assert paths,log
p=Path(paths[-1].strip());data=p.read_bytes();r=json.loads(data)
loc={'label':'sparse-diagnostic','source_report':str(p),'source_trace':str(p.parent/'samples.json'),'report_sha256':hashlib.sha256(data).hexdigest(),'trace_sha256':hashlib.sha256((p.parent/'samples.json').read_bytes()).hexdigest(),'exit_code':result.returncode,'command':command,'boundary':'Separate attribution run after four normal runs; forced main/worker GC and post-GC restart are diagnostic only, never used to claim250MiB acceptance.'}
(root/'target/exp011-diagnostic-location.json').write_text(json.dumps(loc,indent=2)+'\n',encoding='utf-8',newline='\n')
assert result.returncode==0 and r['completed'],(r.get('error'),log)
assert r['diagnostics']['before'] and r['diagnostics']['after_worker_gc']
print(json.dumps(r['diagnostics'],indent=2))
