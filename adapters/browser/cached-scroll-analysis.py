"""Offline EXP031 component analysis; no memory or production acceptance."""
from pathlib import Path
import json, re, sys


def analyze(folder, experiment='MISER-EXP-031'):
    report = json.loads((folder / 'report.json').read_text())
    trace = json.loads((folder / 'trace.json').read_text())['traceEvents']
    assert report['completed'] and not report['errors']
    assert report['synthetic'] and report['diagnostic'] and not report['acceptance_eligible']
    assert experiment in ('MISER-EXP-031', 'MISER-EXP-032') and report['experiment'] == experiment
    if experiment == 'MISER-EXP-032':
        assert report['failure_probe'] == dict(error='simulated draw failure', disabled=False,
                                              pending=False, result_count='3', rows=3, goalie=False)
        assert [s['action'] for s in report['snapshots']] == [
            'initial', 'same', 'scroll', 'reverse', 'focus', 'filter', 'all', 'goalie',
            'empty', 'refill', 'keyboard', 'resize', 'beforeprint', 'afterprint']
    assert report['trace_complete'].get('dataLossOccurred') is False
    calls = {c['id']: c for c in report['renders']}
    assert len(calls) == len(report['renders'])
    marks = {}
    for event in trace:
        match = re.fullmatch(r'exp031_(\d+)_(render|draw)_(begin|end)', event.get('name', ''))
        if match:
            identity, method, edge = int(match[1]), match[2], match[3]
            assert event['ph'] == 'I' or event['ph'] == 'R'
            assert identity in calls and calls[identity]['method'] == method
            key = identity, edge
            assert key not in marks
            marks[key] = event
    spans = {}
    for identity, call in calls.items():
        begin, end = marks[identity, 'begin'], marks[identity, 'end']
        assert (begin['pid'], begin['tid']) == (end['pid'], end['tid'])
        assert begin['ts'] <= end['ts']
        spans[identity] = (begin['pid'], begin['tid'], begin['ts'], end['ts'])
    assert len(marks) == len(calls) * 2
    renders = {i: span for i, span in spans.items() if calls[i]['method'] == 'render'}
    assert len(renders) == 8, len(renders)
    for identity, call in calls.items():
        parent = call['parent']
        if call['method'] == 'render':
            assert parent is None
            assert sum(c['parent'] == identity for c in calls.values()) == 1
        elif parent is not None:
            assert parent in renders
            a, b = spans[identity], spans[parent]
            assert a[:2] == b[:2] and b[2] <= a[2] <= a[3] <= b[3]
    counts = {i: 0 for i in renders}
    duration = 0
    nested, exclusive, outside = 0, 0, 0
    all_layouts = [e for e in trace if e.get('name') == 'Layout']
    for event in all_layouts:
        assert event['ph'] == 'X' and event.get('dur', -1) >= 0
        pid, tid, start, end = event['pid'], event['tid'], event['ts'], event['ts'] + event['dur']
        matches = []
        for identity, span in renders.items():
            if (pid, tid) != span[:2]:
                continue
            if span[2] <= start <= end <= span[3]:
                matches.append(identity)
            else:
                assert not (start < span[3] and end > span[2]), 'partial render layout overlap'
        assert len(matches) <= 1
        if not matches:
            outside += 1
            continue
        identity = matches[0]
        counts[identity] += 1
        duration += event['dur']
        children = [spans[i] for i, c in calls.items() if c['parent'] == identity]
        if any(s[2] <= start <= end <= s[3] for s in children):
            nested += 1
        else:
            assert not any(start < s[3] and end > s[2] for s in children), 'partial nested layout overlap'
            exclusive += 1
    assert sum(counts.values()) == nested + exclusive
    metrics = lambda name: {m['name']: m['value'] for m in report[name]['metrics']}
    before, after = metrics('metrics_before'), metrics('metrics_after')
    return dict(variant=report['variant'], render_count=len(renders), full_render_layouts=sum(counts.values()),
                nested_draw_layouts=nested, exclusive_outer_layouts=exclusive,
                outside_layouts=outside, render_layout_duration_us=duration,
                per_render_counts=list(counts.values()),
                metric_deltas={k: after[k] - before[k] for k in ['LayoutCount', 'LayoutDuration', 'RecalcStyleCount', 'RecalcStyleDuration']}), report['snapshots']


def main(root, experiment='MISER-EXP-031'):
    results, snapshots = [], []
    for index, variant in enumerate(['baseline', 'candidate', 'candidate', 'baseline'], 1):
        result, snapshot = analyze(root / f'run{index}-{variant}', experiment)
        assert result['variant'] == variant
        results.append(result)
        snapshots.append(snapshot)
    parity = all(s == snapshots[0] for s in snapshots[1:])
    pairs = [(0, 1), (3, 2)]
    qualified = parity and all(results[b]['full_render_layouts'] > 0 and
                              results[c]['full_render_layouts'] <= results[b]['full_render_layouts'] * .75
                              for b, c in pairs)
    print(json.dumps(dict(experiment=experiment, synthetic=True, acceptance_eligible=False,
                         semantic_snapshots_identical=parity, targeted_full_workload_trial_qualified=qualified,
                         runs=results), indent=2))


if __name__ == '__main__':
    main(Path(sys.argv[1]), 'MISER-EXP-032' if '--batch-render-state' in sys.argv[2:] else 'MISER-EXP-031')
