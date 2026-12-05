import { readFileSync, writeFileSync, readdirSync, existsSync } from 'node:fs';
import { join, basename, dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

export function entryFor(file, source, { dependencies, playground }) {
  const id = basename(file, '.rs');
  if (file.startsWith('fail/')) {
    const code = source.match(/error\[(E\d{4})\]/);
    if (!code) throw new Error(`${file}: add a comment like // error[E0382] on the failing line`);
    return { id, file, level: 'fail', runner: 'playground', crates: [], errorCode: code[1] };
  }
  const crates = dependencies.filter((c) => new RegExp(`\\b${c.replace(/-/g, '_')}::`).test(source));
  const runner = crates.every((c) => playground.has(c)) ? 'playground' : 'none';
  return { id, file, level: 'run', runner, crates, expect: `expected/${id}.out` };
}

function dependenciesOf(cargoToml) {
  const section = cargoToml.split(/^\[dependencies\]\s*$/m)[1]?.split(/^\[/m)[0] ?? '';
  return [...section.matchAll(/^([A-Za-z0-9_-]+)\s*=/gm)].map((m) => m[1]);
}

function sync(root) {
  const ctx = {
    dependencies: dependenciesOf(readFileSync(join(root, 'examples/deps/Cargo.toml'), 'utf8')),
    playground: new Set(JSON.parse(readFileSync(join(root, 'data/playground-crates.json'), 'utf8'))),
  };
  const path = join(root, 'examples/manifest.json');
  const manifest = JSON.parse(readFileSync(path, 'utf8'));
  const known = new Set(manifest.map((e) => e.file));
  const files = ['std/src/bin', 'deps/src/bin', 'fail']
    .filter((d) => existsSync(join(root, 'examples', d)))
    .flatMap((d) => readdirSync(join(root, 'examples', d)).filter((f) => f.endsWith('.rs')).sort().map((f) => `${d}/${f}`));
  const added = files.filter((f) => !known.has(f)).map((f) => entryFor(f, readFileSync(join(root, 'examples', f), 'utf8'), ctx));
  const all = [...manifest, ...added];
  writeFileSync(path, `[\n${all.map((e) => ` ${JSON.stringify(e)}`).join(',\n')}\n]\n`);
  console.log(`added ${added.length}: ${added.map((e) => e.id).join(', ') || 'none'}`);
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  sync(resolve(dirname(fileURLToPath(import.meta.url)), '..'));
}
