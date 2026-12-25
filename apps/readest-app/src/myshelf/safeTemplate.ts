import * as nunjucks from 'nunjucks';

/**
 * Runs a Nunjucks template without `eval`. Nunjucks normally turns a template
 * into JavaScript and executes that, which would force the whole app to allow
 * `unsafe-eval`. Its parser is used as it is; the tree that the parser returns
 * is walked here instead. Unknown template features stop with a clear message.
 */
interface TemplateNode {
  typename: string;
  children?: TemplateNode[];
  value?: unknown;
  [field: string]: unknown;
}

interface Environment {
  opts: object;
  getFilter(name: string): (...args: unknown[]) => unknown;
  getTest(name: string): (...args: unknown[]) => unknown;
}

const { parser } = nunjucks as unknown as {
  parser: { parse(source: string, extensions: unknown[], options: object): TemplateNode };
};

// A template such as {% for %} inside {% for %} over long lists must not hang the app.
const MAX_STEPS = 5_000_000;
const HIDDEN = new Set(['constructor', '__proto__', 'prototype']);

type Scope = Map<string, unknown>;

export const renderTemplate = (environment: unknown, source: string, data: object): string => {
  const env = environment as Environment;
  let steps = 0;
  const node = (value: unknown) => value as TemplateNode;
  const text = (value: unknown) => (value === undefined || value === null ? '' : String(value));

  const lookup = (name: string, scopes: Scope[]): unknown => {
    for (let i = scopes.length - 1; i >= 0; i--) {
      if (scopes[i]!.has(name)) return scopes[i]!.get(name);
    }
    return undefined;
  };

  const member = (target: unknown, key: unknown): unknown => {
    if (target === undefined || target === null) return undefined;
    if (HIDDEN.has(String(key))) throw new Error(`"${String(key)}" is not available in templates`);
    const value = (Object(target) as Record<string, unknown>)[String(key)];
    // Methods of plain text and lists are allowed (`title.toUpperCase()`), bound to their owner.
    return typeof value === 'function' ? value.bind(target) : value;
  };

  const compare = (left: unknown, type: string, right: unknown): boolean => {
    const [a, b] = [left as number, right as number];
    switch (type) {
      case '==':
        return left == right;
      case '!=':
        return left != right;
      case '===':
        return left === right;
      case '!==':
        return left !== right;
      case '<':
        return a < b;
      case '>':
        return a > b;
      case '<=':
        return a <= b;
      case '>=':
        return a >= b;
      default:
        throw new Error(`Unknown comparison "${type}"`);
    }
  };

  const args = (list: unknown, scopes: Scope[]) =>
    (node(list).children ?? []).map((child) => evaluate(child, scopes));

  const evaluate = (n: TemplateNode, scopes: Scope[]): unknown => {
    if (++steps > MAX_STEPS) throw new Error('The template takes too long');
    const pair = (): [number, number] => [
      evaluate(node(n['left']), scopes) as number,
      evaluate(node(n['right']), scopes) as number,
    ];
    switch (n.typename) {
      case 'Literal':
        return n.value;
      case 'Symbol':
        return lookup(String(n.value), scopes);
      case 'Group':
        return evaluate(n.children![0]!, scopes);
      case 'Array':
        return n.children!.map((child) => evaluate(child, scopes));
      case 'KeywordArgs':
      case 'Dict':
        return Object.fromEntries(
          n.children!.map((child) => {
            const key = node(child['key']);
            const name = key.typename === 'Symbol' ? key.value : evaluate(key, scopes);
            return [String(name), evaluate(node(child['value']), scopes)];
          }),
        );
      case 'LookupVal':
        return member(evaluate(node(n['target']), scopes), evaluate(node(n['val']), scopes));
      case 'InlineIf':
        if (evaluate(node(n['cond']), scopes)) return evaluate(node(n['body']), scopes);
        return n['else_'] ? evaluate(node(n['else_']), scopes) : '';
      case 'Filter':
        return env.getFilter(String(node(n['name']).value))(...args(n['args'], scopes));
      case 'FunCall': {
        const called = evaluate(node(n['name']), scopes);
        if (typeof called !== 'function') throw new Error('The template calls something unknown');
        return called(...args(n['args'], scopes));
      }
      case 'Is': {
        const right = node(n['right']);
        const name = right.typename === 'FunCall' ? node(right['name']).value : right.value;
        const extra = right.typename === 'FunCall' ? args(right['args'], scopes) : [];
        return env.getTest(String(name))(evaluate(node(n['left']), scopes), ...extra) === true;
      }
      case 'In': {
        const item = evaluate(node(n['left']), scopes);
        const list = evaluate(node(n['right']), scopes);
        if (typeof list === 'string' || Array.isArray(list)) return list.includes(item as string);
        return typeof list === 'object' && list !== null && String(item) in list;
      }
      case 'Compare': {
        let left = evaluate(node(n['expr']), scopes);
        let result: unknown = left;
        for (const op of n['ops'] as TemplateNode[]) {
          const right = evaluate(node(op['expr']), scopes);
          result = compare(left, String(op['type']), right);
          if (!result) return false;
          left = right;
        }
        return result;
      }
      case 'And':
        return evaluate(node(n['left']), scopes) && evaluate(node(n['right']), scopes);
      case 'Or':
        return evaluate(node(n['left']), scopes) || evaluate(node(n['right']), scopes);
      case 'Not':
        return !evaluate(node(n['target']), scopes);
      case 'Neg':
        return -(evaluate(node(n['target']), scopes) as number);
      case 'Pos':
        return +(evaluate(node(n['target']), scopes) as number);
      case 'Add': {
        const [a, b] = pair();
        return a + b;
      }
      case 'Concat':
        return pair().map(text).join('');
      case 'Sub': {
        const [a, b] = pair();
        return a - b;
      }
      case 'Mul': {
        const [a, b] = pair();
        return a * b;
      }
      case 'Div': {
        const [a, b] = pair();
        return a / b;
      }
      case 'FloorDiv': {
        const [a, b] = pair();
        return Math.floor(a / b);
      }
      case 'Mod': {
        const [a, b] = pair();
        return a % b;
      }
      case 'Pow': {
        const [a, b] = pair();
        return a ** b;
      }
      default:
        throw new Error(`"${n.typename}" is not supported in templates`);
    }
  };

  const loop = (n: TemplateNode, scopes: Scope[]): string => {
    const source = evaluate(node(n['arr']), scopes);
    const names = node(n['name']);
    const isMap = source instanceof Map || (typeof source === 'object' && !Array.isArray(source));
    const items: unknown[] = !source
      ? []
      : isMap
        ? source instanceof Map
          ? [...source]
          : Object.entries(source as object)
        : Array.from(source as Iterable<unknown>);
    if (items.length === 0) return n['else_'] ? run(node(n['else_']), scopes) : '';
    let out = '';
    items.forEach((item, i) => {
      const scope: Scope = new Map();
      scope.set('loop', {
        index: i + 1,
        index0: i,
        revindex: items.length - i,
        revindex0: items.length - i - 1,
        first: i === 0,
        last: i === items.length - 1,
        length: items.length,
      });
      if (names.typename === 'Array') {
        names.children!.forEach((name, at) => {
          scope.set(String(name.value), (item as unknown[])[at]);
        });
      } else {
        scope.set(String(names.value), item);
      }
      out += run(node(n['body']), [...scopes, scope]);
    });
    return out;
  };

  const run = (n: TemplateNode, scopes: Scope[]): string => {
    if (++steps > MAX_STEPS) throw new Error('The template takes too long');
    switch (n.typename) {
      case 'Root':
      case 'NodeList':
        return n.children!.map((child) => run(child, scopes)).join('');
      case 'Output':
        return n
          .children!.map((child) =>
            child.typename === 'TemplateData' ? text(child.value) : text(evaluate(child, scopes)),
          )
          .join('');
      case 'If':
        if (evaluate(node(n['cond']), scopes)) return run(node(n['body']), scopes);
        return n['else_'] ? run(node(n['else_']), scopes) : '';
      case 'For':
        return loop(n, scopes);
      case 'Set': {
        const value = n['value']
          ? evaluate(node(n['value']), scopes)
          : run(node(node(n['body'])['body'] ?? n['body']), scopes);
        for (const target of n['targets'] as TemplateNode[]) {
          scopes[scopes.length - 1]!.set(String(target.value), value);
        }
        return '';
      }
      default:
        throw new Error(`"${n.typename}" is not supported in templates`);
    }
  };

  return run(parser.parse(source, [], env.opts), [new Map(Object.entries(data))]);
};
