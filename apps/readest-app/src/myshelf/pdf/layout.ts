/** How the pages of a PDF are cut before they are shown. The file itself never changes. */

/** `[left, bottom, right, top]` in the PDF's own coordinates, as in the PDF standard. */
export type Box = [number, number, number, number];

export interface PageCut {
  crop: 'off' | 'auto' | 'own';
  /** For "own": how much to cut from each side, in percent of the page. */
  margins: { top: number; right: number; bottom: number; left: number };
  /** Show each half of a wide scan as its own page. */
  split: boolean;
}

export const NO_CUT: PageCut = {
  crop: 'off',
  margins: { top: 0, right: 0, bottom: 0, left: 0 },
  split: false,
};

/** A short name for this cut, for a file or folder name. Whole pages have no name. */
export const cutName = ({ crop, margins, split }: PageCut): string => {
  const { top, right, bottom, left } = margins;
  const own = crop === 'own' ? `-${[top, right, bottom, left].join('-')}` : '';
  return `${crop === 'off' ? '' : `_${crop}${own}`}${split ? '_split' : ''}`;
};

/** Never cut away more than this from one side, so that something always stays. */
export const MOST_MARGIN = 45;

type Sides = [top: number, right: number, bottom: number, left: number];

/** Cuts a part (0 to 1) from each side as I see the page, also when the PDF turns it. */
export const cutSides = (box: Box, seen: Sides, rotation: number): Box => {
  const turns = (((rotation / 90) % 4) + 4) % 4;
  const side = (i: number) => seen[(i + turns) % 4]!;
  const [left, bottom, right, top] = box;
  const width = right - left;
  const height = top - bottom;
  return [
    left + width * side(3),
    bottom + height * side(2),
    right - width * side(1),
    top - height * side(0),
  ];
};

export const union = (a: Box, b: Box): Box => [
  Math.min(a[0], b[0]),
  Math.min(a[1], b[1]),
  Math.max(a[2], b[2]),
  Math.max(a[3], b[3]),
];

export const isWide = (box: Box, rotation: number): boolean => {
  const width = box[2] - box[0];
  const height = box[3] - box[1];
  return rotation % 180 === 0 ? width > height * 1.05 : height > width * 1.05;
};

/** The left (0) or right (1) half as I see the page. */
export const half = (box: Box, which: 0 | 1, rotation: number): Box =>
  cutSides(box, which === 0 ? [0, 0.5, 0, 0] : [0, 0, 0, 0.5], rotation);

/**
 * Finds the printed part of a small picture of the page: everything that differs from the paper.
 * Returns pixels `[left, top, right, bottom]`, or null for an empty page.
 */
export const printedArea = (
  pixels: Uint8ClampedArray,
  width: number,
  height: number,
): [number, number, number, number] | null => {
  // The paper is the most common colour along the edge of the page.
  const edge = new Map<number, number>();
  const colour = (x: number, y: number) => {
    const i = (y * width + x) * 4;
    return ((pixels[i]! >> 4) << 8) | ((pixels[i + 1]! >> 4) << 4) | (pixels[i + 2]! >> 4);
  };
  const count = (x: number, y: number) => {
    const c = colour(x, y);
    edge.set(c, (edge.get(c) ?? 0) + 1);
  };
  for (let x = 0; x < width; x++) {
    count(x, 0);
    count(x, height - 1);
  }
  for (let y = 0; y < height; y++) {
    count(0, y);
    count(width - 1, y);
  }
  const paper = [...edge].sort((a, b) => b[1] - a[1])[0]?.[0] ?? 0xfff;
  const [red, green, blue] = [paper >> 8, (paper >> 4) & 15, paper & 15];
  const printed = (x: number, y: number) => {
    const c = colour(x, y);
    const far = Math.max(
      Math.abs((c >> 8) - red),
      Math.abs(((c >> 4) & 15) - green),
      Math.abs((c & 15) - blue),
    );
    return far > 2;
  };
  let [left, top, right, bottom] = [width, height, -1, -1];
  for (let y = 0; y < height; y++) {
    for (let x = 0; x < width; x++) {
      if (!printed(x, y)) continue;
      if (x < left) left = x;
      if (x > right) right = x;
      if (y < top) top = y;
      if (y > bottom) bottom = y;
    }
  }
  return right < 0 ? null : [left, top, right + 1, bottom + 1];
};

/** Which pages are looked at to find margins that fit the whole book. */
export const samplePages = (pages: number, most = 10): number[] => {
  if (pages <= most) return Array.from({ length: pages }, (_, i) => i + 1);
  // Not the cover, and as many odd as even pages: books often have other margins there.
  const step = (pages - 2) / most;
  const chosen = new Set<number>();
  for (let i = 0; i < most; i++) {
    const page = 2 + Math.floor(i * step);
    chosen.add(page % 2 === i % 2 ? page : page + 1);
  }
  return [...chosen];
};

/** One shown page: the page of the file (from 1), and which half of it. */
export interface Shown {
  page: number;
  half: 0 | 1 | null;
}

export const shownPages = (wide: boolean[], rightToLeft: boolean): Shown[] =>
  wide.flatMap((isWidePage, i): Shown[] =>
    isWidePage
      ? [
          { page: i + 1, half: rightToLeft ? 1 : 0 },
          { page: i + 1, half: rightToLeft ? 0 : 1 },
        ]
      : [{ page: i + 1, half: null }],
  );
