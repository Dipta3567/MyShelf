"""Sort the tests that mention missing modules.

dead  = imports a missing module directly, so it tests code that was removed
stale = only mocks a missing module, so it still tests code that is kept
"""
import pathlib
import re
import sys

ROOT = pathlib.Path('src')
EXT = ('', '.ts', '.tsx', '.js', '.mjs', '.json', '/index.ts', '/index.tsx')


def missing(test, spec):
    if spec.startswith('@/components/ui/'):
        return False
    if spec.startswith('@/'):
        base = ROOT / spec[2:]
    elif spec.startswith('.'):
        base = test.parent / spec
    else:
        return False
    return not any(pathlib.Path(f'{base}{ext}').is_file() for ext in EXT)


for test in sorted((ROOT / '__tests__').rglob('*.ts*')):
    if not test.is_file():
        continue
    text = test.read_text(encoding='utf-8')
    imports = re.findall(r"^\s*(?:import\b|\}|export\b)[^'\n]*from '([^']+)'", text, re.M)
    imports += re.findall(r"import\('([^']+)'\)", re.sub(r"typeof import\('[^']+'\)", '', text))
    mocks = re.findall(r"vi\.(?:mock|doMock)\(\s*'([^']+)'", text)
    dead = sorted({s for s in imports if missing(test, s)})
    stale = sorted({s for s in mocks if missing(test, s)})
    kind = 'dead' if dead else 'stale' if stale else None
    if kind and (len(sys.argv) < 2 or sys.argv[1] == kind):
        print(kind, test.as_posix(), ' '.join(dead or stale))
