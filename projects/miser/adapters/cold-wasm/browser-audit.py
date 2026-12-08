from pathlib import Path
import copy,hashlib,json,re,shutil,subprocess,sys
root=Path.cwd();consumer=Path('C:/Users/giodl/.codex/worktrees/miser-read/icelines')
reports,stage,warm,cold,summary_path,out=map(lambda p:Path(p).resolve(),sys.argv[1:]);out.mkdir()
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
read=lambda p:json.loads(p.read_text(encoding='utf-8'))
write=lambda p,v:p.write_text(json.dumps(v,indent=2)+'\n',encoding='utf-8')
meta=read(stage/'provenance.json');runmeta=read(reports/'provenance.json');assert runmeta['completed']
def filemap(path):return {p.relative_to(path).as_posix():sha(p)for p in path.rglob('*')if p.is_file()}
original=filemap(root/'target/exp018-artifacts/restored');assert original==meta['template']
inventories={}
for variant in ['sparse-warm','sparse-cold']:
 d=stage/variant;assert filemap(d)==meta['variants'][variant]['files']
 changed=[p for p in original if sha(d/p)!=original[p]]
 assert set(changed)=={'pkg/icelines_wasm_bg.wasm','build-info.json','shell-manifest.json','sw.js'}
 sw=(d/'sw.js').read_bytes().decode();m=re.search(r'^const manifest = (.+);\r?$',sw,re.MULTILINE);assert m
 template=(sw[:m.start(1)]+'__SHELL_MANIFEST__'+sw[m.end(1):]).encode()
 assert hashlib.sha256(template).hexdigest()==read(d/'shell-manifest.json')['worker_sha256']
 build=meta['variants'][variant]['wasm_build'];assert sha(d/'pkg/icelines_wasm_bg.wasm')==build['targets']['web']['wasm_sha256']
 assert sha(d/'pkg/icelines_wasm.js')==build['targets']['web']['javascript_sha256']
 script="""import fs from 'node:fs';import {gzipSync} from 'node:zlib';const d=process.argv[1];const m=JSON.parse(fs.readFileSync(d+'/shell-manifest.json'));for(const a of m.assets)if(gzipSync(fs.readFileSync(d+'/'+a.path)).length!==a.gzip_bytes)throw Error(a.path);console.log(JSON.stringify({node:process.version,zlib:process.versions.zlib,assets:m.assets.length}));"""
 compressed=json.loads(subprocess.check_output(['node','--input-type=module','-e',script,str(d)]))
 inventories[variant]={'changed_files':changed,'wasm_sha256':sha(d/'pkg/icelines_wasm_bg.wasm'),'all_other_files_exact':True,'worker_template_exact':True,'original_node_gzip_measurement_verified':compressed}
for p,h in runmeta['dependencies'].items():assert sha(Path(p))==h
original_source=(consumer/'icelines-browser/e2e/memory.mjs').read_text(encoding='utf-8')
actual=(root/'adapters/browser/normal-post-binding.mjs').read_text(encoding='utf-8')
def fragment(s,a,b):return s[s.index(a):s.index(b,s.index(a))]
fragments={
 'launch':next(x for x in original_source.splitlines()if 'browserServer = await chromium.launchServer' in x)==next(x for x in actual.splitlines()if 'browserServer = await chromium.launchServer' in x),
 'context_to_resident_settled':fragment(original_source,'  const context = await browser.newContext',"  phase = 'resident_settled';")==fragment(actual,'  const context = await browser.newContext',"  phase = 'resident_settled';"),
 'restart_stop_and_counters':fragment(original_source,"  phase = 'engine_restarted';",'  report.completed = true;')==fragment(actual,"  phase = 'engine_restarted';",'  report.completed = true;')}
assert all(fragments.values())
scratch=out/'reports';scratch.mkdir()
for dirname in ['1-sparse-warm','2-sparse-cold','3-sparse-cold','4-sparse-warm']:
 (scratch/dirname).mkdir()
 for filename in ['report.json','samples.json']:shutil.copyfile(reports/dirname/filename,scratch/dirname/filename)
shutil.copyfile(reports/'provenance.json',scratch/'provenance.json')
exe=root/'target/debug/examples/cold_browser.exe';outcomes=[]
def check(label,relative,mutate,reject=True,flag=None):
 p=scratch/relative;original=read(p);v=copy.deepcopy(original);mutate(v);write(p,v);write(out/(label+'-input.json'),v)
 child=subprocess.run([str(exe),str(scratch),str(stage),str(warm),str(cold)],capture_output=True)
 (out/(label+'.stdout')).write_bytes(child.stdout);(out/(label+'.stderr')).write_bytes(child.stderr);write(p,original)
 if reject:assert child.returncode!=0,label
 else:assert child.returncode==0 and flag(json.loads(child.stdout)),label
 outcomes.append({'case':label,'rejection_expected':reject,'exit_code':child.returncode,'passed':True})
r='1-sparse-warm/report.json'
for label,key,value in [('incomplete','completed',False),('wrong-browser','browser','154.0'),('missing-phases','missing_sampled_phases',['warm_query']),('wrong-source','source_workload_sha256','0'*64),('wrong-archive','archive',{'sha256':'0'*64})]:check(label,r,lambda v,k=key,x=value:v.__setitem__(k,x))
check('wrong-order','provenance.json',lambda v:v.__setitem__('order',['sparse-cold']*4))
check('wrong-package',r,lambda v:v['packages'][0].__setitem__('rows',0))
check('missing-resident',r,lambda v:v['packages'][10].__setitem__('resident_windows',7))
check('wrong-sampler',r,lambda v:v['sampling'].__setitem__('requested_interval_ms',200))
check('forged-budget',r,lambda v:v['provisional_250_mib_target'].__setitem__('sampled_private_bytes_below_target',True))
check('negative-timing',r,lambda v:v['warm_query_ms'].__setitem__(0,-1))
check('hidden-process-bytes','1-sparse-warm/samples.json',lambda v:v[0]['processes'][0].__setitem__('private_bytes',2**60))
check('duplicate-pid','1-sparse-warm/samples.json',lambda v:v[0]['processes'].append(v[0]['processes'][0]))
check('simulated-query-budget-loss',r,lambda v:v['warm_query_ms'].__setitem__(0,501),False,lambda v:not v['runs'][0]['all20_warm_queries_500ms_pass'])
summary=read(summary_path)
write(out/'audit.json',{'experiment':'MISER-EXP-026','staging_inventories':inventories,'unchanged_source_fragments':fragments,'negative_cases':outcomes,'actual_250_mib_flags':[{k:r[k]for k in ['directory','private_250_mib_pass','working_set_250_mib_pass']}for r in summary['runs']],'scope':'Synthetic mutations are checker tests, not browser captures; unchanged source and actual byte custody independently checked.'})
print(json.dumps({'custody':True,'source_fragments':True,'rejections':13,'valid_query_budget_failure':1,'passed':True}))
