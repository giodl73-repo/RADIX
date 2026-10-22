"""EXP033 composite artifact trial; unchanged normal full75 sampler and launch."""
from pathlib import Path
import hashlib, importlib.util, json, re, shutil, sys

ROOT=Path.cwd()
spec=importlib.util.spec_from_file_location('cold_browser', ROOT/'adapters/cold-wasm/browser.py')
support=importlib.util.module_from_spec(spec);spec.loader.exec_module(support)
TEMPLATE=ROOT/'target/exp026-artifacts-final/sparse-warm'
COMPONENT=ROOT/'target/exp032-render-state-abba'


def stage(out):
    revision=support.source();original=support.filemap(TEMPLATE);support.verify(TEMPLATE)
    component=support.read(COMPONENT/'provenance.json')
    assert component['experiment']=='MISER-EXP-032'
    baseline=(TEMPLATE/'src/viewport-table.js').read_bytes()
    assert baseline==(COMPONENT/'baseline-viewport.js').read_bytes()
    assert support.sha(COMPONENT/'candidate-viewport.js')==component['served_sha256']['candidate:/src/viewport-table.js']
    candidate=(COMPONENT/'candidate-viewport.js').read_bytes()
    completion=b'        this.mode.disabled = false;\n        this.body.dataset.resultCount = String(rows.length);\n'
    draw=b'        this.draw(0, false);'
    assert baseline.count(completion)==1 and baseline.count(draw)==1
    expected=baseline.replace(completion,b'').replace(draw,b'        try {\n            this.draw(0, false);\n        } finally {\n            this.mode.disabled = false;\n            this.body.dataset.resultCount = String(rows.length);\n        }')
    assert candidate==expected
    sw=(TEMPLATE/'sw.js').read_bytes().decode('utf-8');match=re.search(r'^const manifest = (.+);\r?$',sw,re.MULTILINE);assert match
    template=sw[:match.start(1)]+'__SHELL_MANIFEST__'+sw[match.end(1):]
    assert hashlib.sha256(template.encode()).hexdigest()==support.read(TEMPLATE/'shell-manifest.json')['worker_sha256']
    out.mkdir()
    meta={'experiment':'MISER-EXP-033','composite_lab_artifacts':True,'producer_source':revision,'template':original,'component_source':component['source'],'component_provenance_sha256':support.sha(COMPONENT/'provenance.json'),'variants':{}}
    for variant in ['baseline','candidate']:
        dest=out/variant;shutil.copytree(TEMPLATE,dest)
        if variant=='candidate':(dest/'src/viewport-table.js').write_bytes(candidate)
        info=support.read(dest/'build-info.json');info.update(commit=revision,miser_experiment='MISER-EXP-033',composite_lab_artifact=True,render_state_variant=variant,template_artifact_commit=support.read(TEMPLATE/'build-info.json')['commit'])
        support.write(dest/'build-info.json',info)
        shell=support.read(dest/'shell-manifest.json');compressed=support.gzip_sizes(dest,shell['assets'])
        for asset in shell['assets']:
            data=(dest/asset['path']).read_bytes();asset.update(sha256=hashlib.sha256(data).hexdigest(),bytes=len(data),gzip_bytes=compressed['sizes'][asset['path']])
        shell['build']=hashlib.sha256(support.compact({'assets':shell['assets'],'worker_sha256':shell['worker_sha256']}).encode()).hexdigest()
        support.write(dest/'shell-manifest.json',shell)
        (dest/'sw.js').write_bytes(template.replace('__SHELL_MANIFEST__',support.compact(shell)).encode())
        files=support.filemap(dest);assert files.keys()==original.keys()
        changed=sorted(p for p in files if files[p]!=original[p])
        expected_changes={'build-info.json','shell-manifest.json','sw.js'} | ({'src/viewport-table.js'} if variant=='candidate' else set())
        assert set(changed)==expected_changes
        assert support.gzip_sizes(dest,shell['assets'])['sizes']=={a['path']:a['gzip_bytes'] for a in shell['assets']}
        meta['variants'][variant]={'files':files,'changed_from_template':changed,'artifact_verification':support.verify(dest),'compression_tool':compressed}
    assert support.filemap(TEMPLATE)==original and support.source()==revision
    support.write(out/'provenance.json',meta)
    print('Verified two182-file variants; only declared JS/manifest/build metadata differ',flush=True)


if __name__=='__main__':
    if sys.argv[1]=='stage':stage(Path(sys.argv[2]).resolve())
    elif sys.argv[1]=='run':support.run(Path(sys.argv[2]).resolve(),Path(sys.argv[3]).resolve(),'MISER-EXP-033',['baseline','candidate','candidate','baseline'],[Path(__file__).resolve()])
    else:raise ValueError('stage fresh-output | run staged-root fresh-output')
