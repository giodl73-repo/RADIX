"""Create a fresh tracked-source snapshot; no consumer files are mutated."""
from pathlib import Path
import subprocess,sys,json,hashlib,tarfile,io
consumer=Path(sys.argv[1]).resolve();out=Path(sys.argv[2]).resolve()
assert not out.exists()
assert not subprocess.check_output(['git','-C',str(consumer),'status','--porcelain'],text=True).strip()
revision=subprocess.check_output(['git','-C',str(consumer),'rev-parse','HEAD'],text=True).strip()
tracked=subprocess.check_output(['git','-C',str(consumer),'ls-files'],text=True).splitlines()
crates=sorted({p.split('/')[0] for p in tracked if p.startswith('icelines-') and p.endswith('/Cargo.toml') and p.count('/')==1})
paths=['Cargo.toml','Cargo.lock','design']+crates
if 'rust-toolchain.toml' in tracked:paths.append('rust-toolchain.toml')
raw=subprocess.check_output(['git','-C',str(consumer),'archive',revision,*paths]);out.mkdir(parents=True)
with tarfile.open(fileobj=io.BytesIO(raw)) as tar:tar.extractall(out,filter='data')
lib=out/'icelines-wasm/src/lib.rs';manifest=out/'icelines-wasm/Cargo.toml'
original=lib.read_bytes();original_manifest=manifest.read_bytes();hook=Path('adapters/native/owner-hooks.rs.inc').read_bytes()
lib.write_bytes(original+b'\n'+hook)
core_hooks={
 'stats_repository.rs':('StatsRepository',['identities','stats','contracts','rosters_last_stint','rosters_all_stints','rosters_current','window_lru','extra_reports','extra_reports_lru']),
 'sparse_season.rs':('SparseSeasonRepository',['identities','contracts','rows','index','tables'])}
core_meta={}
for name,(kind,fields) in core_hooks.items():
 p=out/'icelines-core/src'/name;before=p.read_bytes()
 extra=('\n// MISER EXP023 isolated destructive diagnostic only.\nimpl '+kind+' { pub fn miser_release_owning_heap(&mut self) { '+''.join('drop(std::mem::take(&mut self.'+field+'));' for field in fields)+' } }\n').encode('utf-8')
 p.write_bytes(before+extra);core_meta[name]={'original_sha256':hashlib.sha256(before).hexdigest(),'append_sha256':hashlib.sha256(extra).hexdigest(),'patched_sha256':hashlib.sha256(p.read_bytes()).hexdigest(),'released_fields':fields}

manifest.write_bytes(original_manifest+ ('\n[[bin]]\nname = "miser-owner-components"\npath = "'+Path('adapters/native/owner_components.rs').resolve().as_posix()+'"\n').encode('utf-8'))
meta={'consumer_revision':revision,'consumer_clean':True,'crates':crates,'archive_sha256':hashlib.sha256(raw).hexdigest(),'original_lib_sha256':hashlib.sha256(original).hexdigest(),'hook_sha256':hashlib.sha256(hook).hexdigest(),'patched_lib_sha256':hashlib.sha256(lib.read_bytes()).hexdigest(),'manifest_sha256':hashlib.sha256(manifest.read_bytes()).hexdigest(),'lock_sha256':hashlib.sha256((out/'Cargo.lock').read_bytes()).hexdigest(),'core_hooks':core_meta,'source_scope':'Exact tracked Rust source snapshot plus appended destructive methods and native probe bin only; original representation/loader/query source unchanged'}
assert lib.read_bytes()==original+b'\n'+hook
(out/'probe-source.json').write_text(json.dumps(meta,indent=2)+'\n',encoding='utf-8');print(json.dumps(meta))
