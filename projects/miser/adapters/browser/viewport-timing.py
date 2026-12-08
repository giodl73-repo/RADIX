"""Two separately invoked fresh diagnostic runs; no normal acceptance substitution."""
from pathlib import Path
import hashlib, json, subprocess, sys
ROOT=Path(__file__).resolve().parents[2]
CONSUMER=Path('C:/Users/giodl/.codex/worktrees/miser-read/icelines')
ARTIFACT=ROOT/'target/exp026-artifacts-final/sparse-warm'
ARCHIVE=Path('C:/src/icelines/target/browser-releases/data-20242025.tar.gz')
sha=lambda b:hashlib.sha256(b).hexdigest()
def main(out, render=False):
    experiment='MISER-EXP-030' if render else 'MISER-EXP-029'
    assert not subprocess.check_output(['git','status','--porcelain'],cwd=ROOT,text=True).strip()
    revision=subprocess.check_output(['git','rev-parse','HEAD'],cwd=ROOT,text=True).strip()
    out.mkdir()
    def patched(text,old,new):
        assert text.count(old)==1,old
        return text.replace(old,new)
    workload=(ROOT/'adapters/browser/full-workload.mjs').read_text()
    for old in ['setPhase(phase);',"setPhase(`archive_${seasonType}`);","setPhase('warm_query');","setPhase('resident_settled');","setPhase('engine_restarted');"]:
        expr=old[len('setPhase('):-2]
        workload=patched(workload,old,old+f' await page.evaluate(name => {{ globalThis.__miserViewportTiming.phase=name; }}, {expr});')
    work=out/'full-workload.mjs';work.write_text(workload,encoding='utf-8')
    original=CONSUMER/'icelines-browser/e2e/sample-browser-memory.ps1'
    # Diagnostic duration allowance only. Every counter/process/discovery rule stays.
    sampler_source=patched(original.read_text(),'-lt 180000','-lt 300000')
    sampler_source=patched(sampler_source,'-ge 180000','-ge 300000')
    sampler_source=patched(sampler_source,'180-second limit','300-second limit')
    sampler=out/'sample-diagnostic.ps1';sampler.write_text(sampler_source,encoding='utf-8')
    code=(ROOT/'adapters/browser/startup.mjs').read_text()
    code="import { installViewportTiming } from '"+(ROOT/'adapters/browser/viewport-timing-hooks.mjs').as_uri()+"';\n"+code
    code=patched(code,"await import('./full-workload.mjs')","await import('"+work.as_uri()+"')")
    code=patched(code,"resolve(consumer, 'icelines-browser/e2e/sample-browser-memory.ps1')",json.dumps(str(sampler)))
    code=patched(code,"'-*,__metadata,devtools.timeline,disabled-by-default-devtools.timeline'","'-*,__metadata,blink.user_timing,devtools.timeline,disabled-by-default-devtools.timeline'")
    code=patched(code,"await expect(page.locator('#catalog option').first()).toBeAttached();", "await expect(page.locator('#catalog option').first()).toBeAttached(); await page.evaluate(installViewportTiming); await pageSession.send('Performance.enable');")
    code=patched(code,"const snapshot = { phase, started_at, sample_before_index: before,", "const viewport = await page.evaluate(() => globalThis.__miserViewportTiming ? ({draw_count:globalThis.__miserViewportTiming.draws.length,overflow:globalThis.__miserViewportTiming.overflow}) : null);\n    const layout_metrics = await pageSession.send('Performance.getMetrics');\n    const snapshot = { viewport, layout_metrics, phase, started_at, sample_before_index: before,")
    code=patched(code,'  report.completed = true;',"  report.viewport_timing = await page.evaluate(() => ({draws:globalThis.__miserViewportTiming.draws,overflow:globalThis.__miserViewportTiming.overflow}));\n  report.completed = true;")
    code=patched(code,'const report = { completed: false,',"const report = { experiment:'MISER-EXP-029', diagnostic:true, acceptance_eligible:false, diagnostic_sampler_limit_ms:300000, diagnostic_note:'Prototype/method interception, extra evaluation/metrics and tracing/dumps change timing. No normal control or acceptance.', completed: false,")
    if render:
        code=patched(code,"experiment:'MISER-EXP-029'", "experiment:'MISER-EXP-030'")
        code=patched(code,'await page.evaluate(installViewportTiming);', 'await page.evaluate(installViewportTiming, {render:true});')
        code=patched(code,'draw_count:globalThis.__miserViewportTiming.draws.length,', 'draw_count:globalThis.__miserViewportTiming.draws.length,render_count:globalThis.__miserViewportTiming.renders.length,')
        code=patched(code,'draws:globalThis.__miserViewportTiming.draws,overflow:', 'draws:globalThis.__miserViewportTiming.draws,renders:globalThis.__miserViewportTiming.renders,overflow:')
    script=out/'diagnostic.mjs';script.write_text(code,encoding='utf-8')
    files={p.relative_to(ARTIFACT).as_posix():sha(p.read_bytes()) for p in ARTIFACT.rglob('*') if p.is_file()}
    meta={'experiment':experiment,'producer_source':revision,'consumer_source':subprocess.check_output(['git','rev-parse','HEAD'],cwd=CONSUMER,text=True).strip(),'artifact_files':files,'archive_sha256':sha(ARCHIVE.read_bytes()),'original_sampler_sha256':sha(original.read_bytes()),'diagnostic_sampler_limit_ms':300000,'generated_files':{p.name:sha(p.read_bytes()) for p in [script,work,sampler]},'completed':False}
    dest=out/'capture';cmd=['node',str(script),'--consumer',str(CONSUMER),'--artifact',str(ARTIFACT),'--archive',str(ARCHIVE),'--output',str(dest),'--allocator-dumps','--full-workload','--retain-failed-dumps'];meta['command']=cmd
    def save():(out/'provenance.json').write_text(json.dumps(meta,indent=2)+'\n')
    save()
    with (out/'run.log').open('xb') as log:r=subprocess.run(cmd,cwd=ROOT,stdout=log,stderr=subprocess.STDOUT)
    meta['exit_code']=r.returncode;save()
    assert files=={p.relative_to(ARTIFACT).as_posix():sha(p.read_bytes()) for p in ARTIFACT.rglob('*') if p.is_file()}
    assert r.returncode==0,'preserve failed capture'
    meta['completed']=True;save();print(dest,flush=True)
if __name__=='__main__':main(Path(sys.argv[1]).resolve(), '--renders' in sys.argv[2:])
