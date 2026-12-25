"""Changes the name the user sees from Readest to MyShelf, in the texts and in every
translation. Only texts inside _('...') and the translation files are touched. The credit
lines in the About window name Readest on purpose and are left alone.

    python -I scripts/dev/rename_app.py apps/readest-app
"""
import json
import re
import sys
from pathlib import Path

root = Path(sys.argv[1])
KEEP = {"Based on Readest"}
# How Readest is written in languages that spell it with their own letters.
OTHER_SPELLINGS = ["রিডেস্ট", "रीडेस्ट", "रिडेस्ट", "ریدست", "רידסט", "ரீடெஸ்ட்", "ரீடஸ்ட்", "রিডেষ্ট"]
changed = 0
for path in [*root.glob("src/**/*.ts"), *root.glob("src/**/*.tsx")]:
    if not path.is_file():  # some folders are named like a source file
        continue
    text = path.read_text(encoding="utf-8")
    def fix(m):
        return m.group(0) if m.group(2) in KEEP else m.group(1) + m.group(2).replace("Readest", "MyShelf") + m.group(3)
    new = re.sub(r"(\b_\(\s*')((?:[^'\\]|\\.)*Readest(?:[^'\\]|\\.)*)(')", fix, text)
    new = re.sub(r'(\b_\(\s*")((?:[^"\\]|\\.)*Readest(?:[^"\\]|\\.)*)(")', fix, new)
    if new != text:
        path.write_text(new, encoding="utf-8", newline="\n")
        changed += 1
odd = []
for path in root.glob("public/locales/*/translation.json"):
    data = json.loads(path.read_text(encoding="utf-8"))
    out = {}
    for key, value in data.items():
        if "Readest" in key and key not in KEEP:
            for word in ["Readest", *OTHER_SPELLINGS]:
                value = value.replace(word, "MyShelf")
            key = key.replace("Readest", "MyShelf")
            if value and "MyShelf" not in value:
                odd.append(f"{path.parent.name}: {key} -> {value}")
        out[key] = value
    path.write_text(json.dumps(out, ensure_ascii=False, indent=2) + "\n", encoding="utf-8", newline="\n")
print(changed, "source files changed;", len(odd), "translations without the name")
sys.stdout.reconfigure(encoding="utf-8")
print("\n".join(odd[:40]))
