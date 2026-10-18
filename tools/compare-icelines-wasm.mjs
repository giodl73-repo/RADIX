// Execute real distributed bindings in fresh Node processes. This measures WASM
// linear memory, never process/browser memory. Rust owns all engine operations.
import assert from 'node:assert/strict';
import {readFile,writeFile,stat} from 'node:fs/promises';
import {resolve,sep} from 'node:path';
import {pathToFileURL,fileURLToPath} from 'node:url';
import {createHash} from 'node:crypto';
import {spawnSync} from 'node:child_process';
const sha=bytes=>createHash('sha256').update(bytes).digest('hex');
const args=process.argv.slice(2);
const catalogHash='8d18e4e646d40197bde3048a0d1b3c8dffa7258aeb6d921ebd237088f542dab6';
if(args[0]==='--sample') {
  const artifact=resolve(args[1]),corpus=resolve(args[2]);
  const catalogBytes=await readFile(resolve(corpus,'catalog.json'));
  assert.equal(sha(catalogBytes),catalogHash);
  const catalog=JSON.parse(catalogBytes);assert.equal(catalog.packages.length,75);
  const wasmBytes=await readFile(resolve(artifact,'pkg/icelines_wasm_bg.wasm'));
  const jsBytes=await readFile(resolve(artifact,'pkg/icelines_wasm.js'));
  const bindings=await import(pathToFileURL(resolve(artifact,'pkg/icelines_wasm.js')));
  const wasm=await bindings.default({module_or_path:wasmBytes});
  const engine=new bindings.BrowserEngine();
  const observations=[];
  const startMemory=wasm.memory.buffer.byteLength;
  try {
    for(const entry of catalog.packages) {
      const path=resolve(corpus,entry.url);assert.ok(path.startsWith(corpus+sep));
      const bytes=await readFile(path);assert.equal(bytes.length,entry.bytes);assert.equal(sha(bytes),entry.sha256);
      const revision=engine.load_package(bytes);assert.equal(revision,entry.sha256);
      const results=[];
      for(const goalies of [false,true]) results.push(JSON.parse(engine.query(JSON.stringify({
        filter:'',sort:goalies?'wins':'points',goalies,minimum_games:0,today:'2026-10-17'
      }))));
      const exported=engine.export_package();
      observations.push({id:entry.id,revision,canonical_export_sha256:sha(exported),
        query_results_sha256:sha(JSON.stringify(results)),linear_bytes:wasm.memory.buffer.byteLength});
    }
    const resident=JSON.parse(engine.resident_revisions());assert.equal(resident.length,8);
    console.log(JSON.stringify({wasm_sha256:sha(wasmBytes),bindings_sha256:sha(jsBytes),node:process.version,
      build_info:JSON.parse(await readFile(resolve(artifact,'build-info.json'),'utf8')),
      start_linear_bytes:startMemory,final_linear_bytes:wasm.memory.buffer.byteLength,resident,observations}));
  } finally {engine.free();}
} else {
  if(args.length!==5) throw new Error('usage: CONTROL_DIST CANDIDATE_DIST CORPUS REPS NEW_OUTPUT.json');
  const [control,candidate,corpus,repsText,output]=args,reps=Number(repsText);
  assert.ok(Number.isInteger(reps)&&reps>=2&&reps<=10);
  assert.equal(await stat(output).then(()=>true,()=>false),false,'output exists');
  const samples=[];
  for(let round=0;round<reps;round++) {
    for(const variant of round%2===0?['control','candidate']:['candidate','control']) {
      const child=spawnSync(process.execPath,[fileURLToPath(import.meta.url),'--sample',variant==='control'?control:candidate,corpus],
        {encoding:'utf8',maxBuffer:16*1024*1024});
      if(child.status!==0) throw new Error(child.stderr||String(child.error));
      samples.push({variant,...JSON.parse(child.stdout)});
    }
  }
  const semantics=s=>s.observations.map(({linear_bytes,...rest})=>rest);
  for(const sample of samples) assert.deepEqual(semantics(sample),semantics(samples[0]),'actual WASM revision/export/query mismatch');
  const report={schema_version:1,experiment:'MISER-EXP-003',scope:'actual-distributed-wasm-linear-memory',
    catalog_sha256:catalogHash,repetitions:reps,semantic_packages:75,samples,
    limits:['Node-hosted WASM, not browser/process memory','75 natural-order loads with query/export allocations; no archive/restart/browser acceptance',
      'linear memory is an allocator high-water capacity and does not measure live requested bytes','no forced GC or budget changes']};
  await writeFile(output,JSON.stringify(report,null,2)+'\n',{flag:'wx'});
  console.log(`WASM parity passed on 75 packages across ${samples.length} fresh processes; saved ${output}`);
}
