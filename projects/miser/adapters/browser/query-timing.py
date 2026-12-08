"""Generate a diagnostic derivative of the pinned workload, without editing assets.

Run twice into fresh directories. A diagnostic success cannot replace EXP026's
normal 529ms observation, nor certify any original memory or latency gate.
"""
from pathlib import Path
import hashlib, json, subprocess, sys

ROOT = Path(__file__).resolve().parents[2]
CONSUMER = Path('C:/Users/giodl/.codex/worktrees/miser-read/icelines')
ARTIFACT = ROOT/'target/exp026-artifacts-final/sparse-warm'
ARCHIVE = Path('C:/src/icelines/target/browser-releases/data-20242025.tar.gz')
sha = lambda b: hashlib.sha256(b).hexdigest()

def main(out):
    revision = subprocess.check_output(['git','rev-parse','HEAD'],cwd=ROOT,text=True).strip()
    assert not subprocess.check_output(['git','status','--porcelain'],cwd=ROOT,text=True).strip(), 'commit producer before measurements'
    out.mkdir()
    producer = ROOT/'adapters/browser/normal-post-binding.mjs'
    code = producer.read_text(encoding='utf-8')
    def replace(old,new):
        nonlocal code
        assert code.count(old)==1, old
        code=code.replace(old,new)
    replace("from './post-binding.mjs'", "from '"+(ROOT/'adapters/browser/post-binding.mjs').as_uri()+"'")
    code="import { installQueryTiming } from '"+(ROOT/'adapters/browser/query-timing-hooks.mjs').as_uri()+"';\n"+code
    replace("experiment:'MISER-EXP-020',", "experiment:'MISER-EXP-027', diagnostic:true, acceptance_eligible:false, query_timings:[], diagnostic_note:'Worker interception, capture listener, mutation observer and per-query evaluations change timing. No normal acceptance or Rust-only attribution.',")
    replace('  const page = await context.newPage();', '  await context.addInitScript(installQueryTiming);\n  const page = await context.newPage();')
    replace('  for (let index = 0; index < 20; index++) {', '''  for (let index = 0; index < 20; index++) {
    await page.evaluate(({index,expectedRows}) => {
      const state = globalThis.__miserQueryTiming;
      if (state.errors.length) throw new Error(state.errors.join(';'));
      state.active={index,expected_rows:expectedRows,submits:[],requests:[],replies:[],commit:null};
    }, {index,expectedRows});''')
    replace("    await page.locator('#query button[type=\"submit\"]').click();", "    await page.locator('#query button[type=\"submit\"]').click();\n    const afterClick = performance.now();")
    replace('    report.warm_query_ms.push(performance.now() - before);', '''    const end = performance.now();
    report.warm_query_ms.push(end - before);
    const browserTiming = await page.evaluate(() => globalThis.__miserQueryTiming.active);
    report.query_timings.push({...browserTiming,node_total_ms:end-before,node_click_ms:afterClick-before,node_assert_ms:end-afterClick});''')
    replace("  report.completed = true;", "  report.target_scope='Diagnostic instrumented full workload; no normal resource/latency acceptance.';\n  report.completed = true;")
    script = out/'diagnostic.mjs'; script.write_text(code,encoding='utf-8')
    inventory = {p.relative_to(ARTIFACT).as_posix():sha(p.read_bytes()) for p in ARTIFACT.rglob('*') if p.is_file()}
    provenance={'experiment':'MISER-EXP-027','producer_source':revision,'consumer_source':subprocess.check_output(['git','rev-parse','HEAD'],cwd=CONSUMER,text=True).strip(),'artifact_files':inventory,'archive_sha256':sha(ARCHIVE.read_bytes()),'original_producer_sha256':sha(producer.read_bytes()),'generated_producer_sha256':sha(script.read_bytes()),'hooks_sha256':sha((ROOT/'adapters/browser/query-timing-hooks.mjs').read_bytes()),'completed':False}
    dest=out/'capture'
    command=['node',str(script),'--consumer',str(CONSUMER),'--artifact',str(ARTIFACT),'--archive',str(ARCHIVE),'--output',str(dest)]
    provenance['command']=command
    def save(): (out/'provenance.json').write_text(json.dumps(provenance,indent=2)+'\n')
    save()
    with (out/'run.log').open('xb') as log: result=subprocess.run(command,cwd=ROOT,stdout=log,stderr=subprocess.STDOUT)
    provenance['exit_code']=result.returncode;save()
    assert inventory=={p.relative_to(ARTIFACT).as_posix():sha(p.read_bytes()) for p in ARTIFACT.rglob('*') if p.is_file()}, 'artifact changed'
    assert result.returncode==0, 'preserve failed capture'
    report=json.loads((dest/'report.json').read_text()); assert report['completed'] and len(report['query_timings'])==20
    provenance['completed']=True; save(); print(str(dest/'report.json'),flush=True)

if __name__=='__main__': main(Path(sys.argv[1]).resolve())
