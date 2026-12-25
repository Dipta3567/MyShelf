"""Writes UPSTREAM_CHANGES.md: every file of Readest that MyShelf changed or removed.

    python scripts/dev/upstream_changes.py

The list comes from git, so it cannot be out of date. Only the reasons are written by hand.
"""
import collections
import pathlib
import subprocess

BASE = "cefdc9eddc68f7d47cb32d0dd6df387fe5f6e2ca"
ROOT = pathlib.Path(__file__).resolve().parents[2]
OWN = ("crates/", "docs/", "scripts/env", "scripts/dev", "scripts/fixtures", "scripts/android-", "release/",
       "apps/readest-app/src/myshelf/", "apps/readest-app/src/__tests__/myshelf/", "apps/readest-app/src-tauri/src/myshelf",
       "DEPENDENCIES.md", "UPSTREAM_CHANGES.md", "NOTICE.md", "THIRD-PARTY-LICENSES.md")

INTRO = f"""# Changes to Readest's own files

Base: Readest tag `v0.12.26`, commit `{BASE}`.

Made by `python scripts/dev/upstream_changes.py` from git. Run it again after changing a Readest file.
MyShelf's own code is in `crates/myshelf-core`, `apps/readest-app/src/myshelf`, `apps/readest-app/src-tauri/src/myshelf.rs` and `scripts`.

## Why

| Change | Reason |
|---|---|
| Accounts, payments, cloud storage, sharing by server, AI and tracking removed | The app is free, offline and private |
| All requests go through `src/myshelf/http.ts` | One gate with a switch per feature, closed by default |
| Name, icon, app id and `myshelf://` links | Readest's name and logo are not used. It can be installed beside Readest |
| `AuthContext`, sync hooks and similar files kept, but always "signed out" | Hundreds of files use them. An empty version keeps later updates from Readest possible |
| `appService.mergeCopies` is off | Every file stays its own book |
| `src/app/library/page.tsx` shows `src/myshelf/library/LibraryScreen` | The new library. Readest's old shelf stays in the source, unused |
| `bookDataStore`, `readerStore` | The reader reports the position to the library, and asks it where a moved book is |
| Scripts inside books never run, templates work without `eval` | Security |
| Word Lens lists moved from `data/wordlens` to `public/wordlens` | They are part of the app, so nothing is downloaded |
| Android: no billing, no "install packages", own package name | Fewer permissions |

Not downloaded: submodule `apps/readest-app/.claude/skills/gstack` (third-party AI skill pack, not needed to build).
"""


def changed():
    out = subprocess.run(["git", "diff", "--name-status", "-M", BASE, "HEAD"], cwd=ROOT, capture_output=True,
                         text=True, encoding="utf-8", check=True).stdout
    for line in out.splitlines():
        state, *names = line.split("\t")
        yield state[0], names


def main():
    groups = collections.defaultdict(list)
    for state, names in changed():
        if state == "A" or names[-1].startswith(OWN) and names[0].startswith(OWN):
            continue
        groups[state].append(" → ".join(f"`{n}`" for n in names))
    text = INTRO
    for state, title in (("M", "Changed"), ("R", "Moved or renamed"), ("D", "Removed")):
        text += f"\n## {title} ({len(groups[state])})\n\n" + "\n".join(f"- {n}" for n in sorted(groups[state])) + "\n"
    (ROOT / "UPSTREAM_CHANGES.md").write_text(text, encoding="utf-8", newline="\n")
    print({k: len(v) for k, v in groups.items()})


main()
