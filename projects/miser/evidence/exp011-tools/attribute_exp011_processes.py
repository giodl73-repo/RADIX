from pathlib import Path
import json,collections
root=Path.cwd();loc=json.loads((root/'target/exp011-diagnostic-location.json').read_text(encoding='utf-8'))
report=json.loads(Path(loc['source_report']).read_text(encoding='utf-8'));samples=json.loads(Path(loc['source_trace']).read_text(encoding='utf-8'))
rows=[]
for phase,snapshot in [('diagnostic_before_gc','before'),('diagnostic_main_gc','after_main_gc'),('diagnostic_worker_gc','after_worker_gc')]:
    types={p['id']:p['type'] for p in report['diagnostics'][snapshot]['process_types']}
    sample=next(s for s in reversed(samples) if s['phase']==phase)
    groups=collections.defaultdict(int)
    for p in sample['processes']:groups[types.get(p['id'],'unmapped')]+=p['private_bytes']
    assert sum(groups.values())==sum(p['private_bytes'] for p in sample['processes'])
    rows.append({'phase':phase,'sample_elapsed_ms':sample['elapsed_ms'],'private_bytes_by_cdp_type':dict(groups),'total_private_bytes':sum(groups.values())})
result={'experiment':'MISER-EXP-011','scope':'Separate sparse diagnostic; last sample per phase grouped by CDP process IDs at that phase snapshot. Roles do not identify individual JS heaps; unmatched child processes retained as unmapped. Times are not exactly simultaneous with CDP snapshots.','phases':rows,'observation':'GPU approximately99MiB before collection versus14.25MiB WASM capacity. All renderers together approximately192MiB before main GC, approximately155MiB after worker GC. Neither category is interchangeable with live Rust allocation.'}
(root/'evidence/exp011-process-attribution.json').write_text(json.dumps(result,indent=2)+'\n',encoding='utf-8',newline='\n')
print(json.dumps(rows,indent=2))
