import { test, expect } from 'vitest';
import { buildSearchIndex, search } from '../src/search.js';

const pages = [
  { slug: 'strings', data: { title: 'String and &str' }, headings: [{ id: 'utf-8', text: 'UTF-8 and chars' }], html: '<p>Use <code>push_str</code>.</p><template class="source">fn main() { let s = String::new(); s.as_str(); }</template>' },
  { slug: 'vectors', data: { title: 'Vec' }, headings: [{ id: 'from-a-string', text: 'Collecting into a String' }], html: '<p>x</p>' },
];
const idx = buildSearchIndex(pages);

test('finds identifiers used in code by prefix', () => {
  expect(search(idx, 'push_s').map((r) => r.slug)).toEqual(['strings']);
  expect(search(idx, 'as_str')[0].slug).toBe('strings');
});

test('ranks a title hit above a heading hit, case-insensitively', () => {
  const results = search(idx, 'STRING');
  expect(results.map((r) => r.slug)).toEqual(['strings', 'vectors']);
  expect(results[1].heading).toEqual({ id: 'from-a-string', text: 'Collecting into a String' });
});

test('every word of the query has to match', () => {
  expect(search(idx, 'utf chars').map((r) => r.slug)).toEqual(['strings']);
  expect(search(idx, 'utf vec')).toEqual([]);
});

test('an empty query returns nothing', () => {
  expect(search(idx, '   ')).toEqual([]);
});

test('the real pages do not index highlighter markup', async () => {
  const { buildPages } = await import('../vite-plugin-pages.js');
  const { pages: real } = await buildPages(process.cwd());
  const index = buildSearchIndex(real);
  for (const noise of ['shiki', 'd73a49', 'f97583', '6f42c1']) expect(search(index, noise)).toEqual([]); // class name and theme colours from the highlighter
  expect(search(index, 'char_indices').map((r) => r.slug)).toEqual(['strings']);
}, 30_000); // builds every page with the highlighter, slow while other test files run in parallel
