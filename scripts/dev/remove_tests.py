"""Removes single test cases: python remove_tests.py list.txt

Each line of the list is path:line, where line is the one on which it(...) starts.
The project's formatter guarantees that a test ends on a line with the same indentation.
"""
import re, sys
from collections import defaultdict
wanted = defaultdict(list)
for row in open(sys.argv[1], encoding="utf-8").read().split():
    path, line = row.rsplit(":", 1)
    wanted[path].append(int(line) - 1)
for path, starts in wanted.items():
    lines = open(path, encoding="utf-8", newline="").read().split("\n")
    for start in sorted(set(starts), reverse=True):
        # vitest may point inside "it.each([...])(", so go back to the start of the statement.
        while not re.match(r"\s*(it|test)\b", lines[start]):
            start -= 1
        indent = re.match(r"\s*", lines[start]).group()
        end = next(i for i in range(start + 1, len(lines)) if re.match(re.escape(indent) + r"(\}|\)).*;\s*$", lines[i]))
        while start and re.match(r"\s*//", lines[start - 1]):
            start -= 1
        if start and not lines[start - 1].strip():
            start -= 1
        del lines[start:end + 1]
    open(path, "w", encoding="utf-8", newline="").write("\n".join(lines))
    print(path, "removed", len(set(starts)))
