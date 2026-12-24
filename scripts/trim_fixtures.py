#!/usr/bin/env python3
"""Copy successful sweep responses into tests/fixtures/, trimming every array to 3 items.

Usage: python3 -I scripts/trim_fixtures.py SWEEP_DIR [FIXTURE_DIR]
"""
import json, pathlib, sys

src = pathlib.Path(sys.argv[1])
dst = pathlib.Path(sys.argv[2]) if len(sys.argv) > 2 else pathlib.Path(__file__).resolve().parent.parent / "tests/fixtures"
dst.mkdir(parents=True, exist_ok=True)

def trim(v):
    if isinstance(v, list):
        return [trim(x) for x in v[:3]]
    if isinstance(v, dict):
        return {k: trim(x) for k, x in v.items()}
    return v

n = 0
for line in (src / "summary.tsv").read_text().splitlines():
    g, name, code, _ = line.split("\t")
    if code != "200":
        continue
    try:
        v = json.loads((src / f"{g}.{name}.json").read_text())
    except Exception:
        continue
    (dst / f"{g}.{name}.json").write_text(json.dumps(trim(v), indent=1, ensure_ascii=False) + "\n")
    n += 1
print(n, "fixtures ->", dst)
