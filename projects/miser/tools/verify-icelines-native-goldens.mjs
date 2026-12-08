// Validate real distributed WASM against retained full native-loader expectations.
import assert from 'node:assert/strict';
import {readFile,writeFile} from 'node:fs/promises';
import {resolve} from 'node:path';
import {pathToFileURL} from 'node:url';
import {createHash} from 'node:crypto';
const [artifact,goldensPath,output]=process.argv.slice(2);
if(!artifact||!goldensPath||!output) throw new Error('usage: ARTIFACT RETAINED_NATIVE_GOLDENS NEW_REPORT');
const sha=bytes=>createHash('sha256').update(bytes).digest('hex');
const root=resolve(artifact),goldensBytes=await readFile(goldensPath),cases=JSON.parse(goldensBytes);
const catalog=JSON.parse(await readFile(resolve(root,'catalog.json'),'utf8'));
const bindings=await import(pathToFileURL(resolve(root,'pkg/icelines_wasm.js')));
const wasmBytes=await readFile(resolve(root,'pkg/icelines_wasm_bg.wasm'));
await bindings.default({module_or_path:wasmBytes});
let comparisons=0,rows=0,empty=0;
for(const kind of ['regular','playoff']) {
  const entry=catalog.packages.find(e=>e.season===20242025&&e.season_type===kind);assert.ok(entry);
  const engine=new bindings.BrowserEngine();
  try {
    assert.equal(engine.load_package(await readFile(resolve(root,entry.url))),entry.sha256);
    for(const expected of cases.filter(c=>c.season_type===kind)) {
      const actual=JSON.parse(engine.query(JSON.stringify(expected.request)));
      for(const key of ['season','season_type','minimum_games']) assert.equal(actual[key],expected[key]);
      assert.deepEqual(actual.rows,expected.rows);
      comparisons++;rows+=actual.rows.length;if(!actual.rows.length) empty++;
    }
  } finally {engine.free();}
}
assert.equal(comparisons,270);assert.ok(rows>10000);assert.ok(empty>0);
const report={schema_version:1,scope:'distributed-wasm-versus-retained-native-loader-goldens',
  native_goldens_sha256:sha(goldensBytes),wasm_sha256:sha(wasmBytes),comparisons,rows,empty,
  build_info:JSON.parse(await readFile(resolve(root,'build-info.json'),'utf8')),
  limit:'Retained native expectations were not regenerated for this check; fresh native loader checks are separate.'};
await writeFile(output,JSON.stringify(report,null,2)+'\n',{flag:'wx'});
console.log(`Verified ${comparisons} native-expectation/WASM cases, ${rows} full rows, ${empty} empty results.`);
