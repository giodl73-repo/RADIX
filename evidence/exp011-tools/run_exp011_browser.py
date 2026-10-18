from pathlib import Path
import subprocess,json,re,hashlib,sys
root=Path.cwd();consumer=Path(r'C:/Users/giodl/.codex/worktrees/miser-read/icelines')
artifacts=root/'target/exp011-artifacts';archive=Path(r'C:/src/icelines/target/browser-releases/data-20242025.tar.gz')
sha=lambda b:hashlib.sha256(b).hexdigest()
assert sha(archive.read_bytes())=='23ab90d4306c18299ac68d35389bc75edea5ce454765c40b6c66c6248b34d8ca'
assert subprocess.check_output(['git','status','--porcelain'],text=True)==''
producer=subprocess.check_output(['git','rev-parse','HEAD'],text=True).strip()
outputs=[]
for label,variant in [('default-1','default'),('sparse-1','sparse'),('sparse-2','sparse'),('default-2','default')]:
    log=root/f'target/exp011-browser-r2-{label}.log'
    command=['node','icelines-browser/e2e/memory.mjs','--artifact',str(artifacts/variant),'--archive',str(archive)]
    print(f'Starting {label}',flush=True)
    with log.open('xb') as stream:result=subprocess.run(command,cwd=consumer,stdout=stream,stderr=subprocess.STDOUT)
    text=log.read_text(encoding='utf-8');matches=re.findall(r'Memory report: (.+)',text)
    if not matches:raise RuntimeError(f'{label}: no report; {log}')
    report_path=Path(matches[-1].strip());report=json.loads(report_path.read_text(encoding='utf-8'))
    record={'label':label,'variant':variant,'source_report':str(report_path),'source_trace':str(report_path.parent/'samples.json'),'exit_code':result.returncode,'report_sha256':sha(report_path.read_bytes()),'trace_sha256':sha((report_path.parent/'samples.json').read_bytes()),'producer':producer}
    (root/f'target/exp011-browser-r2-{label}.location.json').write_text(json.dumps(record,indent=2)+'\n',encoding='utf-8',newline='\n')
    outputs.append(record)
    assert result.returncode==0 and report['completed'],(label,report.get('error'),log)
    assert len(report['packages'])==75 and len(report['imports'])==2 and len(report['warm_query_ms'])==20
    assert not report['missing_sampled_phases']
    assert max(x['resident_windows'] for x in report['packages'])==8
    print(f'{label}: private={report["sampled_peak_private_bytes"]/2**20:.3f}MiB WS={report["sampled_peak_working_set_bytes"]/2**20:.3f}MiB complete75/2/20',flush=True)
assert subprocess.check_output(['git','status','--porcelain'],text=True)==''
assert subprocess.check_output(['git','rev-parse','HEAD'],text=True).strip()==producer
(root/'target/exp011-browser-locations.json').write_text(json.dumps({'experiment':'MISER-EXP-011','producer':producer,'runs':outputs},indent=2)+'\n',encoding='utf-8',newline='\n')
