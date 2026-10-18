from pathlib import Path
import subprocess,hashlib,json
root=Path.cwd();exe=root/'target/read-facade/debug/miser-browser-sparse.exe'
corpus=Path(r'C:/Users/giodl/.codex/worktrees/browser-wasm/icelines/target/wasm-validation-75e6ba97')
results=[]
def reject(label,cwd,source,output,needle):
    result=subprocess.run([str(exe),'browser-storage',str(source),str(output)],cwd=cwd,capture_output=True,text=True)
    raw=result.stdout+result.stderr
    assert result.returncode!=0 and needle in raw,(label,raw)
    (root/f'target/exp010-negative-{label}.log').write_text(raw,encoding='utf-8',newline='\n')
    results.append({'case':label,'rejected':True,'exit_code':result.returncode,'expected_reason':needle})
existing=root/'target/exp010-control-001.json';before=hashlib.sha256(existing.read_bytes()).hexdigest()
reject('overwrite',root,corpus,existing,'output already exists')
assert hashlib.sha256(existing.read_bytes()).hexdigest()==before
bad=root/'target/exp010-bad-catalog';bad.mkdir();(bad/'catalog.json').write_text('{}',encoding='utf-8')
output=root/'target/exp010-rejected-catalog.json';reject('catalog',root,bad,output,'catalog hash changed');assert not output.exists()
bad=root/'target/exp010-bad-package';bad.mkdir();data=(corpus/'catalog.json').read_bytes();(bad/'catalog.json').write_bytes(data)
first=bad/json.loads(data)['packages'][0]['url'];first.parent.mkdir(parents=True,exist_ok=True);first.write_bytes(b'broken')
output=root/'target/exp010-rejected-package.json';reject('package',root,bad,output,'input bytes changed');assert not output.exists()
fixture=root/'target/exp010-dirty-source';fixture.mkdir()
subprocess.run(['git','init','-q',str(fixture)],check=True)
for key,value in [('user.name','giodl73-repo'),('user.email','giodl73@gmail.com')]:
  subprocess.run(['git','-C',str(fixture),'config',key,value],check=True)
  assert subprocess.check_output(['git','-C',str(fixture),'config',key],text=True).strip()==value
(fixture/'seed').write_text('fixture',encoding='utf-8');subprocess.run(['git','-C',str(fixture),'add','seed'],check=True)
subprocess.run(['git','-C',str(fixture),'commit','-qm','test fixture'],check=True)
(fixture/'dirty').write_text('sentinel',encoding='utf-8');output=root/'target/exp010-rejected-dirty.json'
reject('dirty',fixture,corpus,output,'commit and clean MISER before evidence');assert not output.exists()
(root/'target/exp010-negatives.json').write_text(json.dumps({'checks':results,'overwrite_original_sha256':before},indent=2)+'\n',encoding='utf-8',newline='\n')
print(json.dumps(results))
