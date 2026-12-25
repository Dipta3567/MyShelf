import { convertFileSrc, invoke } from '@tauri-apps/api/core';
import type { Box } from './layout';

/** Video and sound inside a PDF, found by the library engine (crates/myshelf-core/src/pdf_media.rs). */
export interface Medium {
  /** The page of the file, from 0. */
  page: number;
  /** Left, bottom, right, top in the PDF's own coordinates. */
  area: Box;
  name: string;
  kind: 'video' | 'audio' | 'flash';
  ending: string;
  place: 'inside' | 'beside' | 'missing';
}

interface Answer {
  media: Medium[];
  file: string | null;
  problem: string | null;
}

export type ListedMedium = Medium & { number: number };

export const listMedia = async (path: string, password: string): Promise<ListedMedium[]> => {
  const answer = await invoke<Answer>('pdf_media', { path, password, number: null });
  if (answer.problem) throw new Error(answer.problem);
  return answer.media.map((medium, number) => ({ ...medium, number }));
};

/** Copies one video or sound out of the PDF, and returns the path of the copy. */
export const takeMedium = async (
  path: string,
  password: string,
  number: number,
): Promise<string> => {
  const answer = await invoke<Answer>('pdf_media', { path, password, number });
  if (!answer.file) throw new Error(answer.problem ?? 'No file');
  return answer.file;
};

/**
 * Where something on the page is, in percent of the visible page. Null when it is
 * outside, for example on the other half of a split page.
 */
export const placeOnPage = (
  area: Box,
  view: Box,
  rotate: number,
): { left: number; top: number; width: number; height: number } | null => {
  const [vl, vb, vr, vt] = view;
  const l = Math.max(area[0], vl);
  const b = Math.max(area[1], vb);
  const r = Math.min(area[2], vr);
  const t = Math.min(area[3], vt);
  if (r - l < 1 || t - b < 1) return null;
  const x0 = ((l - vl) / (vr - vl)) * 100;
  const x1 = ((r - vl) / (vr - vl)) * 100;
  const y0 = ((vt - t) / (vt - vb)) * 100;
  const y1 = ((vt - b) / (vt - vb)) * 100;
  const box = (left: number, top: number, right: number, bottom: number) => ({
    left,
    top,
    width: right - left,
    height: bottom - top,
  });
  switch (((rotate % 360) + 360) % 360) {
    case 90:
      return box(100 - y1, x0, 100 - y0, x1);
    case 180:
      return box(100 - x1, 100 - y1, 100 - x0, 100 - y0);
    case 270:
      return box(y0, 100 - x1, y1, 100 - x0);
    default:
      return box(x0, y0, x1, y1);
  }
};

export interface MediaWords {
  play: string;
  save: string;
  close: string;
  flash: string;
  missing: (name: string) => string;
  cannotPlay: string;
}

const CSS = `
.myshelf-media { position: absolute; z-index: 5; }
.myshelf-media-play { position: absolute; inset: 0; margin: auto; width: 56px; height: 56px; max-width: 100%; max-height: 100%;
  border: 2px solid #fff; border-radius: 50%; background: #000c; color: #fff; font-size: 22px; line-height: 1; cursor: pointer; padding: 0 0 0 4px; }
.myshelf-media-play:focus-visible, .myshelf-media-bar button:focus-visible { outline: 3px solid #6aa9ff; outline-offset: 2px; }
.myshelf-media video { width: 100%; height: 100%; background: #000; display: block; }
.myshelf-media audio { position: absolute; left: 0; top: 0; width: 300px; height: 44px; }
.myshelf-media-bar { position: absolute; right: 0; bottom: 100%; display: flex; gap: 4px; padding: 4px; }
.myshelf-media-bar button { white-space: nowrap; font: 13px system-ui, sans-serif; min-height: 32px; padding: 0 10px; border: 1px solid #fff; border-radius: 6px; background: #000d; color: #fff; cursor: pointer; }
.myshelf-media-note { position: absolute; left: 0; top: 0; min-width: 220px; max-width: 320px; font: 13px/1.4 system-ui, sans-serif; padding: 10px; border: 1px solid #fff; border-radius: 6px; background: #000d; color: #fff; }
`;

/**
 * Puts a play button over each video and sound of a page. Nothing is copied out, and
 * nothing plays, before I press the button.
 */
export const addPlayers = (
  doc: Document,
  media: { medium: ListedMedium; at: NonNullable<ReturnType<typeof placeOnPage>> }[],
  words: MediaWords,
  take: (number: number) => Promise<string>,
  save: (path: string, name: string) => void,
): void => {
  if (media.length === 0 || doc.querySelector('.myshelf-media')) return;
  const style = doc.createElement('style');
  style.textContent = CSS;
  doc.head.append(style);
  doc.body.style.position = 'relative';
  for (const { medium, at } of media) {
    const holder = doc.createElement('div');
    holder.className = 'myshelf-media';
    // Highlights and saved places must not count this layer.
    holder.setAttribute('cfi-inert', '');
    for (const side of ['left', 'top', 'width', 'height'] as const) {
      holder.style[side] = `${at[side]}%`;
    }
    // A click on the player must not turn the page.
    for (const type of [
      'pointerdown',
      'pointerup',
      'mousedown',
      'mouseup',
      'click',
      'touchstart',
    ]) {
      holder.addEventListener(type, (event) => event.stopPropagation());
    }
    const button = (label: string, className: string, run: () => void) => {
      const element = doc.createElement('button');
      element.type = 'button';
      element.className = className;
      element.addEventListener('click', run);
      element.append(label);
      return element;
    };
    const note = (text: string) => {
      const element = doc.createElement('div');
      element.className = 'myshelf-media-note';
      element.setAttribute('role', 'alert');
      element.textContent = text;
      return element;
    };
    const showButton = () => {
      const play = button('▶', 'myshelf-media-play', () => void start());
      const label = `${words.play}${medium.name ? `: ${medium.name}` : ''}`;
      play.setAttribute('aria-label', label);
      play.title = label;
      holder.replaceChildren(play);
    };
    const start = async () => {
      if (medium.kind === 'flash') return holder.append(note(words.flash));
      if (medium.place === 'missing') return holder.append(note(words.missing(medium.name)));
      try {
        const path = await take(medium.number);
        const player = doc.createElement(medium.kind === 'audio' ? 'audio' : 'video');
        player.controls = true;
        player.setAttribute('playsinline', '');
        const name = medium.name || `sound.${path.split('.').pop()}`;
        const bar = doc.createElement('div');
        bar.className = 'myshelf-media-bar';
        bar.append(
          button(words.save, '', () => save(path, name)),
          button(words.close, '', showButton),
        );
        player.addEventListener('error', () => holder.append(note(words.cannotPlay)));
        player.src = convertFileSrc(path);
        holder.replaceChildren(player, bar);
        await player.play().catch((error: unknown) => {
          // The error event above tells about a bad file. Otherwise the controls are there.
          console.warn('The player did not start by itself:', error);
        });
      } catch (error) {
        holder.append(note(error instanceof Error ? error.message : String(error)));
      }
      return undefined;
    };
    showButton();
    doc.body.append(holder);
  }
};
