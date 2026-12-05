import { readFileSync, writeFileSync, readdirSync, existsSync } from 'node:fs';
import { join, basename, dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const KNOWN_CRATES = ['tokio', 'futures', 'serde', 'serde_json', 'anyhow', 'thiserror', 'rand', 'regex', 'chrono'];

export function entryFor(file, source) {
  const id = basename(file, '.rs');
  if (file.startsWith('fail/')) {
    const code = source.match(/error\[(E\d{4})\]/);
    if (!code) throw new Error(`${file}: add a comment like // error[E0382] on the failing line`);
    return { id, file, level: 'fail', runner: 'playground', crates: [], errorCode: code[1] };
  }
  const crates = KNOWN_CRATES.filter((c) => new RegExp(`\\b${c}::`).test(source));
  return { id, file, level: 'run', runner: 'playground', crates, expect: `expected/${id}.out` };
}

function sync(root) {
  const path = join(root, 'examples/manifest.json');
  const manifest = JSON.parse(readFileSync(path, 'utf8'));
  const known = new Set(manifest.map((e) => e.file));
  const files = ['std/src/bin', 'deps/src/bin', 'fail']
    .filter((d) => existsSync(join(root, 'examples', d)))
    .flatMap((d) => readdirSync(join(root, 'examples', d)).filter((f) => f.endsWith('.rs')).sort().map((f) => `${d}/${f}`));
  const added = files.filter((f) => !known.has(f)).map((f) => entryFor(f, readFileSync(join(root, 'examples', f), 'utf8')));
  const all = [...manifest, ...added];
  writeFileSync(path, `[\n${all.map((e) => ` ${JSON.stringify(e)}`).join(',\n')}\n]\n`);
  console.log(`added ${added.length}: ${added.map((e) => e.id).join(', ') || 'none'}`);
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  sync(resolve(dirname(fileURLToPath(import.meta.url)), '..'));
}
