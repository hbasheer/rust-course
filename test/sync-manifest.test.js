import { test, expect } from 'vitest';
import { entryFor } from '../scripts/sync-manifest.mjs';

const ctx = { dependencies: ['tokio', 'serde', 'serde_json', 'askama'], playground: new Set(['tokio', 'serde', 'serde_json']) };

test('a std binary becomes a checked playground example', () => {
  expect(entryFor('std/src/bin/vec_basics.rs', 'fn main() {}', ctx)).toEqual({ id: 'vec_basics', file: 'std/src/bin/vec_basics.rs', level: 'run', runner: 'playground', crates: [], expect: 'expected/vec_basics.out' });
});

test('a deps binary lists the crates it uses', () => {
  expect(entryFor('deps/src/bin/async_join.rs', 'use tokio::time;\n#[tokio::main] async fn main() {}', ctx).crates).toEqual(['tokio']);
});

test('a fail example takes its error code from the error comment', () => {
  expect(entryFor('fail/moved.rs', 'let x = y; // error[E0382]: borrow of moved value', ctx)).toEqual({ id: 'moved', file: 'fail/moved.rs', level: 'fail', runner: 'playground', crates: [], errorCode: 'E0382' });
});

test('a fail example without an error comment is rejected', () => {
  expect(() => entryFor('fail/x.rs', 'fn main() {}', ctx)).toThrow('fail/x.rs: add a comment like // error[E0382] on the failing line');
});

test('detects any dependency the example uses, by path or by use, with - written as _', () => {
  expect(entryFor('deps/src/bin/j.rs', 'use serde::Serialize;\nfn main() { let _ = serde_json::json!({}); }', ctx).crates).toEqual(['serde', 'serde_json']);
});

test('an example using a crate the Playground lacks gets no Run button', () => {
  const e = entryFor('deps/src/bin/page.rs', 'use askama::Template;\nfn main() {}', ctx);
  expect(e.runner).toBe('none');
  expect(e.crates).toEqual(['askama']);
});
