"""Short list of failures from vitest's JSON reports: python unit_failures.py report1.json report2.json"""
import json, sys
sys.stdout.reconfigure(encoding="utf-8")
total = {}
for name in sys.argv[1:]:
    data = json.load(open(name, encoding="utf-8"))
    for k in ("numPassedTests", "numFailedTests", "numPendingTests"):
        total[k] = total.get(k, 0) + data[k]
    for f in data["testResults"]:
        bad = [t for t in f["assertionResults"] if t["status"] == "failed"]
        if bad or f["status"] == "failed":
            print(f["name"].replace("\\", "/").split("__tests__/")[-1], len(bad), "failed")
            if not bad:
                print("    ", (f.get("message") or "").strip().splitlines()[:1])
            for t in bad[:3]:
                print("   -", t["title"][:90], "|", (t["failureMessages"] or [""])[0].splitlines()[0][:150])
print(total)
sys.exit(1 if total.get("numFailedTests") else 0)
