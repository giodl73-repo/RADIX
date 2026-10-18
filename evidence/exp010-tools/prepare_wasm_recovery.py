from pathlib import Path
import os
consumer=Path(r'C:/Users/giodl/.codex/worktrees/miser-read/icelines')
for crate in consumer.glob('icelines-*'):
    if crate.is_dir():
        for relative in ['src/lib.rs','Cargo.toml']:
            p=crate/relative
            if p.exists():os.utime(p,None)
source=Path('target/build_browser_storage_wasm.py').read_text(encoding='utf-8')
lines=source.splitlines()
lines=["variants=[('sparse-recovery',Path(r'C:/Users/giodl/.codex/worktrees/miser-read/icelines'),True)]" if line.startswith('variants=') else line for line in lines]
Path('target/build_browser_storage_wasm_recovery.py').write_text('\n'.join(lines)+'\n',encoding='utf-8',newline='\n')
