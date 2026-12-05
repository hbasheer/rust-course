import { test, expect } from 'vitest';
import { playgroundUrl, sourceFromPlaygroundUrl } from '../src/lib/playground.js';

test('playground url round-trips non-ASCII source', () => {
  const src = 'fn main() { println!("سلام {}", "😀"); }';
  const url = playgroundUrl(src);
  expect(url.startsWith('https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=')).toBe(true);
  expect(sourceFromPlaygroundUrl(url)).toBe(src);
});
