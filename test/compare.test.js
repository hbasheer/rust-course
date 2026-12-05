import { test, expect } from 'vitest';
import { compareOutput } from '../scripts/compare.js';

test('ignores trailing newline and CRLF only', () => {
  expect(compareOutput('a\nb\n', 'a\r\nb').ok).toBe(true);
  expect(compareOutput('a b', 'a  b').ok).toBe(false);
  expect(compareOutput('مرحبا\n', 'مرحبا').ok).toBe(true);
});

test('a mismatch reports both outputs', () => {
  expect(compareOutput('one\n', 'two\n').diff).toBe('expected:\none\nactual:\ntwo');
});

test('leading whitespace still counts', () => {
  expect(compareOutput('  x', 'x').ok).toBe(false);
});

test('sample output matches by pattern', () => {
  expect(compareOutput('', 'took 13ms', 'took \\d+ms').ok).toBe(true);
  expect(compareOutput('', 'took ms', 'took \\d+ms').ok).toBe(false);
});

test('a sample pattern must match the whole output', () => {
  expect(compareOutput('', "thread 'main' panicked\ntook 5ms", 'took \\d+ms').ok).toBe(false);
  expect(compareOutput('', 'a\nb', 'a.b').ok).toBe(true);
});
