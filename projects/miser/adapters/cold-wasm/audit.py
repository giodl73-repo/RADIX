"""Independent byte custody plus actual-report rejection/budget tests (fresh paths)."""
from pathlib import Path
import copy, hashlib, json, shutil, subprocess, sys

reports, builds, native, fixtures, out = map(lambda p: Path(p).resolve(), sys.argv[1:])
out.mkdir()
sha = lambda p: hashlib.sha256(p.read_bytes()).hexdigest()
read = lambda p: json.loads(p.read_text(encoding='utf-8'))
write = lambda p, v: p.write_text(json.dumps(v, indent=2)+'\n', encoding='utf-8')
oracle = read(native)
assert len(oracle['semantics']['states']) == 95
assert all(len(oracle[m]['switches']) == 16 for m in ['first_eight','all75'])
assert len(read(fixtures/'queries.json')) == 20
for i in range(2):
    expected = next(s for s in oracle['semantics']['states'] if s['stage']==f'import-{i}')['semantics']['resident'][-1]
    assert sha(fixtures/f'import-{i}.json') == expected
identities=[]
for path in sorted(reports.glob('*.json')):
    r=read(path); b=read(builds/r['variant']/'build.json'); web=builds/r['variant']/'web'
    assert sha(web/'icelines_wasm_bg.wasm') == r['actual_wasm_sha256'] == b['targets']['web']['wasm_sha256']
    assert sha(web/'icelines_wasm.js') == r['generated_javascript_sha256'] == b['targets']['web']['javascript_sha256']
    assert sha(path.with_name(path.stem+'-instance')/'icelines_wasm.mjs') == r['loaded_browser_javascript_sha256'] == r['generated_javascript_sha256']
    assert sha(native)==r['native_reference_sha256'] and sha(fixtures/'queries.json')==r['queries_sha256']
    identities.append({'report':path.name,'sha256':sha(path),'wasm_sha256':r['actual_wasm_sha256']})
assert len(identities)==36
scratch=out/'reports'; scratch.mkdir()
for p in reports.glob('*.json'): shutil.copyfile(p,scratch/p.name)
binary=Path('target/debug/examples/wasm_cold.exe').resolve()
def check(label, filename, mutate, reject=True, flag=None):
    original=read(reports/filename); changed=copy.deepcopy(original); mutate(changed)
    write(scratch/filename,changed); write(out/(label+'-input.json'),changed)
    p=subprocess.run([str(binary),str(scratch),str(native),str(builds)],capture_output=True)
    (out/(label+'.stdout')).write_bytes(p.stdout); (out/(label+'.stderr')).write_bytes(p.stderr)
    write(scratch/filename,original)
    if reject: assert p.returncode != 0, label
    else:
        assert p.returncode==0,label
        result=json.loads(p.stdout)
        assert flag(result),label
    outcomes.append({'case':label,'exit_code':p.returncode,'rejection_expected':reject,'passed':True})
outcomes=[]
life='default-warm-lifecycle-r1.json'; window='sparse-cold-first_eight-r1.json'
for label,key,value in [('wrong-bytecode','actual_wasm_sha256','0'*64),('rewritten-binding','loaded_browser_javascript_sha256','0'*64),('wrong-native-identity','native_reference_sha256','0'*64),('wrong-queries','queries_sha256','0'*64),('wrong-variant','variant','sparse-warm'),('incomplete','complete',False)]:
    check(label,life,lambda r,k=key,v=value:r.__setitem__(k,v))
check('missing-state',life,lambda r:r['states'].pop())
check('changed-import',life,lambda r:next(s for s in r['states'] if s['stage']=='import-0')['semantics'].__setitem__('export_sha256','0'*64))
check('missing-phase',window,lambda r:r['checkpoints'].pop())
check('unaligned',window,lambda r:r['checkpoints'][0].__setitem__('bytes',1))
check('decreasing',window,lambda r:r['checkpoints'][0].__setitem__('bytes',r['highwater_bytes']+65536))
check('free-shrink',window,lambda r:r.__setitem__('after_free_bytes',0))
check('false-highwater',window,lambda r:r.__setitem__('highwater_bytes',r['highwater_bytes']+65536))
check('wrong-query-result',window,lambda r:r['switches'][0].__setitem__('query_results_sha256',[0]*32))
check('missing-selection',window,lambda r:r['switches'].pop())
check('negative-time',window,lambda r:r['switches'][0].__setitem__('elapsed_ns',-1))
def lose_memory(r):
    size=read(reports/'sparse-warm-first_eight-r1.json')['highwater_bytes']
    for c in r['checkpoints']:c['bytes']=size
    for s in r['switches']:s['before_bytes']=size;s['after_bytes']=size
    for k in ['highwater_bytes','before_free_bytes','after_free_bytes']:r[k]=size
check('simulated-memory-loss',window,lose_memory,False,lambda r:not r['wasm']['sparse']['first_eight']['all_paired20_percent_pass'])
def slow(r,count,ns):
    for s in r['switches'][:count]:s['elapsed_ns']=ns
check('simulated-p95-loss',window,lambda r:slow(r,3,101_000_000),False,lambda r:r['wasm']['sparse']['first_eight']['selection_elapsed']['p95_ms']>100 and not r['wasm']['sparse']['first_eight']['selection_elapsed']['native_style_node_screen_pass'])
check('simulated-max-loss',window,lambda r:slow(r,1,251_000_000),False,lambda r:r['wasm']['sparse']['first_eight']['selection_elapsed']['max_ms']>250 and not r['wasm']['sparse']['first_eight']['selection_elapsed']['native_style_node_screen_pass'])
guards=[]
pkg=out/'guard-package';shutil.copytree(builds/'default-warm',pkg)
corpus=Path('target/exp018-artifacts/restored').resolve()
def guard(label,mode,output):
    p=subprocess.run(['node','adapters/cold-wasm/replay.mjs',str(pkg/'web'),str(corpus),str(native),str(fixtures),mode,str(output)],capture_output=True)
    (out/(label+'.stdout')).write_bytes(p.stdout);(out/(label+'.stderr')).write_bytes(p.stderr)
    assert p.returncode!=0,label
    guards.append({'case':label,'exit_code':p.returncode,'passed':True})
guard('producer-overwrite','lifecycle',reports/life)
guard('producer-invalid-mode','unknown',out/'invalid-mode.json')
for filename,label in [('icelines_wasm.js','producer-js-tamper'),('icelines_wasm_bg.wasm','producer-wasm-tamper')]:
    p=pkg/'web'/filename;original=p.read_bytes();p.write_bytes(original+b' ')
    guard(label,'lifecycle',out/(label+'.json'));p.write_bytes(original)
write(out/'audit.json',{'experiment':'MISER-EXP-025','actual_byte_custody':identities,'negative_cases':outcomes,'producer_guards':guards,'scope':'Mutants are synthetic corruptions/budget excursions of actual captures, never measurements.'})
print(json.dumps({'byte_custody_reports':len(identities),'rejections':16,'valid_budget_failures':3,'producer_guards':4,'passed':True}))
