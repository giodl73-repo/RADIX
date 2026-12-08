"""EXP037: one native structure change, reusing the existing actual-engine probe."""
from pathlib import Path
import hashlib,io,json,os,shutil,subprocess,sys,tarfile

ROOT=Path.cwd()
PIN='393304d72518453a25371c4675356ceb3bee6dee'
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()


def clean():
    assert not subprocess.check_output(['git','status','--porcelain'],text=True).strip()
    return subprocess.check_output(['git','rev-parse','HEAD'],text=True).strip()


def prepare(consumer,out):
    assert not out.exists();out.mkdir()
    assert subprocess.check_output(['git','-C',str(consumer),'rev-parse','HEAD'],text=True).strip()==PIN
    with(out/'prepare.log').open('xb')as log:
        subprocess.run(['python','adapters/native/prepare_owner_components.py',str(consumer),str(out/'A')],stdout=log,stderr=subprocess.STDOUT,check=True)
    # Current core unit tests include tracked root example fixtures at compile time.
    fixtures=subprocess.check_output(['git','-C',str(consumer),'archive',PIN,'examples'])
    with tarfile.open(fileobj=io.BytesIO(fixtures))as tar:tar.extractall(out/'A',filter='data')
    probe=(ROOT/'adapters/native/owner_components.rs').read_text()
    def patch(old,new):
        nonlocal probe
        assert probe.count(old)==1,old
        probe=probe.replace(old,new)
    patch('#[path = "../../src/allocator.rs"]','#[path = "'+(ROOT/'src/allocator.rs').as_posix()+'"]')
    patch('    let [s0, s1, s2, s3, s4, s5] = scopes;','    let [s0, s1, s2, s3, s4, s5] = scopes;\n    let started = std::time::Instant::now();')
    patch('    let envelope = engine.miser_envelope_bytes();','    let construction_elapsed_ns = u64::try_from(started.elapsed().as_nanos())?;\n    let envelope = engine.miser_envelope_bytes();')
    patch('"packages_loaded":buffers.len(),','"construction_elapsed_ns":construction_elapsed_ns,"packages_loaded":buffers.len(),')
    patch('"experiment":"MISER-EXP-023"','"experiment":"MISER-EXP-037"')
    patch('Destructive native requested-byte component attribution only; semantics checked before releases on separate engine. Not a storage optimization, RSS/WASM/browser/Android acceptance or speed measurement.','Native requested-byte construction/retention and exploratory elapsed time. Complete semantics checked before destructive releases on separate engine. Not RSS/WASM/browser/Android acceptance.')
    (out/'probe.rs').write_text(probe,encoding='utf-8')
    manifest=out/'A/icelines-wasm/Cargo.toml';s=manifest.read_text()
    s=s.replace('name = "miser-owner-components"','name = "miser-boxed-stats"')
    old=Path('adapters/native/owner_components.rs').resolve().as_posix();assert old in s
    s=s.replace(old,(out/'probe.rs').as_posix());manifest.write_text(s)
    shutil.copytree(out/'A',out/'B')
    core=Path('icelines-core/src/stats_repository.rs');p=out/'B'/core;inline=p.read_text()
    yes='#[cfg(target_arch = "wasm32")]';no='#[cfg(not(target_arch = "wasm32"))]'
    assert inline.count(yes)==inline.count(no)==2
    enabled='#[cfg(any(target_arch = "wasm32", target_arch = "x86_64"))]'
    disabled='#[cfg(not(any(target_arch = "wasm32", target_arch = "x86_64")))]'
    boxed=inline.replace(yes,enabled).replace(no,disabled)
    p.write_text(boxed)
    assert boxed.replace(enabled,yes).replace(disabled,no)==inline
    assert 'host: x86_64-pc-windows-msvc' in subprocess.check_output(['rustc','+1.95.0','-Vv'],text=True)
    # Apart from the four cfg attributes, both snapshots must be byte-identical.
    a={p.relative_to(out/'A').as_posix():sha(p)for p in(out/'A').rglob('*')if p.is_file()}
    b={p.relative_to(out/'B').as_posix():sha(p)for p in(out/'B').rglob('*')if p.is_file()}
    assert a.keys()==b.keys()
    assert [k for k in a if a[k]!=b[k]]==[core.as_posix()]
    meta={'experiment':'MISER-EXP-037','consumer_revision':PIN,'miser_source':clean(),'rustc':subprocess.check_output(['rustc','+1.95.0','-Vv'],text=True),'snapshot_files':{'A':a,'B':b},'probe_sha256':sha(out/'probe.rs'),'allocator_sha256':sha(ROOT/'src/allocator.rs'),'scope':'Native default backend; original lock; only four storage cfgs differ'}
    (out/'source.json').write_text(json.dumps(meta,indent=2)+'\n')


def build(out):
    assert shutil.disk_usage(ROOT/'target').free>=8*1024**3,'Need at least8GiB free before native test compilation'
    env=os.environ.copy();env.update(CARGO_INCREMENTAL='0',CARGO_PROFILE_DEV_DEBUG='0',CARGO_PROFILE_TEST_DEBUG='0',CARGO_BUILD_JOBS='1')
    for variant in ['A','B']:
        # Distinct source trees can otherwise reuse relative-path fingerprints.
        target=ROOT/'target'/('exp037-cargo' if variant=='A' else 'exp037-cargo-boxed')
        manifest=out/variant/'icelines-wasm/Cargo.toml'
        commands=[['test','-p','icelines-core','--lib'],['test','-p','icelines-wasm','--lib'],['clippy','-p','icelines-wasm','--bin','miser-boxed-stats','--','-D','warnings'],['build','-p','icelines-wasm','--bin','miser-boxed-stats']]
        for args in commands:
            name=args[0]+'-'+args[2];log=out/(variant+'-'+name+'.log')
            opts=['--manifest-path',str(manifest),'--locked','--offline','--target-dir',str(target)]
            if '--' in args:
                i=args.index('--');cmd=['cargo','+1.95.0',*args[:i],*opts,*args[i:]]
            else:cmd=['cargo','+1.95.0',*args,*opts]
            with log.open('xb')as f:r=subprocess.run(cmd,env=env,stdout=f,stderr=subprocess.STDOUT)
            print(variant,name,r.returncode,flush=True)
            assert r.returncode==0,'Retain failure; stop before measurements'
        shutil.copy2(target/'debug/miser-boxed-stats.exe',out/(variant+'.exe'))
    assert sha(out/'A.exe')!=sha(out/'B.exe'),'Variants unexpectedly produced identical executables'


def run(out,corpus):
    revision=clean();source=json.loads((out/'source.json').read_text());assert source['miser_source']==revision
    bins={v:sha(out/(v+'.exe'))for v in ['A','B']}
    assert bins['A']!=bins['B'],'Refuse an uncompiled/stale candidate'
    reports=out/'reports';reports.mkdir()
    meta={'experiment':'MISER-EXP-037','completed':False,'miser_source':revision,'source':source,'binaries_sha256':bins,'order':['A','B','B','A'],'profile':'debug; incremental0/debug0/jobs1; Rust1.95.0; original consumer lock','runs':[]}
    def save():(out/'runs.json').write_text(json.dumps(meta,indent=2)+'\n')
    save()
    for i,v in enumerate(meta['order'],1):
        assert clean()==revision and sha(out/(v+'.exe'))==bins[v]
        dest=reports/f'run{i}.json';cmd=[str(out/(v+'.exe')),str(corpus),'repositories-first','default',str(dest)]
        with(reports/f'run{i}.log').open('xb')as f:r=subprocess.run(cmd,stdout=f,stderr=subprocess.STDOUT)
        meta['runs'].append({'directory':f'run{i}','variant':v,'exit_code':r.returncode,'report_sha256':sha(dest)if dest.exists()else None});save()
        assert r.returncode==0,'Retain failure; no preferred retries'
        print('run'+str(i)+' '+v+' complete',flush=True)
    assert clean()==revision;meta['completed']=True;save()


def analyze(out):
    meta=json.loads((out/'runs.json').read_text())
    assert meta['experiment']=='MISER-EXP-037' and meta['completed']is True and meta['order']==['A','B','B','A'] and len(meta['runs'])==4
    for v in ['A','B']:
        assert sha(out/(v+'.exe'))==meta['binaries_sha256'][v]
        for name,digest in meta['source']['snapshot_files'][v].items():assert sha(out/v/name)==digest,name
    reports=[]
    for i,run in enumerate(meta['runs'],1):
        path=out/'reports'/f'run{i}.json'
        assert run['exit_code']==0 and run['variant']==meta['order'][i-1] and sha(path)==run['report_sha256']
        r=json.loads(path.read_text());assert r['experiment']=='MISER-EXP-037' and r['backend']=='default'
        assert r['catalog_sha256']=='77114344188704af8d1752feffdb0d8ae10ab01234869f1e12903f0a5cfbb206'
        assert r['source_inputs_excluded_bytes']==41006884
        for state,count in [('first_eight',8),('all75',75)]:
            a=r[state]['allocation'];sem=r[state]['semantics']
            for key in ['retained_engine_requested_bytes','construction_peak_requested_bytes','construction_calls','construction_cumulative_requested_bytes','construction_elapsed_ns']:
                assert type(a[key])is int and 0<=a[key]<2**64
            assert a['packages_loaded']==count and len(sem['resident_revisions'])==8 and sem['queries_per_resident']==20
            assert sem['complete_query_rows']>0 and sem['full_details']>0 and len(sem['complete_semantics_sha256'])==64
            assert a['construction_peak_requested_bytes']>=a['retained_engine_requested_bytes']
            assert a['post_drop_requested_delta']==a['release_new_calls']==a['release_new_requested_bytes']==0
            assert sum(a['components'].values())+a['remaining_envelope_bytes']==a['retained_engine_requested_bytes']
            assert a['remaining_envelope_bytes']==a['resident_ring_buffer_bytes']+a['revision_string_capacity_bytes']
            if reports:assert sem==reports[0][state]['semantics'],'Complete semantic mismatch'
        reports.append(r)
    pairs=[]
    for ai,bi in [(0,1),(3,2)]:
        for state in ['first_eight','all75']:
            a=reports[ai][state]['allocation'];b=reports[bi][state]['allocation']
            pairs.append({'a_run':ai+1,'b_run':bi+1,'state':state,'retained_delta_bytes':b['retained_engine_requested_bytes']-a['retained_engine_requested_bytes'],'retained_reduction_percent':100*(1-b['retained_engine_requested_bytes']/a['retained_engine_requested_bytes']),'retained_10_percent':10*b['retained_engine_requested_bytes']<=9*a['retained_engine_requested_bytes'],'peak_not_higher':b['construction_peak_requested_bytes']<=a['construction_peak_requested_bytes'],'construction_time_ratio':b['construction_elapsed_ns']/a['construction_elapsed_ns']})
    result={'experiment':'MISER-EXP-037','scope':'Actual native default engine, exploratory timings; not RSS/WASM/browser/adoption','pairs':pairs,'memory_screen_pass':all(p['retained_10_percent']and p['peak_not_higher']for p in pairs),'repeated_2x_time_stop':any(all(p['construction_time_ratio']>2 for p in pairs if p['state']==state)for state in ['first_eight','all75']),'runs':reports}
    return result


if __name__=='__main__':
    command=sys.argv[1]
    if command=='prepare':prepare(Path(sys.argv[2]).resolve(),Path(sys.argv[3]).resolve())
    elif command=='build':build(Path(sys.argv[2]).resolve())
    elif command=='run':run(Path(sys.argv[2]).resolve(),Path(sys.argv[3]).resolve())
    elif command=='analyze':print(json.dumps(analyze(Path(sys.argv[2]).resolve()),indent=2))
    else:raise ValueError('Use prepare, build, run or analyze')
