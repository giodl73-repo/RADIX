from pathlib import Path
import subprocess,json
corpus=r'C:/Users/giodl/.codex/worktrees/browser-wasm/icelines/target/wasm-validation-75e6ba97'
assert Path('target/exp010-wasm-control-001.json').exists()
for variant,pkg,i in [('sparse','sparse-recovery',1),('sparse','sparse-recovery',2),('control','control',2)]:
    output=f'target/exp010-wasm-{variant}-{i:03}.json';assert not Path(output).exists()
    with Path(f'target/exp010-wasm-{variant}-{i:03}.log').open('xb') as stream:
        result=subprocess.run(['node','target/replay_browser_storage.cjs',f'target/browser-storage-wasm/{pkg}',corpus,'target/exp010-control-001.json',output],stdout=stream,stderr=subprocess.STDOUT)
    if result.returncode:raise RuntimeError(f'{variant} failed; log preserved')
    report=json.loads(Path(output).read_text(encoding='utf-8'));print(f'{variant} {i}: {report["highwater_bytes"]} bytes',flush=True)
reports={v:[json.loads(Path(f'target/exp010-wasm-{v}-{i:03}.json').read_text(encoding='utf-8')) for i in [1,2]] for v in ['control','sparse']}
reference=reports['control'][0]
native=json.loads(Path('target/exp010-control-001.json').read_text(encoding='utf-8'))
for variant,samples in reports.items():
    for report in samples:
        assert report['states']==reference['states']
        assert report['queries']==reference['queries']
        assert report['states'][:75]==native['states'][:75]
        assert report['highwater_bytes']==samples[0]['highwater_bytes']
summary={'experiment':'MISER-EXP-010','scope':'actual browser-release WASM under Node22; linear-memory capacity highwater, not browser RSS/live allocations','fresh_process_order':['control001','sparse001','sparse002','control002'],'complete_semantic_parity':True,'native_wasm_original_package_states_equal':75,'import_boundary':'Import JSON object ordering differs between Rust Value and JS. Compare original and sparse imports within each platform; import raw revision hashes are not required to match across platforms.','variants':{v:{'highwater_bytes':samples[0]['highwater_bytes'],'startup_bytes':samples[0]['checkpoints'][0]['bytes'],'first_eight_bytes':next(x['bytes'] for x in samples[0]['checkpoints'] if x['stage']=='package-8-queried'),'samples':len(samples)} for v,samples in reports.items()}}
Path('target/exp010-wasm-summary.json').write_text(json.dumps(summary,indent=2)+'\n',encoding='utf-8',newline='\n');print(json.dumps(summary,indent=2))
