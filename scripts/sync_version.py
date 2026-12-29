#!/usr/bin/env python3
import json, re, sys
from pathlib import Path

if len(sys.argv) != 2:
    print('Usage: python3 scripts/sync_version.py <version>')
    sys.exit(1)

new_ver = sys.argv[1].lstrip('v')
root = Path(__file__).resolve().parent.parent

cargo_path = root / 'Cargo.toml'
cargo = cargo_path.read_text(encoding='utf-8')
cargo_new, n = re.subn(r'(?m)^(version\s*=\s*")([^"]+)(")', rf'\g<1>{new_ver}\g<3>', cargo, count=1)
assert n == 1, 'Failed to update Cargo.toml'
cargo_path.write_text(cargo_new, encoding='utf-8')

for rel in ['package.json', 'crates/navera-app/tauri.conf.json', 'crates/navera-setup/tauri.conf.json']:
    p = root / rel
    data = json.loads(p.read_text(encoding='utf-8'))
    data['version'] = new_ver
    p.write_text(json.dumps(data, indent=2) + '\n', encoding='utf-8')

print(f'Synced all manifests to {new_ver}')
