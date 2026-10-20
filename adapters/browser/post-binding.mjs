// Called only after the normal sampler has exited. Never mutates measured inputs.
import {randomUUID} from 'node:crypto';
import {writeFile} from 'node:fs/promises';
import {spawnSync} from 'node:child_process';
import {resolve} from 'node:path';
export async function bindProcesses(browser,context,page,rootPid,output) {
 const result={verified:false,started_at:new Date().toISOString(),started_monotonic_ns:process.hrtime.bigint().toString(),root_pid:rootPid,markers:[],target_attempts:[],events:[]};
 let session,tracing=false,complete;
 try {
  session=await browser.newBrowserCDPSession();
  session.on('Tracing.dataCollected',v=>result.events.push(...v.value));
  complete=new Promise(accept=>session.once('Tracing.tracingComplete',accept));
  result.process_info_before=(await session.send('SystemInfo.getProcessInfo')).processInfo;
  result.target_infos=(await session.send('Target.getTargets')).targetInfos;
  await session.send('Tracing.start',{categories:'-*,__metadata,blink.user_timing',transferMode:'ReportEvents'});tracing=true;
  const marker=role=>({role,name:'MISER_PROCESS_'+role+'_'+randomUUID()});
  const app=marker('workbench_page');
  app.url=await page.evaluate(name=>{performance.mark(name);return location.href;},app.name);
  const appTargets=result.target_infos.filter(t=>t.type==='page'&&t.url===app.url);if(appTargets.length!==1)throw new Error('Ambiguous page target');app.target_id=appTargets[0].targetId;result.markers.push(app);
  const base=new URL(app.url);base.hash='';const engineUrl=new URL('src/worker.js',base).href;
  const engines=page.workers().filter(w=>w.url()===engineUrl);
  if(engines.length!==1)throw new Error('Missing unique final engine worker');
  const engine=marker('current_engine');engine.url=engines[0].url();const engineTargets=result.target_infos.filter(t=>t.type==='worker'&&t.url===engine.url);if(engineTargets.length!==1)throw new Error('Ambiguous engine target');engine.target_id=engineTargets[0].targetId;
  await engines[0].evaluate(name=>performance.mark(name),engine.name);result.markers.push(engine);
  for(const worker of context.serviceWorkers()) {
   const item=marker('service_worker');item.url=worker.url();
   try{await worker.evaluate(name=>performance.mark(name),item.name);result.markers.push(item);}
   catch(error){result.target_attempts.push({...item,error:String(error)});}
  }
  let nextId=1;
  const legacyEvaluate=async(sessionId,expression)=>{
   const id=nextId++;let listener,timer;
   try{return await new Promise((accept,reject)=>{
    listener=event=>{if(event.sessionId!==sessionId)return;let message;try{message=JSON.parse(event.message);}catch{return;}if(message.id===id)accept(message);};
    session.on('Target.receivedMessageFromTarget',listener);timer=setTimeout(()=>reject(new Error('Target evaluation timeout')),3000);
    session.send('Target.sendMessageToTarget',{sessionId,message:JSON.stringify({id,method:'Runtime.evaluate',params:{expression,returnByValue:true}})}).catch(reject);
   });}finally{clearTimeout(timer);if(listener)session.off('Target.receivedMessageFromTarget',listener);}
  };
  for(const target of result.target_infos.filter(t=>t.type==='browser_ui')) {
   const item={...marker('browser_ui'),target_id:target.targetId,expected_url:target.url};let child;
   try{
    child=(await session.send('Target.attachToTarget',{targetId:target.targetId,flatten:false})).sessionId;
    const response=await legacyEvaluate(child,`performance.mark(${JSON.stringify(item.name)}); location.href`);
    item.response=response;
    if(response.error||response.result?.exceptionDetails||response.result?.result?.value!==target.url)throw new Error('Missing/mismatched browser UI evaluation');
    item.url=response.result.result.value;result.markers.push(item);
   }catch(error){item.error=String(error);}finally{if(child)await session.send('Target.detachFromTarget',{sessionId:child}).catch(()=>{});}
   result.target_attempts.push(item);
  }
  result.process_info_after=(await session.send('SystemInfo.getProcessInfo')).processInfo;
  const ids=[...new Set([rootPid,...result.process_info_after.map(p=>p.id)])];
  if(ids.some(n=>!Number.isSafeInteger(n)||n<=0))throw new Error('Invalid PID');
  const script=`$ErrorActionPreference='Stop'; $items=@(); foreach($taskPid in @(${ids.join(',')})) { try { $taskProc=Get-Process -Id $taskPid -ErrorAction Stop; $taskStarted=[DateTimeOffset]$taskProc.StartTime.ToUniversalTime(); $items+=@{pid=$taskPid;created_unix_ms=$taskStarted.ToUnixTimeMilliseconds()} } catch {} }; ConvertTo-Json -InputObject @($items) -Compress`;
  const timestamps=spawnSync('powershell.exe',['-NoProfile','-Command',script],{encoding:'utf8',windowsHide:true});
  if(timestamps.status!==0)throw new Error(timestamps.stderr||String(timestamps.error));
  result.process_births=JSON.parse(timestamps.stdout);
 }catch(error){result.error=String(error);}
 finally{
  if(tracing){let timer;try{await session.send('Tracing.end');result.trace_complete=await Promise.race([complete,new Promise((_,reject)=>{timer=setTimeout(()=>reject(new Error('Trace completion timeout')),20000);})]);}catch(error){result.trace_error=String(error);}finally{clearTimeout(timer);}}
  result.finished_at=new Date().toISOString();result.finished_monotonic_ns=process.hrtime.bigint().toString();
 }
 for(const marker of result.markers){const pids=[...new Set(result.events.filter(e=>e.name===marker.name&&String(e.cat).includes('blink.user_timing')).map(e=>e.pid))];marker.observed_pids=pids;if(pids.length===1&&Number.isSafeInteger(pids[0])&&pids[0]>0)marker.pid=pids[0];}
 const pageMarker=result.markers.find(m=>m.role==='workbench_page'),engineMarker=result.markers.find(m=>m.role==='current_engine');
 result.verified=!result.error&&!result.trace_error&&result.trace_complete?.dataLossOccurred===false&&!!pageMarker?.pid&&!!engineMarker?.pid&&result.process_births?.some(p=>p.pid===rootPid);
 result.trace_event_count=result.events.length;
 await writeFile(resolve(output,'post-binding-trace.json'),JSON.stringify({traceEvents:result.events})+'\n');delete result.events;
 await writeFile(resolve(output,'post-binding.json'),JSON.stringify(result,null,2)+'\n');
 return result;
}
