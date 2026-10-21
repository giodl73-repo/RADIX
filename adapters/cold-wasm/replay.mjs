// Exact browser web bindings/WASM bytes, one fresh Node process/instance per scope.
import fs from 'node:fs';
import path from 'node:path';
import assert from 'node:assert/strict';
import crypto from 'node:crypto';
import {performance} from 'node:perf_hooks';
import {pathToFileURL} from 'node:url';
const [pkg,corpus,nativePath,fixtures,mode,output]=process.argv.slice(2);
assert(['lifecycle','first_eight','all75'].includes(mode));assert(!fs.existsSync(output));assert(!process.env.NODE_OPTIONS,'Unset NODE_OPTIONS for this isolated capture');
const hash=b=>crypto.createHash('sha256').update(b).digest('hex');
const read=p=>JSON.parse(fs.readFileSync(p,'utf8'));
const native=read(nativePath),queries=read(path.join(fixtures,'queries.json'));assert.equal(queries.length,20);
const meta=read(path.join(pkg,'..','build.json'));
const generated=fs.readFileSync(path.join(pkg,'icelines_wasm.js'),'utf8');assert.equal(hash(generated),meta.targets.web.javascript_sha256);
const wasmBytes=fs.readFileSync(path.join(pkg,'icelines_wasm_bg.wasm'));assert.equal(hash(wasmBytes),meta.targets.web.wasm_sha256);
const dir=output.replace(/\.json$/,'-instance');fs.mkdirSync(dir);const modulePath=path.resolve(dir,'icelines_wasm.mjs');fs.writeFileSync(modulePath,generated,{flag:'wx'});
const binding=await import(pathToFileURL(modulePath).href);
const initialized=await binding.default({module_or_path:wasmBytes});assert(initialized.memory instanceof WebAssembly.Memory);
const memory=()=>initialized.memory.buffer.byteLength;
const catalogBytes=fs.readFileSync(path.join(corpus,'catalog.json'));assert.equal(hash(catalogBytes),'77114344188704af8d1752feffdb0d8ae10ab01234869f1e12903f0a5cfbb206');const catalog=JSON.parse(catalogBytes);assert.equal(catalog.packages.length,75);
const buffers=catalog.packages.map(e=>{const p=path.resolve(corpus,e.url);assert(p.startsWith(path.resolve(corpus)+path.sep));const b=fs.readFileSync(p);assert.equal(hash(b),e.sha256);assert.equal(b.length,e.bytes);return b;});
const checkpoints=[{stage:'startup',bytes:memory()}],states=[],switches=[];let nativeValidated=0;
const point=stage=>checkpoints.push({stage,bytes:memory()});
const engine=new binding.BrowserEngine();
function semantics(){const digest=crypto.createHash('sha256'),counts=[],ids=new Set();for(const q of queries){const raw=engine.query(JSON.stringify(q));digest.update(raw);const r=JSON.parse(raw);counts.push(r.rows.length);r.rows.forEach(x=>ids.add(x.player_id));}const details=crypto.createHash('sha256');for(const id of [...ids].sort((a,b)=>a-b))details.update(engine.player_detail(id));return {metadata_sha256:hash(engine.package_metadata()),player_detail_count:ids.size,player_details_sha256:details.digest('hex'),export_sha256:hash(engine.export_package()),query_results_sha256:digest.digest('hex'),query_row_counts:counts,resident:JSON.parse(engine.resident_revisions())};}
function record(stage){const state={stage,semantics:semantics()};assert.deepEqual(state,native.semantics.states[states.length],`native complete state ${stage}`);states.push(state);nativeValidated++;point(stage+'-complete');}
function load(bytes,stage){assert.equal(engine.load_package(bytes),hash(bytes));point(stage+'-loaded');record(stage);}
function rejected(action){let threw=false;try{action();}catch{threw=true;}assert(threw,'expected engine rejection');}
if(mode==='lifecycle'){
 buffers.forEach((b,i)=>load(b,`load-${i}`));const keys=JSON.parse(engine.resident_revisions());assert.equal(keys.length,8);
 for(let cycle=0;cycle<2;cycle++)for(let i=0;i<keys.length;i++){engine.select_resident(keys[i]);point(`select-${cycle}-${i}-selected`);record(`select-${cycle}-${i}`);}
 const before=semantics();rejected(()=>engine.select_resident(hash(buffers[0])));assert.deepEqual(semantics(),before);
 for(let i=0;i<2;i++){const b=fs.readFileSync(path.join(fixtures,`import-${i}.json`));const expected=native.semantics.states.find(s=>s.stage===`import-${i}`).semantics.resident.at(-1);assert.equal(hash(b),expected,'exact native import bytes');load(b,`import-${i}`);}
 const stable=semantics();for(const b of [Buffer.from('['),fs.readFileSync(path.join(fixtures,'invalid-schema.json')),fs.readFileSync(path.join(fixtures,'invalid-source.json'))]){rejected(()=>engine.load_package(b));assert.deepEqual(semantics(),stable);point('rejected-refresh');}
 const finalKeys=JSON.parse(engine.resident_revisions());engine.unload_active();rejected(()=>engine.query(JSON.stringify(queries[0])));const unloaded={stage:'unload',residents:JSON.parse(engine.resident_revisions())};assert.deepEqual(unloaded,native.semantics.states[states.length]);states.push(unloaded);point('unload');
 engine.select_resident(finalKeys[0]);record('select-after-unload');assert.equal(states.length,95);assert.equal(nativeValidated,94);
}else{
 const count=mode==='first_eight'?8:75;for(let i=0;i<count;i++){assert.equal(engine.load_package(buffers[i]),hash(buffers[i]));point(`load-${i}`);}
 const keys=JSON.parse(engine.resident_revisions());assert.equal(keys.length,8);const expected=native[mode].switches;
 for(let i=0;i<16;i++){const before=memory(),tick=performance.now();engine.select_resident(keys[i%8]);const elapsedNs=Math.round((performance.now()-tick)*1e6);const after=memory();point(`select-${i}`);const digest=crypto.createHash('sha256');for(const q of queries)digest.update(engine.query(JSON.stringify(q)));const bytes=[...digest.digest()];assert.deepEqual(bytes,expected[i].query_results_sha256,`native switch queries ${i}`);switches.push({key_index:i%8,elapsed_ns:elapsedNs,before_bytes:before,after_bytes:after,query_results_sha256:bytes});point(`select-${i}-queried`);}
}
const beforeFree=memory();engine.free();point('engine-free');
const report={experiment:'MISER-EXP-025',variant:meta.variant,mode,node:process.version,v8:process.versions.v8,exec_argv:process.execArgv,actual_wasm_sha256:hash(wasmBytes),generated_javascript_sha256:hash(generated),loaded_browser_javascript_sha256:hash(fs.readFileSync(modulePath)),native_reference_sha256:hash(fs.readFileSync(nativePath)),exact_web_binding:true,catalog_sha256:hash(catalogBytes),queries_sha256:hash(fs.readFileSync(path.join(fixtures,'queries.json'))),states,native_validated_active_states:nativeValidated,switches,checkpoints,highwater_bytes:Math.max(...checkpoints.map(p=>p.bytes)),before_free_bytes:beforeFree,after_free_bytes:memory(),complete:true,scope:'One fresh Node process/WASM instance per scope; visible linear-memory capacity and elapsed JS-to-WASM selection time. Not live requested bytes, process RSS, browser/Android or native CPU ticks.'};
fs.writeFileSync(output,JSON.stringify(report,null,2)+'\n',{flag:'wx'});console.log(JSON.stringify({output,mode,states:states.length,highwater_bytes:report.highwater_bytes}));
