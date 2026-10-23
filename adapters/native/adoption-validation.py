"""EXP038: pinned native consumer validation; no consumer source mutation."""
from pathlib import Path
import hashlib, json, os, shutil, statistics, subprocess, sys, time, tomllib
import psutil

ROOT = Path(__file__).resolve().parents[2]
PIN = '4d5764244dd7a2239a2496961397e715cf10a50c'
WORKLOADS = ['active', 'active-careers', 'career-cohort']
sha = lambda p: hashlib.sha256(p.read_bytes()).hexdigest()

def git(repo, *args):
    return subprocess.check_output(['git', '-C', str(repo), *args], text=True).strip()

def inputs(consumer):
    roots = {'bundled': consumer / 'data' / 'seasons', 'snapshots': Path(os.environ['USERPROFILE']) / '.icelines' / 'snapshots'}
    return {name: {p.relative_to(root).as_posix(): sha(p) for p in sorted(root.rglob('*')) if p.is_file()} for name, root in roots.items()}

def prepare(consumer, out):
    assert not out.exists()
    assert git(consumer, 'rev-parse', 'HEAD') == PIN
    assert not git(consumer, 'status', '--porcelain')
    out.mkdir(parents=True)
    manifest = f'''[package]
name = "miser-native-validation"
version = "0.1.0"
edition = "2021"
[workspace]
[features]
boxed-stats = ["icelines-core/boxed-stats"]
[dependencies]
icelines-core = {{ path = "{consumer.as_posix()}/icelines-core", features = ["send-sync"] }}
icelines-fetch = {{ path = "{consumer.as_posix()}/icelines-fetch" }}
icelines-query = {{ path = "{consumer.as_posix()}/icelines-query" }}
serde = {{ version = "1", features = ["derive"] }}
serde_json = "1"
sha2 = "0.10"
[[bin]]
name = "miser-native-validation"
path = "{(ROOT / 'adapters/native/adoption_validation.rs').as_posix()}"
'''
    (out / 'Cargo.toml').write_text(manifest)
    shutil.copy2(consumer / 'Cargo.lock', out / 'Cargo.lock')
    # Keep all existing locked resolutions; Cargo adds only this external root
    # and prunes unreachable workspace packages. Validate that below.
    env = os.environ.copy()
    env['CARGO_TARGET_DIR'] = str(ROOT / 'target' / 'exp038-inline')
    with (out / 'metadata.log').open('xb') as log:
        subprocess.run(['cargo', '+1.95.0', 'metadata', '--manifest-path', str(out / 'Cargo.toml'), '--offline', '--format-version', '1'], env=env, stdout=log, stderr=subprocess.STDOUT, check=True)
    original = tomllib.loads((consumer / 'Cargo.lock').read_text())['package']
    resolved = tomllib.loads((out / 'Cargo.lock').read_text())['package']
    key = lambda p: (p['name'], p['version'], p.get('source'))
    assert {key(p) for p in resolved} - {key(p) for p in original} == {('miser-native-validation', '0.1.0', None)}, 'Dependency resolution drift'
    source = {'experiment': 'MISER-EXP-038', 'consumer': str(consumer), 'consumer_revision': PIN, 'consumer_lock_sha256': sha(consumer / 'Cargo.lock'), 'harness_lock_sha256': sha(out / 'Cargo.lock'), 'harness_manifest_sha256': sha(out / 'Cargo.toml'), 'probe_sha256': sha(ROOT / 'adapters/native/adoption_validation.rs'), 'allocator_sha256': sha(ROOT / 'src/allocator.rs'), 'inputs': inputs(consumer), 'rustc': subprocess.check_output(['rustc', '+1.95.0', '-Vv'], text=True), 'profile': 'release defaults: opt3, codegen16, lto off, debug0; jobs1; same measured System allocator'}
    (out / 'source.json').write_text(json.dumps(source, indent=2) + '\n')

def build(out):
    assert shutil.disk_usage(out).free >= 8 * 1024**3, 'Need 8GiB build headroom'
    assert not (out / 'A.exe').exists() and not (out / 'B.exe').exists(), 'Preserve completed binaries'
    env = os.environ.copy()
    env.update(CARGO_INCREMENTAL='0', CARGO_BUILD_JOBS='1')
    for variant in ['A', 'B']:
        env['CARGO_TARGET_DIR'] = str(ROOT / 'target' / ('exp038-inline' if variant == 'A' else 'exp038-boxed'))
        features = [] if variant == 'A' else ['--features', 'boxed-stats']
        for verb, extra in [('clippy', ['--', '-D', 'warnings']), ('build', [])]:
            cmd = ['cargo', '+1.95.0', verb, '--release', '--locked', '--offline', '--manifest-path', str(out / 'Cargo.toml'), *features, *extra]
            log_path = out / f'{variant}-{verb}.log'
            attempt = 2
            while log_path.exists():
                log_path = out / f'{variant}-{verb}-{attempt}.log'
                attempt += 1
            with log_path.open('xb') as log:
                result = subprocess.run(cmd, env=env, stdout=log, stderr=subprocess.STDOUT)
            print(variant, verb, result.returncode, flush=True)
            assert result.returncode == 0, f'Retain failed build: {log_path}'
        shutil.copy2(Path(env['CARGO_TARGET_DIR']) / 'release/miser-native-validation.exe', out / f'{variant}.exe')
    assert sha(out / 'A.exe') != sha(out / 'B.exe'), 'Identical variants'

def run(out):
    assert not git(ROOT, 'status', '--porcelain'), 'Commit producer before capture'
    source = json.loads((out / 'source.json').read_text())
    consumer = Path(source['consumer'])
    assert not git(consumer, 'status', '--porcelain') and git(consumer, 'rev-parse', 'HEAD') == PIN
    for path, key in [(out / 'Cargo.lock', 'harness_lock_sha256'), (out / 'Cargo.toml', 'harness_manifest_sha256'), (ROOT / 'adapters/native/adoption_validation.rs', 'probe_sha256'), (ROOT / 'src/allocator.rs', 'allocator_sha256')]:
        assert sha(path) == source[key], key
    assert inputs(consumer) == source['inputs'], 'Input changed before capture'
    bins = {v: sha(out / f'{v}.exe') for v in ['A', 'B']}
    assert bins['A'] != bins['B']
    reports = out / 'reports'
    reports.mkdir()
    meta = {'experiment': 'MISER-EXP-038', 'completed': False, 'miser_source': git(ROOT, 'rev-parse', 'HEAD'), 'source': source, 'binaries_sha256': bins, 'runs': []}
    def save(): (out / 'runs.json').write_text(json.dumps(meta, indent=2) + '\n')
    save()
    for workload in WORKLOADS:
        for index, variant in enumerate(['A', 'B', 'B', 'A'], 1):
            assert inputs(consumer) == source['inputs'], 'Input drift'
            name = f'{workload}-{index}-{variant}'
            dest = reports / f'{name}.json'
            with (reports / f'{name}.stderr').open('xb') as error:
                process = subprocess.Popen([str(out / f'{variant}.exe'), workload, str(dest)], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=error, text=True)
                observer = psutil.Process(process.pid)
                snapshots = {}
                try:
                    for stage in ['baseline', 'loaded']:
                        actual = process.stdout.readline().strip()
                        assert actual == stage, f'{name}: expected {stage}, got {actual!r}'
                        memory = observer.memory_info()
                        snapshots[stage] = {'private_bytes': memory.private, 'rss': memory.rss}
                        process.stdin.write('continue\n'); process.stdin.flush()
                    process.stdin.close()
                    remaining = process.stdout.read()
                    result = process.wait(timeout=180)
                    assert not remaining.strip() and result == 0, f'{name} failed: {result}'
                except BaseException:
                    if process.poll() is None: process.kill(); process.wait()
                    raise
            meta['runs'].append({'name': name, 'workload': workload, 'variant': variant, 'report_sha256': sha(dest), 'process_memory': snapshots})
            save()
            print(name, 'complete', flush=True)
    assert inputs(consumer) == source['inputs'] and not git(ROOT, 'status', '--porcelain')
    assert not git(consumer, 'status', '--porcelain') and git(consumer, 'rev-parse', 'HEAD') == PIN
    assert git(ROOT, 'rev-parse', 'HEAD') == meta['miser_source']
    meta['completed'] = True
    save()

def analyze(out):
    meta = json.loads((out / 'runs.json').read_text())
    assert meta['completed'] and len(meta['runs']) == 12
    for variant in ['A', 'B']: assert sha(out / f'{variant}.exe') == meta['binaries_sha256'][variant]
    summary = {'experiment': 'MISER-EXP-038', 'workloads': {}, 'scope': 'Native Windows release; requested allocations and process memory are different metrics; observed latency screen, not statistical equivalence'}
    for workload in WORKLOADS:
        runs = [r for r in meta['runs'] if r['workload'] == workload]
        assert [r['variant'] for r in runs] == ['A', 'B', 'B', 'A']
        reports = []
        for run in runs:
            path = out / 'reports' / (run['name'] + '.json')
            assert sha(path) == run['report_sha256']
            report = json.loads(path.read_text())
            assert report['experiment'] == 'MISER-EXP-038' and report['boxed'] == (run['variant'] == 'B') and report['workload'] == workload
            reports.append(report)
        assert all(r['semantic'] == reports[0]['semantic'] and r['cohort'] == reports[0]['cohort'] for r in reports), 'Full parity mismatch'
        keys = lambda r: [(t['season'], t['playoff'], t['query'], t['rows']) for t in r['timings']]
        assert all(keys(r) == keys(reports[0]) for r in reports)
        queries = []
        for index, key in enumerate(keys(reports[0])):
            samples = [r['timings'][index]['batches_per_operation_ns'] for r in reports]
            assert all(len(s) == 21 and all(isinstance(v, int) and v > 0 for v in s) for s in samples)
            medians = [statistics.median(s) for s in samples]
            p95s = [sorted(s)[19] for s in samples]
            ratios = {'median': [medians[1]/medians[0], medians[2]/medians[3]], 'p95': [p95s[1]/p95s[0], p95s[2]/p95s[3]]}
            queries.append({'key': key, 'medians_ns': medians, 'p95_ns': p95s, 'paired_B_over_A': ratios, 'repeatable_regression': any(all(v > 1.10 for v in values) for values in ratios.values()), 'any_pair_above_screen': any(v > 1.10 for values in ratios.values() for v in values)})
        memory = []
        for run, report in zip(runs, reports):
            process = run['process_memory']
            memory.append({key: report[key] for key in ['requested_retained', 'repository_released', 'requested_peak', 'allocation_calls', 'cumulative_requested', 'construction_ns']} | {'private_delta': process['loaded']['private_bytes']-process['baseline']['private_bytes'], 'rss_delta': process['loaded']['rss']-process['baseline']['rss']})
        requested_lower = all(memory[b]['requested_retained'] < memory[a]['requested_retained'] for a,b in [(0,1),(3,2)])
        private_lower = all(memory[b]['private_delta'] < memory[a]['private_delta'] for a,b in [(0,1),(3,2)])
        summary['workloads'][workload] = {'semantic': reports[0]['semantic'], 'cohort': reports[0]['cohort'], 'samples_ABBA': memory, 'queries': queries, 'requested_lower_both_pairs': requested_lower, 'private_lower_both_pairs': private_lower, 'repeatable_regressions': sum(q['repeatable_regression'] for q in queries), 'all_pairs_within_latency_screen': not any(q['any_pair_above_screen'] for q in queries)}
    summary['global_default_screen_pass'] = all(w['requested_lower_both_pairs'] and w['private_lower_both_pairs'] and w['all_pairs_within_latency_screen'] for w in summary['workloads'].values())
    (out / 'summary.json').write_text(json.dumps(summary, indent=2) + '\n')
    print(json.dumps({k: {x:v for x,v in w.items() if x not in ['queries','semantic','cohort']} for k,w in summary['workloads'].items()}, indent=2))

if __name__ == '__main__':
    action = sys.argv[1]
    if action == 'prepare': prepare(Path(sys.argv[2]).resolve(), Path(sys.argv[3]).resolve())
    elif action == 'build': build(Path(sys.argv[2]).resolve())
    elif action == 'run': run(Path(sys.argv[2]).resolve())
    elif action == 'analyze': analyze(Path(sys.argv[2]).resolve())
    else: raise SystemExit('prepare|build|run|analyze')
