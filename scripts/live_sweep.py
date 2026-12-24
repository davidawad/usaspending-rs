#!/usr/bin/env python3
"""Call every endpoint once with its contract example and report HTTP status.

Usage: python3 -I scripts/live_sweep.py OUT_DIR [group ...]
Writes OUT_DIR/<group>.<name>.json (response body) and OUT_DIR/summary.tsv.
Paces 300 ms between requests. Skips download job starters unless --downloads.
"""
import json, pathlib, subprocess, sys, time, urllib.request, urllib.error

ROOT = pathlib.Path(__file__).resolve().parent.parent
BASE = "https://api.usaspending.gov"
args = [a for a in sys.argv[1:] if not a.startswith("--")]
out = pathlib.Path(args[0]); out.mkdir(parents=True, exist_ok=True)
groups = set(args[1:])
eps = json.loads(subprocess.check_output([sys.executable, "-I", str(ROOT / "scripts/gen_endpoints.py"), "--json"]))
JOB_STARTERS = {("download", n) for n in ("accounts", "assistance", "awards", "contract", "disaster",
                "disaster_recipients", "idv", "search", "transactions")} | {("bulk_download", "awards")}
rows = []
for e in eps:
    if groups and e["group"] not in groups:
        continue
    if (e["group"], e["name"]) in JOB_STARTERS and "--downloads" not in sys.argv:
        rows.append((e["group"], e["name"], "skip-job", "")); continue
    path = e["path"]
    for k, v in e["example_path"]:
        path = path.replace("{%s}" % k, urllib.request.quote(v, safe="/"))
    data = None
    if e["method"] != "GET":
        data = (e["example_body"] or "{}").encode()
        try: json.loads(data)
        except Exception: data = b"{}"
    q = ""
    if e["group"] == "download" and e["name"] == "status":
        q = "?file_name=nonexistent.zip"
    req = urllib.request.Request(BASE + path + q, data=data, method=e["method"],
                                 headers={"content-type": "application/json", "user-agent": "usaspending-rs-sweep"})
    t = time.time()
    try:
        with urllib.request.urlopen(req, timeout=120) as r:
            body, code = r.read(), r.status
    except urllib.error.HTTPError as err:
        body, code = err.read(), err.code
    except Exception as err:
        body, code = str(err).encode(), "ERR"
    (out / f"{e['group']}.{e['name']}.json").write_bytes(body)
    rows.append((e["group"], e["name"], str(code), f"{time.time()-t:.1f}s {len(body)}B"))
    print(*rows[-1], flush=True)
    time.sleep(0.3)
(out / "summary.tsv").write_text("".join("\t".join(r) + "\n" for r in rows))
