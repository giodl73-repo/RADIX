// EXP022 diagnostic only: pause an existing module frame, read bounded owner metrics.
export async function createOwnerInventory(browser,context,page,mainSource) {
 const mainUrl=new URL('src/main.js',page.url()).href.split('#')[0];
 const lines=mainSource.split('\n');
 const starts=lines.map((s,i)=>s.trim()==='function updateState() {'?i:-1).filter(i=>i>=0);
 if(starts.length!==1 || !lines[starts[0]+1].includes('renderResidentLibrary()')) throw new Error('Unknown updateState source shape');
 const session=await context.newCDPSession(page);await session.send('Debugger.enable');
 let next=1;
 const browserSession=await browser.newBrowserCDPSession();
 const childSend=async(sessionId,method,params={})=>{
  const id=next++;let listener,timer;
  try{return await new Promise((accept,reject)=>{
   listener=event=>{if(event.sessionId!==sessionId)return;const v=JSON.parse(event.message);if(v.id===id){if(v.error)reject(new Error(JSON.stringify(v.error)));else accept(v.result);}};
   browserSession.on('Target.receivedMessageFromTarget',listener);timer=setTimeout(()=>reject(new Error('Child CDP timeout')),10000);
   browserSession.send('Target.sendMessageToTarget',{sessionId,message:JSON.stringify({id,method,params})}).catch(reject);
  });}finally{clearTimeout(timer);if(listener)browserSession.off('Target.receivedMessageFromTarget',listener);}
 };
 const inventoryExpression=`(()=>{
  const datasets=[...resident.values()];
  const owners=[...datasets,active,recoveryCopy].filter(Boolean);
  const buffers=[...new Set(owners.map(x=>x.bytes.buffer))];
  const entry=d=>d?{id:d.id,revision:d.revision,bytes:d.bytes.byteLength,buffer_bytes:d.bytes.buffer.byteLength,byte_offset:d.bytes.byteOffset,buffer_index:buffers.indexOf(d.bytes.buffer)}:null;
  return {resident_count:resident.size,residents:datasets.map(entry),active:entry(active),recovery:entry(recoveryCopy),
   unique_dataset_buffers:buffers.length,unique_dataset_backing_bytes:buffers.reduce((n,b)=>n+b.byteLength,0),
   active_object_is_resident:datasets.some(d=>d===active),recovery_object_is_resident:datasets.some(d=>d===recoveryCopy),
   result_rows:result?.rows.length??null,viewport_rows:playerTable.rows.length,
   viewport_aliases_result:result?playerTable.rows===result.rows:false,presentation_pool:playerTable.table.pool.length,
   pending_requests:engine.pending.size,catalog_count:catalog.length,saved_count:saved.length};
 })()`;
 return {
  async checkpoint(name) {
   const result={checkpoint:name,started_at:new Date().toISOString(),main_url:mainUrl,diagnostic:true};
   result.page_heap_before=await session.send('Runtime.getHeapUsage');
   result.page_isolate=(await session.send('Runtime.getIsolateId')).id;
   let breakpoint,timer,listener,click;
   try {
    breakpoint=await session.send('Debugger.setBreakpointByUrl',{url:mainUrl,lineNumber:starts[0]+1});
    const paused=new Promise((accept,reject)=>{listener=accept;session.once('Debugger.paused',listener);timer=setTimeout(()=>reject(new Error('Module pause timeout')),10000);});
    // Existing storage retry completes by calling updateState; no package/query mutation.
    click=page.evaluate(()=>document.getElementById('retry-storage').click());
    const stop=await paused;
    const frame=stop.callFrames[0];
    if(frame.functionName!=='updateState'||!frame.scopeChain.some(s=>s.type==='module'))throw new Error('Not in expected module frame');
    result.pause={function:frame.functionName,location:frame.location,scopes:frame.scopeChain.map(s=>s.type),hit_breakpoints:stop.hitBreakpoints};
    if(!stop.hitBreakpoints?.includes(breakpoint.breakpointId))throw new Error('Wrong pause breakpoint');
    const response=await session.send('Debugger.evaluateOnCallFrame',{callFrameId:frame.callFrameId,expression:inventoryExpression,returnByValue:true});
    if(response.exceptionDetails||!response.result?.value)throw new Error('Module owner evaluation failed: '+JSON.stringify(response.exceptionDetails));
    result.owners=response.result.value;
   }finally{
    clearTimeout(timer);if(listener)session.off('Debugger.paused',listener);
    await session.send('Debugger.removeBreakpoint',{breakpointId:breakpoint?.breakpointId}).catch(()=>{});
    await session.send('Debugger.resume').catch(()=>{});if(click)await click;
   }
   result.targets=(await browserSession.send('Target.getTargets')).targetInfos.filter(t=>['worker','service_worker'].includes(t.type)&&t.url.startsWith(new URL('.',mainUrl).origin));
   result.isolates=[];
   for(const target of result.targets){let child;
    const row={target_id:target.targetId,type:target.type,url:target.url};
    try{
     child=(await browserSession.send('Target.attachToTarget',{targetId:target.targetId,flatten:false})).sessionId;
     row.isolate=(await childSend(child,'Runtime.getIsolateId')).id;row.heap_before=await childSend(child,'Runtime.getHeapUsage');
     if(target.type==='worker'&&target.url.endsWith('/src/worker.js')){
      const response=await childSend(child,'Runtime.evaluate',{expression:`(async()=>{const bindings=await import(new URL('../pkg/icelines_wasm.js',location.href).href);const exports=await bindings.default();return {wasm_capacity_bytes:exports.memory.buffer.byteLength};})()`,awaitPromise:true,returnByValue:true});
      if(response.exceptionDetails||!response.result?.value)throw new Error('WASM capacity unavailable');row.wasm=response.result.value;
     }
     row.heap_after=await childSend(child,'Runtime.getHeapUsage');
    }catch(error){row.error=String(error);}finally{if(child)await browserSession.send('Target.detachFromTarget',{sessionId:child}).catch(()=>{});}
    result.isolates.push(row);
   }
   result.page_heap_after=await session.send('Runtime.getHeapUsage');result.finished_at=new Date().toISOString();
   return result;
  },
  async close(){await session.send('Debugger.disable').catch(()=>{});await session.detach();await browserSession.detach();}
 };
}
