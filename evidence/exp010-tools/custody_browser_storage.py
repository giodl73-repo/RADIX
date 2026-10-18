from pathlib import Path
import json,hashlib,subprocess,tomllib
root=Path.cwd();sha=lambda data:hashlib.sha256(data).hexdigest()
assert subprocess.check_output(['git','status','--porcelain'],text=True)==''
revision=subprocess.check_output(['git','rev-parse','HEAD'],text=True).strip()
assert revision=='97cfbdf245fecbb24d9f3a7520c2c49792e4d895'
variants={};external=None
for variant in ['control','inline','sparse']:
    base=root/'target/browser-storage-builds'/variant
    meta=json.loads((base/'build.json').read_text(encoding='utf-8'))
    manifest=tomllib.loads((base/'Cargo.toml').read_text(encoding='utf-8'))
    packages=tomllib.loads((base/'Cargo.lock').read_text(encoding='utf-8'))['package']
    records=[p for p in packages if not p['name'].startswith(('icelines-','miser-'))]
    if external is None:external=records
    assert records==external
    assert meta['manifest_sha256']==sha((base/'Cargo.toml').read_bytes())
    assert meta['lock_sha256']==sha((base/'Cargo.lock').read_bytes())
    assert meta['executable_sha256']==sha((root/f'target/read-facade/debug/miser-browser-{variant}.exe').read_bytes())
    features=manifest['dependencies']['icelines-wasm'].get('features',[])
    assert features==(['sparse-storage'] if variant=='sparse' else [])
    variants[variant]={**meta,'icelines_wasm_features':features,'external_lock_records':len(records)}
files=subprocess.check_output(['git','ls-files','adapters/icelines/src','src/allocator.rs'],text=True).splitlines()
source=[]
for filename in files:
    actual=(root/filename).read_bytes();blob=subprocess.check_output(['git','show',revision+':'+filename])
    assert actual.replace(b'\r\n',b'\n')==blob.replace(b'\r\n',b'\n'),filename
    source.append({'path':filename,'worktree_sha256':sha(actual),'git_blob_sha256':sha(blob),'normalized_bytes_match':True})
raw=[]
for variant in variants:
    for i in range(1,4):
        p=root/f'target/exp010-{variant}-{i:03}.json';r=json.loads(p.read_text(encoding='utf-8'))
        assert r['miser_revision']==revision and not r['miser_dirty']
        assert r['consumer_revision']==variants[variant]['consumer_revision']
        assert r['consumer_manifest_sha256']==variants[variant]['manifest_sha256']
        assert r['consumer_lock_sha256']==variants[variant]['lock_sha256']
        raw.append({'path':p.name,'sha256':sha(p.read_bytes()),'bytes':p.stat().st_size})
result={'schema_version':1,'experiment':'MISER-EXP-010','miser_producer':revision,'source':source,'native_builds':variants,'raw_reports':raw,'fresh_processes':9,'native_profile':'debug; incremental=0; dev_debug=0; jobs=1','measurement_boundary':'Requested bytes counted only in each actual native child process. Some samples overlap separate Rust compilation/guard tests; diagnostic elapsed values are not isolated speed measurements. No OS memory or speed claim.','source_buffers_excluded_bytes':41006884}
(root/'target/exp010-custody.json').write_text(json.dumps(result,indent=2)+'\n',encoding='utf-8',newline='\n')
print(json.dumps({'external_records':len(external),'reports':len(raw),'producer':revision}))
