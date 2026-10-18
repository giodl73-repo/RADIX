from pathlib import Path
import subprocess,hashlib,re,os,sys,json
variant,consumer=sys.argv[1:]
consumer=Path(consumer).resolve();revision=subprocess.check_output(["git","-C",str(consumer),"rev-parse","HEAD"],text=True).strip()
assert subprocess.check_output(["git","-C",str(consumer),"status","--porcelain"],text=True)==""
root=Path("adapters/icelines").resolve();output=Path("target/browser-storage-builds")/variant;output.mkdir(parents=True,exist_ok=False)
name="miser-browser-"+variant
manifest=(root/"Cargo.toml").read_text(encoding="utf-8").replace('name = "miser-icelines"','name = "'+name+'"')
for dep in ["icelines-core","icelines-data","icelines-sources","icelines-wasm"]:
 feature=', features = ["sparse-storage"]' if variant=="sparse" and dep=="icelines-wasm" else ""
 replacement=dep+' = { path = "'+(consumer/dep).as_posix()+'"'+feature+' }'
 manifest=re.sub(r'^'+dep+r' = .*$',replacement,manifest,flags=re.M)
manifest+='\n[[bin]]\nname = "'+name+'"\npath = "'+(root/"src/main.rs").as_posix()+'"\n'
(output/"Cargo.toml").write_text(manifest,encoding="utf-8",newline="\n")
lock=(root/"Cargo.lock").read_text(encoding="utf-8").replace('name = "miser-icelines"','name = "'+name+'"')
blocks=lock.split("[[package]]")
for i,block in enumerate(blocks):
 if re.search(r'^name = "icelines-',block,re.M):blocks[i]=re.sub(r'^source = .*\n','',block,flags=re.M)
lock='[[package]]'.join(blocks);(output/"Cargo.lock").write_text(lock,encoding="utf-8",newline="\n")
manifest_hash=hashlib.sha256((output/"Cargo.toml").read_bytes()).hexdigest();lock_hash=hashlib.sha256((output/"Cargo.lock").read_bytes()).hexdigest()
env=os.environ.copy();env.update(CARGO_INCREMENTAL="0",CARGO_PROFILE_DEV_DEBUG="0",CARGO_PROFILE_TEST_DEBUG="0",MISER_CONSUMER_REVISION=revision,MISER_CONSUMER_MANIFEST_SHA256=manifest_hash,MISER_CONSUMER_LOCK_SHA256=lock_hash)
log=Path("target/browser-sparse-"+variant+"-build.log")
with log.open("wb") as stream:p=subprocess.run(["cargo","+1.95.0","build","--manifest-path",str(output/"Cargo.toml"),"--locked","--offline","--target-dir","target/read-facade","-j","1"],env=env,stdout=stream,stderr=subprocess.STDOUT)
assert p.returncode==0,log.read_text(encoding="utf-8")[-6000:]
assert subprocess.check_output(["git","-C",str(consumer),"rev-parse","HEAD"],text=True).strip()==revision
assert subprocess.check_output(["git","-C",str(consumer),"status","--porcelain"],text=True)==""
exe=Path("target/read-facade/debug")/(name+".exe");meta={"variant":variant,"consumer_revision":revision,"consumer_clean":True,"manifest_sha256":manifest_hash,"lock_sha256":lock_hash,"executable_sha256":hashlib.sha256(exe.read_bytes()).hexdigest(),"profile":"debug","incremental":False,"dev_debug":0,"jobs":1}
(output/"build.json").write_text(json.dumps(meta,indent=2)+"\n",encoding="utf-8",newline="\n");print(json.dumps(meta))
