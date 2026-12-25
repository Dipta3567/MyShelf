// @vitest-environment node
import { describe, it, expect } from 'vitest';
import {
  buildAnnotationAppUrl,
  parseAnnotationDeepLink,
  parseWidgetEditShelfDeepLink,
  parseWidgetGroupDeepLink,
} from '../../utils/deeplink';

describe('buildAnnotationAppUrl', () => {
  it('builds an app link with the position in the book', () => {
    const url = buildAnnotationAppUrl({ bookHash: 'abc', noteId: 'n1', cfi: '/6/4!/4/2' });
    expect(url).toBe(`myshelf://book/abc/annotation/n1?cfi=${encodeURIComponent('/6/4!/4/2')}`);
    expect(parseAnnotationDeepLink(url)).toEqual({
      bookHash: 'abc',
      noteId: 'n1',
      cfi: '/6/4!/4/2',
    });
  });

  it('omits the position when there is none', () => {
    expect(buildAnnotationAppUrl({ bookHash: 'abc', noteId: 'n1' })).toBe(
      'myshelf://book/abc/annotation/n1',
    );
  });

  it("does not react to Readest's own addresses", () => {
    expect(parseAnnotationDeepLink('https://web.readest.com/o/book/abc/annotation/n1')).toBeNull();
    expect(parseAnnotationDeepLink('readest://book/abc/annotation/n1')).toBeNull();
  });
});

describe('widget group deep link', () => {
  it('parses a group link into its axis and decoded group id', () => {
    expect(parseWidgetGroupDeepLink('myshelf://widget-group/series/a1b2%20c3')).toEqual({
      groupBy: 'series',
      groupId: 'a1b2 c3',
    });
    expect(parseWidgetGroupDeepLink('myshelf://widget-group/series')).toBeNull();
    // Malformed percent-encoding is rejected, not thrown.
    expect(parseWidgetGroupDeepLink('myshelf://widget-group/series/a%')).toBeNull();
  });

  it('only accepts the myshelf:// scheme, never the web host', () => {
    expect(parseWidgetGroupDeepLink('https://web.readest.com/o/widget-group/series/x')).toBeNull();
  });
});

describe('widget edit-shelf deep link', () => {
  it('parses the decoded shelf id', () => {
    expect(parseWidgetEditShelfDeepLink('myshelf://widget-edit-shelf/a1b2%20c3')).toEqual({
      shelfId: 'a1b2 c3',
    });
    expect(parseWidgetEditShelfDeepLink('myshelf://widget-edit-shelf/')).toBeNull();
    // Malformed percent-encoding is rejected, not thrown.
    expect(parseWidgetEditShelfDeepLink('myshelf://widget-edit-shelf/a%')).toBeNull();
  });

  it('only accepts the myshelf:// scheme, never the web host', () => {
    expect(
      parseWidgetEditShelfDeepLink('https://web.readest.com/o/widget-edit-shelf/x'),
    ).toBeNull();
  });
});
