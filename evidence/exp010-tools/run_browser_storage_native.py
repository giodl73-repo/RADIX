from pathlib import Path
import subprocess, json, hashlib, statistics
root=Path.cwd(); corpus=Path(r'C:/Users/giodl/.codex/worktrees/browser-wasm/icelines/target/wasm-validation-75e6ba97')
orders=[['control','inline','sparse'],['sparse','inline','control'],['control','sparse','inline']]
reports={name:[] for name in orders[0]}
for round_id,order in enumerate(orders,1):
    for variant in order:
        output=root/f'target/exp010-{variant}-{round_id:03}.json'
        if round_id==1 and variant=='control':
            assert output.exists(), 'The separately launched first control sample must complete first'
        else:
            assert not output.exists()
            exe=root/f'target/read-facade/debug/miser-browser-{variant}.exe'
            with (root/f'target/exp010-{variant}-{round_id:03}.log').open('xb') as stream:
                result=subprocess.run([str(exe),'browser-storage',str(corpus),str(output)],stdout=stream,stderr=subprocess.STDOUT)
            if result.returncode: raise RuntimeError(f'{variant}: failed, retained log')
        report=json.loads(output.read_text(encoding='utf-8'))
        reports[variant].append(report)
        print(f'{variant} round {round_id}: {len(report["states"])} states, retained={report["all_75"]["allocation"]["retained_requested_bytes"]}',flush=True)
reference=reports['control'][0]
for variant, samples in reports.items():
    for report in samples:
        assert report['states']==reference['states'], f'{variant}: semantic drift'
        assert report['queries']==reference['queries']
        for scope in ['first_eight','all_75']:
            assert report[scope]['resident']==reference[scope]['resident']
            assert report[scope]['query_results_sha256']==reference[scope]['query_results_sha256']
            assert report[scope]['query_20']['retained_requested_bytes']==0
summary={'experiment':'MISER-EXP-010','native_complete_semantic_parity':True,'states_per_sample':len(reference['states']),'queries_per_state':len(reference['queries']),'fresh_process_orders':orders,'variants':{}}
for variant,samples in reports.items():
    summary['variants'][variant]={}
    for scope in ['first_eight','all_75']:
        summary['variants'][variant][scope]={}
        for measurement in ['allocation','query_20']:
            summary['variants'][variant][scope][measurement]={key:{'min':min(values),'median':statistics.median(values),'max':max(values)} for key in samples[0][scope][measurement] if not key.startswith('elapsed') and (values:=[sample[scope][measurement][key] for sample in samples])}
Path('target/exp010-native-summary.json').write_text(json.dumps(summary,indent=2)+'\n',encoding='utf-8',newline='\n')
print(json.dumps(summary,indent=2))
