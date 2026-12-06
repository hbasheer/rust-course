import { test, expect } from 'vitest';
import { readFileSync, readdirSync } from 'node:fs';
import { parseFrontmatter } from '../src/lib/frontmatter.js';

const roadmap = JSON.parse(readFileSync('data/roadmap-rust.json', 'utf8'));
const labels = new Set(roadmap.map((r) => r.label));
const contentDir = 'content';
const pages = readdirSync(contentDir, { recursive: true }).filter((f) => f.endsWith('.md'));

test('the roadmap copy has all 122 items', () => {
  expect(roadmap.length).toBe(122);
});

test('every roadmap label a page names exists in the roadmap', () => {
  const unknown = pages.flatMap((f) => {
    const { data } = parseFrontmatter(readFileSync(`${contentDir}/${f}`, 'utf8'));
    return (data.roadmap ?? []).filter((l) => !labels.has(l)).map((l) => `${f}: ${l}`);
  });
  expect(unknown).toEqual([]);
});

test('every roadmap item is covered by at least one page', () => {
  const used = new Set(pages.flatMap((f) => parseFrontmatter(readFileSync(`${contentDir}/${f}`, 'utf8')).data.roadmap ?? []));
  expect(roadmap.map((r) => r.label).filter((l) => !used.has(l))).toEqual([]);
});
