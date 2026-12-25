"""List imports in the app's TypeScript code that point to files that no longer exist."""
import os
import re
import sys

APP = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', 'apps', 'readest-app')
SRC = os.path.normpath(os.path.join(APP, 'src'))
IMPORT = re.compile(r"""(?:from\s+|import\s*\(\s*|import\s+|vi\.mock\(\s*)['"]((?:@/|\.\.?/)[^'"]+)['"]""")
ENDINGS = ('', '.ts', '.tsx', '.js', '.mjs', '.json', '.d.ts', '/index.ts', '/index.tsx')


def exists(target):
    return any(os.path.isfile(target + ending) for ending in ENDINGS)


def main():
    with_tests = '--tests' in sys.argv
    count = 0
    for folder, _, names in os.walk(SRC):
        if '__tests__' in folder and not with_tests:
            continue
        for name in names:
            if not name.endswith(('.ts', '.tsx')):
                continue
            path = os.path.join(folder, name)
            with open(path, encoding='utf-8') as handle:
                text = handle.read()
            for spec in sorted(set(IMPORT.findall(text))):
                spec = spec.split('?')[0]
                base = SRC + spec[1:] if spec.startswith('@/') else os.path.join(folder, spec)
                if not exists(os.path.normpath(base)):
                    print(f'{os.path.relpath(path, SRC)}: {spec}')
                    count += 1
    print(count, 'dangling imports')
    return 1 if count else 0


if __name__ == '__main__':
    sys.exit(main())
