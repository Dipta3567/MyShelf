import { fetch as nativeFetch } from '@tauri-apps/plugin-http';
import { getNetworkPolicy } from '../network';

/**
 * Pictures that a book wants to load from the internet. The rules of the app
 * always block them, because loading one tells its server what I read. After I
 * press "Load Pictures From the Internet", they are fetched here for this one
 * book, until it is closed (a book gets a new key each time it is opened).
 */
const allowed = new Set<string>();
export const allowPictures = (bookKey: string) => void allowed.add(bookKey);
export const picturesAllowed = (bookKey: string) => allowed.has(bookKey);

const LARGEST = 15 << 20;
const MOST_STEPS = 4;

/** A book must not reach the router, a printer or this computer. */
export const isPublicAddress = (address: string): boolean => {
  if (!URL.canParse(address)) return false;
  const { protocol, hostname } = new URL(address);
  if (protocol !== 'https:' && protocol !== 'http:') return false;
  // Every number is refused, also a public one: pictures of real books have names.
  if (hostname.startsWith('[') || /^[\d.]+$/.test(hostname)) return false;
  return (
    hostname.includes('.') && !/\.(local|localhost|lan|home|internal|arpa)\.?$/i.test(hostname)
  );
};

const fetchPicture = async (address: string): Promise<Blob> => {
  let next = address;
  for (let step = 0; step < MOST_STEPS; step++) {
    if (!isPublicAddress(next)) throw new Error(`Not a public address: ${next}`);
    const answer = await nativeFetch(next, { maxRedirections: 0, credentials: 'omit' });
    const moved = answer.headers.get('location');
    if (answer.status >= 300 && answer.status < 400 && moved) {
      next = new URL(moved, next).href;
      continue;
    }
    if (!answer.ok) throw new Error(`The server answered ${answer.status}`);
    if (!/^image\//i.test(answer.headers.get('content-type') ?? ''))
      throw new Error('This is not a picture');
    if (Number(answer.headers.get('content-length') ?? 0) > LARGEST)
      throw new Error('This picture is too large');
    const picture = await answer.blob();
    if (picture.size > LARGEST) throw new Error('This picture is too large');
    return picture;
  }
  throw new Error('The address changes too often');
};

const toDataUrl = (picture: Blob): Promise<string> =>
  new Promise((good, bad) => {
    const reader = new FileReader();
    reader.onload = () => good(String(reader.result));
    reader.onerror = () => bad(reader.error);
    reader.readAsDataURL(picture);
  });

const XLINK = 'http://www.w3.org/1999/xlink';

/** Fetches the pictures of one page of the book, a few at a time. */
export const loadPictures = async (doc: Document): Promise<{ loaded: number; failed: number }> => {
  if (getNetworkPolicy().offline) throw new Error('Offline mode is on');
  const jobs: { address: string; set: (value: string) => void }[] = [];
  for (const image of doc.querySelectorAll('img[src]')) {
    const address = image.getAttribute('src')!;
    const set = (value: string) => {
      image.removeAttribute('srcset');
      image.setAttribute('src', value);
    };
    if (isPublicAddress(address)) jobs.push({ address, set });
  }
  for (const image of doc.querySelectorAll('image')) {
    const address = image.getAttribute('href') ?? image.getAttributeNS(XLINK, 'href') ?? '';
    if (isPublicAddress(address))
      jobs.push({ address, set: (value) => image.setAttribute('href', value) });
  }
  let loaded = 0;
  const failed: string[] = [];
  const work = async () => {
    for (let job = jobs.shift(); job; job = jobs.shift()) {
      try {
        job.set(await toDataUrl(await fetchPicture(job.address)));
        loaded++;
      } catch (error) {
        console.warn(`The picture ${job.address} could not be loaded:`, error);
        failed.push(job.address);
      }
    }
  };
  await Promise.all([work(), work(), work(), work()]);
  return { loaded, failed: failed.length };
};
