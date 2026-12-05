import { test, expect } from 'vitest';
import { validateManifest } from '../src/lib/manifest.js';

const crates = new Set(['tokio']);
const exists = (p) => p !== 'std/src/bin/missing.rs';
const check = (entries) => validateManifest(entries, { exists, playgroundCrates: crates });

test('rejects a missing file', () => {
  expect(check([{ id: 'a', file: 'std/src/bin/missing.rs', level: 'run', runner: 'playground', crates: [], expect: 'x.out' }])).toEqual(['a: file std/src/bin/missing.rs not found']);
});

test('requires an error code for fail examples', () => {
  expect(check([{ id: 'b', file: 'f.rs', level: 'fail', runner: 'playground', crates: [] }])).toEqual(['b: fail example needs errorCode']);
});

test('rejects playground examples that use crates the Playground lacks', () => {
  expect(check([{ id: 'c', file: 'f.rs', level: 'run', runner: 'playground', crates: ['axum'], expect: 'c.out' }])).toEqual(['c: crate axum is not on the Playground, use runner sandbox']);
});

test('rejects duplicate ids', () => {
  const e = { id: 'd', file: 'f.rs', level: 'run', runner: 'playground', crates: [], expect: 'd.out' };
  expect(check([e, { ...e }])).toEqual(['d: duplicate id']);
});

test('accepts a valid manifest', () => {
  expect(check([{ id: 'e', file: 'f.rs', level: 'run', runner: 'playground', crates: ['tokio'], expect: 'e.out' }])).toEqual([]);
});

test('requires the expected output file for run examples, even with a sample pattern', () => {
  expect(check([{ id: 'f', file: 'f.rs', level: 'run', runner: 'playground', crates: [], sample: 'x' }])).toEqual(['f: run example needs expect']);
});

test('a sandbox example lives in sandbox/<id>/ so ./rsx run <id> finds it', () => {
  expect(check([{ id: 'axum-hello', file: 'sandbox/axum/src/main.rs', level: 'run', runner: 'sandbox', crates: [], expect: 'x.out' }])).toEqual(['axum-hello: sandbox example must live in sandbox/axum-hello/']);
  expect(check([{ id: 'axum', file: 'sandbox/axum/src/main.rs', level: 'run', runner: 'sandbox', crates: [], expect: 'x.out' }])).toEqual([]);
});

test('ids use only letters, digits, _ and -', () => {
  expect(check([{ id: 'a.b', file: 'f.rs', level: 'run', runner: 'playground', crates: [], expect: 'x.out' }])).toEqual(['a.b: id may only contain letters, digits, _ and -']);
});

test('several sandbox examples can share one crate folder named by crate', () => {
  const base = { level: 'compile', runner: 'sandbox', crates: [] };
  expect(check([{ ...base, id: 'loco_routes', crate: 'loco-app', file: 'sandbox/loco-app/src/app.rs' }])).toEqual([]);
  expect(check([{ ...base, id: 'loco_routes', crate: 'loco-app', file: 'sandbox/other/src/app.rs' }])).toEqual(['loco_routes: sandbox example must live in sandbox/loco-app/']);
});
