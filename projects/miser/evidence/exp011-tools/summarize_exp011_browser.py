from pathlib import Path
import json,hashlib,statistics,subprocess
root=Path.cwd();sha=lambda b:hashlib.sha256(b).hexdigest()
locations=json.loads((root/'target/exp011-browser-locations.json').read_text(encoding='utf-8'))
artifacts=json.loads((root/'target/exp011-artifacts/custody.json').read_text(encoding='utf-8'))
results=[]
for loc in locations['runs']:
    p=Path(loc['source_report']);raw=p.read_bytes();assert sha(raw)==loc['report_sha256']
    r=json.loads(raw);assert r['completed'] and len(r['packages'])==75 and len(r['imports'])==2 and len(r['warm_query_ms'])==20
    assert not r['missing_sampled_phases'] and len(r['memory'])==82
    assert max(x['resident_windows'] for x in r['packages'])==8
    assert r['archive']['sha256']=='23ab90d4306c18299ac68d35389bc75edea5ce454765c40b6c66c6248b34d8ca'
    phases={x['phase']:x for x in r['memory']}
    trace=Path(loc['source_trace']).read_bytes();assert sha(trace)==loc['trace_sha256']
    assert r['artifact']['commit']==artifacts['source']
    results.append({'label':loc['label'],'variant':loc['variant'],'browser':r['browser'],'artifact':r['artifact'],'peak_private_bytes':r['sampled_peak_private_bytes'],'peak_working_set_bytes':r['sampled_peak_working_set_bytes'],'target':r['provisional_250_mib_target'],'phases':len(r['memory']),'startup_private_bytes':phases['startup']['peak_private_bytes'],'blank_private_bytes':phases['blank_browser']['peak_private_bytes'],'settled_private_bytes':phases['resident_settled']['last_private_bytes'],'restart_private_bytes':phases['engine_restarted']['last_private_bytes'],'sampler':r['sampling'],'packages':len(r['packages']),'imports':r['imports'],'warm_queries':len(r['warm_query_ms'])})
assert len({x['browser'] for x in results})==1
by_label={x['label']:x for x in results};pairs=[]
for i in [1,2]:
    a,b=by_label[f'default-{i}'],by_label[f'sparse-{i}']
    pairs.append({'pair':i,'default_private_bytes':a['peak_private_bytes'],'sparse_private_bytes':b['peak_private_bytes'],'private_reduction_bytes':a['peak_private_bytes']-b['peak_private_bytes'],'working_set_reduction_bytes':a['peak_working_set_bytes']-b['peak_working_set_bytes']})
summary={'schema_version':1,'experiment':'MISER-EXP-011','scope':'Unchanged actual Windows whole-Chromium process sampler/workload; headless153,1280x800; sampled private and summed working-set bytes are separate metrics','source':artifacts['source'],'producer':locations['producer'],'order':[x['label'] for x in results],'runs':results,'pairs':pairs,'all_four_complete':True,'fixed_target_bytes':250*2**20,'all_private_target_fail':all(not x['target']['sampled_private_bytes_below_target'] for x in results),'all_working_set_target_fail':all(not x['target']['sampled_sum_working_set_below_target'] for x in results),'both_private_pairs_lower':all(x['private_reduction_bytes']>0 for x in pairs),'interpretation':'Two pairs show observed direction only, not a statistical general effect. No baseline subtraction, forced GC, workload reduction or Android extrapolation.'}
(root/'target/exp011-browser-summary.json').write_text(json.dumps(summary,indent=2)+'\n',encoding='utf-8',newline='\n')
print(json.dumps({'runs':[(x['label'],x['peak_private_bytes']/2**20,x['peak_working_set_bytes']/2**20) for x in results],'pairs':pairs,'all_private_target_fail':summary['all_private_target_fail']},indent=2))
