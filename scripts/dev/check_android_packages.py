"""Asks the free OSV database about known security problems in the libraries of the Android app.
It sends only the public names and versions of the libraries. Make the list first, in gen/android:

    ./gradlew --offline -q :app:dependencies --configuration arm64ReleaseRuntimeClasspath > deps.txt
    python scripts/dev/check_android_packages.py deps.txt
"""
import json
import re
import sys
import urllib.request

found = set()
for line in open(sys.argv[1], encoding="utf-8"):
    m = re.search(r"--- ([\w.\-]+:[\w.\-]+)(?::([^\s]+))?(?: -> ([^\s]+))?", line)
    if m and (m[3] or m[2]):
        version = m[3] or m[2]
        if not version.startswith("{"):
            found.add((m[1], version))
found = sorted(found)
ask = {"queries": [{"package": {"ecosystem": "Maven", "name": n}, "version": v} for n, v in found]}
request = urllib.request.Request("https://api.osv.dev/v1/querybatch", json.dumps(ask).encode(), {"Content-Type": "application/json"})
answers = json.load(urllib.request.urlopen(request, timeout=60))["results"]
assert len(answers) == len(found)
print(f"{len(found)} libraries asked")
for (name, version), answer in zip(found, answers):
    for v in answer.get("vulns", []):
        d = json.load(urllib.request.urlopen(f"https://api.osv.dev/v1/vulns/{v['id']}", timeout=60))
        fixed = [e["fixed"] for a in d["affected"] if a["package"]["name"] == name for r in a.get("ranges", []) for e in r["events"] if "fixed" in e]
        print(name, version, v["id"], d.get("database_specific", {}).get("severity"), "fixed in", fixed, "|", d.get("summary"))
