import { test, expect } from 'vitest';
import { entryFor } from '../scripts/sync-manifest.mjs';

test('a std binary becomes a checked playground example', () => {
  expect(entryFor('std/src/bin/vec_basics.rs', 'fn main() {}')).toEqual({ id: 'vec_basics', file: 'std/src/bin/vec_basics.rs', level: 'run', runner: 'playground', crates: [], expect: 'expected/vec_basics.out' });
});

test('a deps binary lists the crates it uses', () => {
  expect(entryFor('deps/src/bin/async_join.rs', 'use tokio::time;\n#[tokio::main] async fn main() {}').crates).toEqual(['tokio']);
});

test('a fail example takes its error code from the error comment', () => {
  expect(entryFor('fail/moved.rs', 'let x = y; // error[E0382]: borrow of moved value')).toEqual({ id: 'moved', file: 'fail/moved.rs', level: 'fail', runner: 'playground', crates: [], errorCode: 'E0382' });
});

test('a fail example without an error comment is rejected', () => {
  expect(() => entryFor('fail/x.rs', 'fn main() {}')).toThrow('fail/x.rs: add a comment like // error[E0382] on the failing line');
});
