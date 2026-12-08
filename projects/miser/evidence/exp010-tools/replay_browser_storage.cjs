const fs = require('node:fs');
const path = require('node:path');
const crypto = require('node:crypto');
const [pkg, corpus, nativeReport, output] = process.argv.slice(2);
if (fs.existsSync(output)) throw Error('Refusing overwrite');
const hash = x => crypto.createHash('sha256').update(x).digest('hex');
const generated = fs.readFileSync(path.resolve(pkg,'icelines_wasm.js'),'utf8');
const instrumented = generated+'\nmodule.exports.__miser_memory = wasm.memory;\n';
const instrumentedPath = path.resolve(pkg,'miser_memory.cjs');
if(fs.existsSync(instrumentedPath)) {
  if(fs.readFileSync(instrumentedPath,'utf8')!==instrumented) throw Error('Instrumentation changed');
} else fs.writeFileSync(instrumentedPath,instrumented,{flag:'wx'});
const binding = require(instrumentedPath);
if (!(binding.__miser_memory instanceof WebAssembly.Memory)) throw Error('No actual exported WASM memory');
const catalogBytes = fs.readFileSync(path.join(corpus, 'catalog.json'));
const catalog = JSON.parse(catalogBytes);
const expected = JSON.parse(fs.readFileSync(nativeReport));
if (hash(catalogBytes) !== expected.catalog_sha256) throw Error('catalog mismatch');
const queries = expected.queries;
const engine = new binding.BrowserEngine();
const memory = () => binding.__miser_memory.buffer.byteLength;
const checkpoints = [{stage:'startup', bytes:memory()}];
const states = [];
function semantics() {
  const digest = crypto.createHash('sha256');
  const counts = [], ids = new Set();
  for (const query of queries) {
    const raw = engine.query(JSON.stringify(query));
    digest.update(raw);
    const result = JSON.parse(raw);
    counts.push(result.rows.length);
    result.rows.forEach(row => ids.add(row.player_id));
  }
  const details = crypto.createHash('sha256');
  [...ids].sort((a,b)=>a-b).forEach(id=>details.update(engine.player_detail(id)));
  return {metadata_sha256:hash(engine.package_metadata()), player_detail_count:ids.size,
    player_details_sha256:details.digest('hex'), export_sha256:hash(engine.export_package()),
    query_results_sha256:digest.digest('hex'), query_row_counts:counts,
    resident:JSON.parse(engine.resident_revisions())};
}
function load(bytes, stage) {
  const revision = engine.load_package(bytes);
  if (revision !== hash(bytes)) throw Error('revision mismatch');
  checkpoints.push({stage:stage+'-loaded',bytes:memory()});
  states.push({stage,revision,semantics:semantics()});
  checkpoints.push({stage:stage+'-queried',bytes:memory()});
}
const buffers = catalog.packages.map(entry=> {
  const filename = path.resolve(corpus, entry.url);
  if (!filename.startsWith(path.resolve(corpus)+path.sep)) throw Error('invalid path');
  const bytes=fs.readFileSync(filename);
  if (bytes.length!==entry.bytes || hash(bytes)!==entry.sha256) throw Error('input changed');
  return bytes;
});
buffers.forEach((bytes,i)=>load(bytes,`package-${i+1}`));
buffers.slice(0,2).forEach((bytes,i)=> {
  const value=JSON.parse(bytes); value.source=`miser-local-import-${i+1}`;
  load(Buffer.from(JSON.stringify(value)),`local-import-${i+1}`);
});
const before=semantics(); let rejected=false;
try {engine.load_package(Buffer.from('{broken'));} catch {rejected=true;}
if (!rejected || JSON.stringify(before)!==JSON.stringify(semantics())) throw Error('failed refresh changed state');
const resident=JSON.parse(engine.resident_revisions());
if(resident.length!==8) throw Error('wrong resident count');
engine.select_resident(resident[0]);
states.push({stage:'select-resident',revision:resident[0],semantics:semantics()});
checkpoints.push({stage:'select-resident',bytes:memory()});
const report={schema_version:1,experiment:'MISER-EXP-010',scope:'Node actual WASM linear-memory highwater',
  generated_javascript_sha256:hash(generated),instrumented_javascript_sha256:hash(instrumented),
  node:process.version,catalog_sha256:hash(catalogBytes),queries,states,checkpoints,
  highwater_bytes:Math.max(...checkpoints.map(x=>x.bytes)),invalid_refresh_preserved:true,
  boundary:'WASM memory capacity including allocator fragmentation; not live requested bytes, RSS, browser or Android acceptance'};
engine.free();
fs.writeFileSync(output,JSON.stringify(report,null,2)+'\n',{flag:'wx'});
console.log(JSON.stringify({output,highwater_bytes:report.highwater_bytes,states:states.length}));
