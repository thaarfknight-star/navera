#!/usr/bin/env python3
import json, re, sys
from pathlib import Path

root = Path(__file__).resolve().parent.parent

cargo = (root / 'Cargo.toml').read_text(encoding='utf-8')
m = re.search(r'(?m)^version\s*=\s*"([^"]+)"', cargo)
assert m, 'version not found in Cargo.toml'
v_cargo = m.group(1)

v_pkg = json.loads((root / 'package.json').read_text(encoding='utf-8'))['version']
v_app = json.loads((root / 'crates/navera-app/tauri.conf.json').read_text(encoding='utf-8'))['version']
v_setup = json.loads((root / 'crates/navera-setup/tauri.conf.json').read_text(encoding='utf-8'))['version']

versions = {
    'Cargo.toml': v_cargo,
    'package.json': v_pkg,
    'crates/navera-app/tauri.conf.json': v_app,
    'crates/navera-setup/tauri.conf.json': v_setup,
}
unique = set(versions.values())
if len(unique) != 1:
    print('VERSION MISMATCH:', versions)
    sys.exit(1)
print(f'All versions synced: {v_cargo}')
