# Isolated, hash-pinned opt-in candidate; consumer files are never changed.
from pathlib import Path
import hashlib,subprocess,sys,io,tarfile,json,difflib
consumer=Path(sys.argv[1]).resolve();out=Path(sys.argv[2]).resolve();assert not out.exists()
assert not subprocess.check_output(['git','-C',str(consumer),'status','--porcelain'],text=True).strip()
revision=subprocess.check_output(['git','-C',str(consumer),'rev-parse','HEAD'],text=True).strip()
tracked=subprocess.check_output(['git','-C',str(consumer),'ls-files'],text=True).splitlines()
crates=sorted({f.split('/')[0] for f in tracked if f.startswith('icelines-') and f.endswith('/Cargo.toml') and f.count('/')==1})
paths=['Cargo.toml','Cargo.lock','design']+crates
if 'rust-toolchain.toml' in tracked:paths.append('rust-toolchain.toml')
raw=subprocess.check_output(['git','-C',str(consumer),'archive',revision,*paths]);out.mkdir(parents=True)
with tarfile.open(fileobj=io.BytesIO(raw)) as tar:tar.extractall(out,filter='data')
lib=out/'icelines-wasm/src/lib.rs';original=lib.read_text(encoding='utf-8')
assert hashlib.sha256(lib.read_bytes()).hexdigest()=='e70e381b75b53097499eedae0eb9682bf25dc3ac54db0f921ef55e2c01a672ef','Review source drift'
s=original
marker='#[wasm_bindgen]\npub struct BrowserEngine {'
insert='''#[cfg(feature = "cold-residents")]
struct InactivePackage {
    package: SeasonPackage,
    revision: String,
    input_bytes: usize,
}
#[cfg(not(feature = "cold-residents"))]
type InactivePackage = ActivePackage;

'''
assert s.count(marker)==1;s=s.replace(marker,insert+marker)
s=s.replace('resident: VecDeque<ActivePackage>','resident: VecDeque<InactivePackage>')
s=s.replace('.iter()\n                .chain(self.active.iter())\n                .map(|window| &window.revision)', '.iter()\n                .map(|window| &window.revision)\n                .chain(self.active.iter().map(|window| &window.revision))')
s=s.replace('Self::same_window(window, &next)','Self::same_window(&window.package, &next.package)').replace('Self::same_window(&previous, &next)','Self::same_window(&previous.package, &next.package)')
s=s.replace('self.resident.push_back(previous);','self.resident.push_back(Self::park(previous));')
s=s.replace('fn same_window(left: &ActivePackage, right: &ActivePackage)', 'fn same_window(left: &SeasonPackage, right: &SeasonPackage)').replace('left.package.season == right.package.season\n            && left.package.season_type == right.package.season_type','left.season == right.season && left.season_type == right.season_type')
s=s.replace('.iter()\n                    .chain(self.active.iter())\n                    .map(|window| window.input_bytes)', '.iter()\n                    .map(|window| window.input_bytes)\n                    .chain(self.active.iter().map(|window| window.input_bytes))')
needle='''        let next = self
            .resident
            .remove(index)
            .expect("located resident window");'''
assert s.count(needle)==1
s=s.replace(needle,'''        // Construct before touching active state or LRU order.
        #[cfg(feature = "cold-residents")]
        let repository = Self::rebuild_repository(&self.resident[index].package)?;
'''+needle+'''
        #[cfg(feature = "cold-residents")]
        let next = ActivePackage { package: next.package, repository, revision: next.revision, input_bytes: next.input_bytes };''')
body=original[original.index('        if package.schema_version != 1 {'):original.index('        let next = ActivePackage {')]
helper='''    fn park(window: ActivePackage) -> InactivePackage {
        #[cfg(feature = "cold-residents")]
        { InactivePackage { package: window.package, revision: window.revision, input_bytes: window.input_bytes } }
        #[cfg(not(feature = "cold-residents"))]
        { window }
    }

    #[cfg(feature = "cold-residents")]
    fn rebuild_repository(package: &SeasonPackage) -> Result<PackageRepository, EngineError> {
'''+body+'''        Ok(repo)
    }

'''
s=s.replace('    fn same_window(',helper+'    fn same_window(',1)
test_marker='mod tests {\n    use super::*;';assert s.count(test_marker)==1
s=s.replace(test_marker,test_marker+Path('adapters/cold-resident/candidate-tests.rs.inc').read_text(encoding='utf-8'))
s+='''\n// Native diagnostic seam only, not proposed production API.
impl BrowserEngine { pub fn miser_select_revision(&mut self, revision: &str) -> Result<(), EngineError> { self.select_revision(revision) } }\n'''
lib.write_text(s,encoding='utf-8',newline='\n')
subprocess.run(['rustfmt','+1.95.0','--edition','2021','--config','skip_children=true',str(lib)],check=True)
s=lib.read_text(encoding='utf-8')
start=s.index('        if package.schema_version != 1 {',s.index('    fn rebuild_repository('))
assert s[start:s.index('        Ok(repo)',start)]==body,'Normalization body drift after formatting'
manifest=out/'icelines-wasm/Cargo.toml';m=manifest.read_text(encoding='utf-8');m=m.replace('sparse-storage = []','sparse-storage = []\ncold-residents = []')
native=out/'miser-native';native.mkdir();(native/'probe.rs').write_bytes(Path('adapters/cold-resident/probe.rs').read_bytes())
allocator=Path('src/allocator.rs').read_bytes();(native/'allocator.rs').write_bytes(allocator+b'\n'+Path('adapters/cold-resident/signed-scope.rs.inc').read_bytes())
m+='\n[[bin]]\nname = "miser-cold-residents"\npath = "'+(native/'probe.rs').as_posix()+'"\n';manifest.write_text(m,encoding='utf-8',newline='\n')
patch=''.join(difflib.unified_diff(original.splitlines(keepends=True),s.splitlines(keepends=True),fromfile='a/icelines-wasm/src/lib.rs',tofile='b/icelines-wasm/src/lib.rs'))
(out/'candidate.patch').write_text(patch,encoding='utf-8')
meta={'consumer_revision':revision,'original_archive_sha256':hashlib.sha256(raw).hexdigest(),'original_lib_sha256':hashlib.sha256(original.encode()).hexdigest(),'candidate_lib_sha256':hashlib.sha256(lib.read_bytes()).hexdigest(),'native_probe_sha256':hashlib.sha256((native/'probe.rs').read_bytes()).hexdigest(),'extended_allocator_sha256':hashlib.sha256((native/'allocator.rs').read_bytes()).hexdigest(),'normalization_body_sha256':hashlib.sha256(body.encode()).hexdigest(),'normalization_copy_exact':True,'manifest_sha256':hashlib.sha256(manifest.read_bytes()).hexdigest(),'original_lock_sha256':hashlib.sha256((out/'Cargo.lock').read_bytes()).hexdigest(),'original_allocator_prefix_sha256':hashlib.sha256(allocator).hexdigest(),'snapshot_scope':'Isolated opt-in prototype, native diagnostic API/counter extension only; consumer unchanged'}
(out/'source.json').write_text(json.dumps(meta,indent=2)+'\n',encoding='utf-8');print(json.dumps(meta))
