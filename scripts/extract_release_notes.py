#!/usr/bin/env python3
import json
import re
import sys
from pathlib import Path

root = Path(__file__).resolve().parent.parent
out_path = Path(sys.argv[1]) if len(sys.argv) > 1 else root / "release-out" / "RELEASE_NOTES.md"

version = json.loads((root / "package.json").read_text(encoding="utf-8"))["version"]
changelog = (root / "CHANGELOG.md").read_text(encoding="utf-8")

match = re.search(rf"(?ms)^## \[{re.escape(version)}\][^\n]*\n(.*?)(?=^## \[|\Z)", changelog)
body = match.group(1).strip() if match else f"Release v{version}"

out_path.parent.mkdir(parents=True, exist_ok=True)
out_path.write_text(f"## Navera v{version}\n\n{body}\n", encoding="utf-8")
print(f"Wrote release notes for v{version} to {out_path}")
