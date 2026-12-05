import { test, expect } from 'vitest';
import { pages } from 'virtual:pages';

test('every link to another page points to a page that exists', () => {
  const slugs = new Set(pages.map((p) => p.slug));
  const broken = pages.flatMap((p) => [...p.html.matchAll(/href="#\/([a-z0-9-]+)/g)].map((m) => m[1]).filter((s) => !slugs.has(s)).map((s) => `${p.slug} -> ${s}`));
  expect(broken).toEqual([]);
});

test('every in-page anchor link points to a heading on that page', () => {
  const broken = pages.flatMap((p) => {
    const ids = new Set(p.headings.map((h) => h.id));
    return [...p.html.matchAll(/href="#\/[a-z0-9-]+#([a-z0-9-]+)"/g)].map((m) => m[1]).filter((id) => !ids.has(id)).map((id) => `${p.slug}#${id}`);
  });
  expect(broken).toEqual([]);
});
