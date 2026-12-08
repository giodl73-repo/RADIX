// Functional-only isolated browser; COOP/COEP enable real SharedArrayBuffer checks.
import {createRequire} from 'node:module';
import {createServer} from 'node:http';
import {readFile,writeFile,stat} from 'node:fs/promises';
import {resolve,sep,extname} from 'node:path';
import {spawnSync} from 'node:child_process';
import {createHash} from 'node:crypto';
const args=process.argv.slice(2), option=k=>args[args.indexOf(k)+1];
const consumer=resolve(option('--consumer')),root=resolve(option('--artifact')),output=resolve(option('--output'));
const baselineCopy=args.includes('--baseline-copy');
const {chromium}=createRequire(resolve(consumer,'icelines-browser/package.json'))('@playwright/test');
const info=JSON.parse(await readFile(resolve(root,'build-info.json'),'utf8')),shell=JSON.parse(await readFile(resolve(root,'shell-manifest.json'),'utf8'));
const check=spawnSync('python',[resolve(consumer,'scripts/verify-browser-artifact.py'),root,info.commit,shell.build],{encoding:'utf8'});
if(check.status!==0)throw new Error(check.stderr||String(check.error));
const report={verified:false,variant:baselineCopy?'original-copy':'view-trial',scope:'Actual-browser digest semantics; COOP/COEP for SharedArrayBuffer. Not normal memory controls.',artifact:JSON.parse(check.stdout)};
let browser,failure;
const server=createServer(async(req,res)=>{try{const prefix='/ICELINES/workbench/',url=new URL(req.url,'http://localhost');if(!url.pathname.startsWith(prefix))throw new Error('outside');const file=resolve(root,decodeURIComponent(url.pathname.slice(prefix.length))||'index.html');if(!file.startsWith(root+sep)||!(await stat(file)).isFile())throw new Error('invalid');res.writeHead(200,{'Content-Type':({'.js':'application/javascript','.html':'text/html','.css':'text/css','.json':'application/json','.wasm':'application/wasm'})[extname(file)]||'application/octet-stream','Cross-Origin-Opener-Policy':'same-origin','Cross-Origin-Embedder-Policy':'require-corp','Cache-Control':'no-store'}).end(await readFile(file));}catch{res.writeHead(404).end();}});
try{
 await new Promise(accept=>server.listen(0,'127.0.0.1',accept));browser=await chromium.launch({channel:'chromium',headless:true});report.browser=browser.version();const page=await browser.newPage();await page.goto(`http://127.0.0.1:${server.address().port}/ICELINES/workbench/`);
 const fixtures=[[],[1,2,3],Array.from(new TextEncoder().encode('Slafkovský'))].map(b=>createHash('sha256').update(new Uint8Array(b)).digest('hex'));
 report.checks=await page.evaluate(async ({expected,baselineCopy})=>{
  const {digest}=await import('./src/acquisition.js');const assert=(ok,label)=>{if(!ok)throw new Error(label);};const results={};
  assert(await digest(new Uint8Array())===expected[0],'empty');assert(await digest(new TextEncoder().encode('Slafkovský'))===expected[2],'unicode');results.empty_unicode=true;
  const native=crypto.subtle.digest;const bufferOf=input=>input instanceof ArrayBuffer?input:input.buffer;let observed;const view=new Uint8Array([9,1,2,3,8]).subarray(1,4);
  crypto.subtle.digest=function(a,d){observed=d;return native.call(this,a,d);};
  try{assert(await digest(view)===expected[1],'offset hash');assert(baselineCopy ? observed instanceof ArrayBuffer&&observed!==view.buffer&&observed.byteLength===3 : observed.buffer===view.buffer&&observed.byteOffset===1&&observed.byteLength===3,'exact input bounds');assert(view.byteLength===3,'input retained');results[baselineCopy?'original_copy_preserved':'exact_view_no_JS_copy']=true;}finally{crypto.subtle.digest=native;}
  const mut=new Uint8Array([1,2,3]);const mutation=digest(mut);mut.fill(0);assert(await mutation===expected[1],'mutation snapshot');results.mutation_snapshot=true;
  const detached=new Uint8Array([9,1,2,3,8]).subarray(1,4);const transfer=digest(detached);structuredClone(detached.buffer,{transfer:[detached.buffer]});assert(await transfer===expected[1]&&detached.byteLength===0,'transfer snapshot');results.transfer_snapshot=true;
  assert(crossOriginIsolated&&typeof SharedArrayBuffer==='function','shared context');const shared=new Uint8Array(new SharedArrayBuffer(5));shared.set([9,1,2,3,8]);crypto.subtle.digest=function(a,d){observed=d;return native.call(this,a,d);};
  try{const pending=digest(shared.subarray(1,4));shared.fill(0);assert(await pending===expected[1]&&bufferOf(observed) instanceof ArrayBuffer&&observed.byteLength===3,'shared fallback');results.shared_fallback=true;}finally{crypto.subtle.digest=native;}
  try{await digest(detached);throw new Error('detached accepted');}catch(e){assert(e instanceof TypeError,'detached error');}results.detached_rejected=true;
  const refusal=new Error('refused');try{for(const impl of [()=>{throw refusal;},()=>Promise.reject(refusal)]){crypto.subtle.digest=impl;try{await digest(new Uint8Array([1]));throw new Error('error lost');}catch(e){assert(e===refusal,'error identity');}}results.native_errors=true;}finally{crypto.subtle.digest=native;}
  class SharedView extends Uint8Array { *[Symbol.iterator](){yield 9;} }
  class ShadowView extends Uint8Array { get buffer(){return new Uint8Array([9,9,9]).buffer;} get byteOffset(){return 2;} get byteLength(){return 0;} }
  for(const bytes of [new SharedView(new SharedArrayBuffer(3)),new ShadowView(3)]){bytes.set([1,2,3]);assert(await digest(bytes)===expected[1],'subclass internal bytes');}results.subclass_semantics=true;
  const resize=new ArrayBuffer(4,{maxByteLength:8}),outOfBounds=new Uint8Array(resize,2,2);resize.resize(1);try{await digest(outOfBounds);throw new Error('out-of-bounds accepted');}catch(e){assert(e instanceof TypeError,'out-of-bounds error');}assert(await digest(new Uint8Array(resize,0,0))===expected[0],'valid resizable empty');results.resizable_bounds=true;
  const resizeInput=new ArrayBuffer(5,{maxByteLength:8}),resizeView=new Uint8Array(resizeInput,1,3);resizeView.set([1,2,3]);crypto.subtle.digest=function(a,d){observed=d;return native.call(this,a,d);};try{const pending=digest(resizeView);resizeInput.resize(0);assert(await pending===expected[1]&&bufferOf(observed)!==resizeInput&&!bufferOf(observed).resizable,'resizable fixed fallback');results.resizable_fallback=true;}finally{crypto.subtle.digest=native;}
  return results;
 },{expected:fixtures,baselineCopy});report.verified=Object.keys(report.checks).length===10&&Object.values(report.checks).every(Boolean);
}catch(e){failure=e;report.error=String(e);}finally{await browser?.close();if(server.listening)await new Promise(accept=>server.close(accept));await writeFile(output,JSON.stringify(report,null,2)+'\n');}
if(failure)throw failure;if(!report.verified)throw new Error('Unverified digest checks');console.log(`Digest semantic checks passed: ${output}`);
