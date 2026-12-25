"""Asks the public database osv.dev for known weaknesses of the Rust packages in Cargo.lock.

    python scripts/dev/rust_audit.py [Cargo.lock ...]
Sends only names and versions of public packages. Needs the internet, so it runs only when started by hand.
"""
import json
import re
import sys
import urllib.request

FILES = sys.argv[1:] or ["Cargo.lock", "crates/myshelf-core/Cargo.lock"]


def post(address, data):
    request = urllib.request.Request(address, json.dumps(data).encode(), {"Content-Type": "application/json"})
    with urllib.request.urlopen(request, timeout=60) as answer:
        return json.load(answer)


packages = set()
for name in FILES:
    with open(name, encoding="utf-8") as lock:
        packages |= set(re.findall(r'\[\[package\]\]\nname = "([^"]+)"\nversion = "([^"]+)"\nsource = "registry', lock.read()))
packages = sorted(packages)
found = {}
for start in range(0, len(packages), 500):
    part = packages[start:start + 500]
    answers = post("https://api.osv.dev/v1/querybatch", {"queries": [{"package": {"name": n, "ecosystem": "crates.io"}, "version": v} for n, v in part]})
    for package, answer in zip(part, answers["results"]):
        for weakness in answer.get("vulns", []):
            found.setdefault(weakness["id"], []).append(package)
print(f"{len(packages)} packages, {len(found)} entries")
for number, where in sorted(found.items()):
    with urllib.request.urlopen(f"https://api.osv.dev/v1/vulns/{number}", timeout=60) as answer:
        entry = json.load(answer)
    kind = next((a.get("database_specific", {}).get("informational") for a in entry.get("affected", []) if a.get("database_specific")), None)
    fixed = sorted({e["fixed"] for a in entry.get("affected", []) for r in a.get("ranges", []) for e in r["events"] if "fixed" in e})
    print(number, "|", ", ".join(f"{n} {v}" for n, v in where), "|", kind or "WEAKNESS", "|", entry.get("summary", ""), "| fixed in", ", ".join(fixed) or "-")
