"""Prints the test files that failed in vitest JSON reports, one per line."""
import json, sys
for name in sys.argv[1:]:
    for f in json.load(open(name, encoding="utf-8"))["testResults"]:
        if f["status"] == "failed" or any(t["status"] == "failed" for t in f["assertionResults"]):
            print(f["name"].replace("\\", "/").split("readest-app/")[-1])
