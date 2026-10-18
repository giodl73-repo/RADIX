const fs=require('node:fs'), path=require('node:path'), assert=require('node:assert/strict');
const hash=x=>require('node:crypto').createHash('sha256').update(x).digest('hex');
const [leftPkg,rightPkg,corpus,requestReport,output]=process.argv.slice(2);
assert(!fs.existsSync(output));
const leftBinding=require(path.resolve(leftPkg,'icelines_wasm.js'));
const rightBinding=require(path.resolve(rightPkg,'icelines_wasm.js'));
const engines=[new leftBinding.BrowserEngine(),new rightBinding.BrowserEngine()];
const requests=JSON.parse(fs.readFileSync(requestReport)).queries;
const catalogBytes=fs.readFileSync(path.join(corpus,'catalog.json'));
const expected=JSON.parse(fs.readFileSync(requestReport));assert.equal(hash(catalogBytes),expected.catalog_sha256);
const catalog=JSON.parse(catalogBytes);
const buffers=catalog.packages.map(p=>{
  const bytes=fs.readFileSync(path.join(corpus,p.url));
  assert.equal(bytes.length,p.bytes);assert.equal(hash(bytes),p.sha256);return bytes;
});
let queryResults=0, playerDetails=0, states=0;
function compareState() {
  const [a,b]=engines;
  assert.equal(a.resident_revisions(),b.resident_revisions());
  assert.equal(a.package_metadata(),b.package_metadata());
  assert(Buffer.from(a.export_package()).equals(Buffer.from(b.export_package())));
  const ids=new Set();
  for(const request of requests) {
    const q=JSON.stringify(request), original=a.query(q), sparse=b.query(q);
    assert.equal(original,sparse,'complete query JSON'); queryResults++;
    JSON.parse(original).rows.forEach(row=>ids.add(row.player_id));
  }
  for(const id of [...ids].sort((a,b)=>a-b)) {
    assert.equal(a.player_detail(id),b.player_detail(id),'complete player-detail JSON'); playerDetails++;
  }
  states++;
}
for(const bytes of buffers) {assert.equal(engines[0].load_package(bytes),engines[1].load_package(bytes));compareState();}
for(let i=0;i<2;i++) {
  const p=JSON.parse(buffers[i]);p.source=`miser-local-import-${i+1}`;
  const bytes=Buffer.from(JSON.stringify(p));
  assert.equal(engines[0].load_package(bytes),engines[1].load_package(bytes));compareState();
}
function completeSnapshot(engine) {
  const rows=requests.map(q=>engine.query(JSON.stringify(q)));
  const ids=new Set(rows.flatMap(raw=>JSON.parse(raw).rows.map(r=>r.player_id)));
  return [engine.package_metadata(),engine.resident_revisions(),Buffer.from(engine.export_package()).toString('base64'),...rows,...[...ids].sort((a,b)=>a-b).map(id=>engine.player_detail(id))];
}
for(const engine of engines) {
  const before=completeSnapshot(engine);
  assert.throws(()=>engine.load_package(Buffer.from('{broken')));
  assert.deepEqual(completeSnapshot(engine),before,'complete failed-refresh preservation');
}
const resident=JSON.parse(engines[0].resident_revisions());assert.equal(resident.length,8);
engines.forEach(e=>e.select_resident(resident[0]));compareState();
engines.forEach(e=>e.free());
const report={experiment:'MISER-EXP-010',scope:'direct full-output byte/string comparison of actual original/sparse WASM engines; no memory measurement',states,query_results_compared:queryResults,player_details_compared:playerDetails,canonical_exports_compared:states,metadata_and_resident_sequences_compared:states,invalid_refresh_preserved:true,complete_output_comparison:true};
fs.writeFileSync(output,JSON.stringify(report,null,2)+'\n',{flag:'wx'});console.log(JSON.stringify(report));
