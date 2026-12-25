/**
 * The name for a private copy of a file that another app hands over. Only the last
 * part of its name counts, without anything that means a folder.
 */
export const copyName = (name: string): string => {
  let plain = name;
  // Written as codes, perhaps more than once.
  for (let i = 0; i < 5 && plain.includes('%'); i++) {
    try {
      plain = decodeURIComponent(plain);
    } catch {
      break;
    }
  }
  const last =
    plain
      .split(/[/\\:]/)
      .pop()!
      .replace(/[\u0000-\u001f\u007f%*?"<>|]/g, '')
      .replace(/^[.\s]+|[.\s]+$/g, '') || 'book';
  const letters = [...last];
  if (letters.length <= 80) return last;
  const ending = /\.\w{1,8}$/.exec(last)?.[0] ?? '';
  return letters.slice(0, 80 - ending.length).join('') + ending;
};

/** True if a finished address is still inside the folder that it was made for. */
export const isInside = (folder: string, path: string): boolean => {
  const parts = (value: string) => value.split(/[/\\]+/).filter((part) => part && part !== '.');
  const [outer, inner] = [parts(folder), parts(path)];
  return (
    !inner.includes('..') &&
    inner.length > outer.length &&
    outer.every((part, i) => part === inner[i])
  );
};
