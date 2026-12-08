from pathlib import Path
import json,gzip,hashlib,subprocess
root=Path.cwd();e=root/'evidence';sha=lambda b:hashlib.sha256(b).hexdigest()
c=json.loads((e/'exp011-custody.json').read_text(encoding='utf-8'))
for r in c['runs']:
    assert sha((e/r['report']).read_bytes())==r['report_sha256']
    trace=(e/r['trace']).read_bytes();assert sha(trace)==r['trace_gzip_sha256'] and sha(gzip.decompress(trace))==r['trace_raw_sha256']
for r in c['logs']:
    data=(e/r['path']).read_bytes();assert sha(data)==r['gzip_sha256'] and sha(gzip.decompress(data))==r['raw_sha256']
for s in c['measurement_sources']:
    data=(e/s['raw_archive']).read_bytes();assert sha(data)==s['raw_archive_sha256'] and sha(gzip.decompress(data))==s['raw_sha256']
s=json.loads((e/'exp011-browser-summary.json').read_text(encoding='utf-8'))
assert s['all_four_complete'] and s['all_private_target_fail'] and s['all_working_set_target_fail'] and not s['both_private_pairs_lower']
assert s['pairs'][0]['private_reduction_bytes']==2187264 and s['pairs'][1]['private_reduction_bytes']==-15052800
consumer=Path(r'C:/Users/giodl/.codex/worktrees/miser-read/icelines')
assert not any(p.endswith(('.rs','.toml','.lock','.mjs','.ts','.ps1')) for p in subprocess.check_output(['git','-C',str(consumer),'diff','--name-only',c['consumer_source']],text=True).splitlines())
directory=consumer/'context/waves/2026-10-03-browser-wasm/evidence';p=json.loads((directory/'miser-browser-sparse-process-memory.json').read_text(encoding='utf-8'))
assert p['normal_series']==s
for log in p['logs']:
    data=(directory/log['path']).read_bytes();assert sha(data)==log['gzip_sha256'] and sha(gzip.decompress(data))==log['raw_sha256']
print('All primary/diagnostic reports, traces, source/log archives and public summary agree; measured source unchanged; mixed directions and failed target retained.')
