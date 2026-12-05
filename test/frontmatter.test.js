import { test, expect } from 'vitest';
import { parseFrontmatter, missingKeys } from '../src/lib/frontmatter.js';

test('list items can be quoted to contain commas', () => {
  const { data } = parseFrontmatter('---\nroadmap: ["Variables, DataTypes and Constants", Integers]\n---\nbody');
  expect(data.roadmap).toEqual(['Variables, DataTypes and Constants', 'Integers']);
});

test('reports the required keys a page is missing', () => {
  expect(missingKeys({ title: 'x', section: 'language' })).toEqual(['order', 'summary']);
  expect(missingKeys({ title: 'x', section: 'a', order: 1, summary: 's' })).toEqual([]);
});
