import { readFileSync, existsSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { execFileSync, spawnSync } from 'node:child_process';
import { tmpdir } from 'node:os';
import { join, resolve, dirname, basename } from 'node:path';
import { fileURLToPath } from 'node:url';
import { validateManifest } from '../src/lib/manifest.js';
import { compareOutput, judgeErrorCodes } from './compare.js';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const IMAGE = 'rsx-rust:1.100.0';
const VOLUME = 'rsx-cargo-cache';
const LABEL = 'rsx.managed=true';
const WRITE_MISSING = process.argv.includes('--write-missing');

const manifest = JSON.parse(readFileSync(join(root, 'examples/manifest.json'), 'utf8'));
const playgroundCrates = new Set(JSON.parse(readFileSync(join(root, 'data/playground-crates.json'), 'utf8')));
const problems = validateManifest(manifest, { exists: (f) => existsSync(join(root, 'examples', f)), playgroundCrates });
if (problems.length) {
  console.error(`examples/manifest.json is invalid:\n${problems.join('\n')}`);
  process.exit(1);
}

const docker = (args, opts = {}) => spawnSync('docker', args, { encoding: 'utf8', ...opts });

function ensureToolchain() {
  if (docker(['image', 'inspect', IMAGE]).status !== 0) {
    console.log(`building ${IMAGE}`);
    execFileSync('docker', ['build', '-t', IMAGE, '-f', join(root, 'docker/rust.Dockerfile'), join(root, 'docker')], { stdio: 'inherit' });
  }
  if (docker(['volume', 'inspect', VOLUME]).status !== 0) {
    execFileSync('docker', ['volume', 'create', '--label', LABEL, VOLUME], { stdio: 'ignore' });
  }
}

const sandboxCrate = (e) => (e.file.startsWith('sandbox/') ? e.file.split('/').slice(0, 2).join('/') : null);
const sh = (s) => `'${s.replace(/'/g, `'\\''`)}'`;

const crateName = (e) => sandboxCrate(e).split('/')[1];

function sandboxCrates(entries) {
  const crates = new Map();
  for (const e of entries.filter((x) => sandboxCrate(x) && x.level !== 'unchecked')) {
    const c = crates.get(sandboxCrate(e)) ?? { dir: sandboxCrate(e), name: crateName(e), target: null, tests: false, postgres: false };
    c.target ??= e.target ?? null;
    c.tests ||= Boolean(e.tests);
    c.postgres ||= Boolean(e.postgres);
    crates.set(c.dir, c);
  }
  return [...crates.values()];
}

function innerScript(entries) {
  const lines = [
    'set -u',
    'mkdir -p /cache/registry /cache/target && ln -sfn /cache/registry /usr/local/cargo/registry',
    'cp -r /course/examples /work && cd /work',
    'export CARGO_TARGET_DIR=/cache/target',
    'cargo clippy -q --all-targets -- -D warnings > /out/clippy.log 2>&1; echo $? > /out/clippy.code',
    'cargo test -q > /out/test.log 2>&1; echo $? > /out/test.code',
    'cargo build -q > /out/build.log 2>&1; echo $? > /out/build.code',
  ];
  for (const c of sandboxCrates(entries)) {
    const target = c.target ? ` --target ${c.target}` : '';
    const what = c.target ? ' --lib' : ' --all-targets';
    const env = c.postgres ? '' : 'env -u DATABASE_URL ';
    const tests = c.tests ? ` && ${env}cargo test -q` : '';
    lines.push(`(cd ${sh(c.dir)} && ${env}cargo clippy -q${what}${target} -- -D warnings && ${env}cargo build -q${target}${tests}) > /out/crate-${c.name}.log 2>&1; echo $? > /out/crate-${c.name}.code`);
  }
  for (const e of entries) {
    const out = `/out/${e.id}`;
    const crate = sandboxCrate(e);
    if (e.level === 'fail') {
      lines.push(`rustc --edition 2024 --error-format=json --emit=metadata -o /tmp/${e.id}.rmeta ${sh(e.file)} 2> ${out}.json; echo $? > ${out}.code`);
    } else if (crate && e.level === 'run') {
      const bin = e.bin ? ` --bin ${sh(e.bin)}` : '';
      const args = e.args?.length ? ` -- ${e.args.map(sh).join(' ')}` : '';
      const env = e.postgres ? '' : 'env -u DATABASE_URL ';
      const command = e.script ? `bash -c ${sh(e.script)}` : `cargo run -q${bin}${args}`;
      lines.push(`(cd ${sh(crate)} && ${env}timeout 300 ${command}) > ${out}.stdout 2> ${out}.stderr; echo $? > ${out}.code`);
    } else if (!crate && e.level === 'run') {
      lines.push(`timeout 120 /cache/target/debug/${basename(e.file, '.rs')} > ${out}.stdout 2> ${out}.stderr; echo $? > ${out}.code`);
    }
  }
  lines.push(`chown -R ${process.getuid()}:${process.getgid()} /out`);
  return lines.join('\n');
}

function errorCodes(jsonLines) {
  return jsonLines.split('\n').filter((l) => l.startsWith('{')).map((l) => JSON.parse(l)).filter((d) => d.level === 'error' && d.code).map((d) => d.code.code);
}

function judge(e, read) {
  if (e.level === 'unchecked') return { skip: true };
  const code = Number(read(`${e.id}.code`, '0'));
  if (e.level === 'fail') {
    const codes = errorCodes(read(`${e.id}.json`, ''));
    if (code === 0) return { error: `expected ${e.errorCode}, got "it compiled"` };
    const verdict = judgeErrorCodes(e.errorCode, codes);
    return verdict.ok ? {} : { error: verdict.message };
  }
  if (sandboxCrate(e)) {
    if (read(`crate-${crateName(e)}.code`, '1').trim() !== '0') return { error: `crate ${crateName(e)} failed to lint or build\n${read(`crate-${crateName(e)}.log`, '').trim()}` };
    if (e.level === 'compile') return {};
  } else {
    if (read('build.code', '1').trim() !== '0') return { error: 'not run, because cargo build failed' };
    if (e.level === 'compile') return {};
  }
  if (code !== 0) return { error: `exited ${code}\n${read(`${e.id}.stderr`, '').trim()}` };
  const expectPath = e.expect && join(root, 'examples', e.expect);
  const expected = expectPath && existsSync(expectPath) ? readFileSync(expectPath, 'utf8') : '';
  if (WRITE_MISSING && expectPath && !expected.trim()) {
    writeFileSync(expectPath, read(`${e.id}.stdout`, ''));
    return { wrote: true };
  }
  const result = compareOutput(expected, read(`${e.id}.stdout`, ''), e.sample);
  return result.ok ? {} : { error: result.diff };
}

const PG = { container: 'rsx-postgres', image: 'postgres:17-alpine', network: 'rsx-net', url: 'postgres://postgres:rsx@rsx-postgres:5432/postgres' };

function ensurePostgres() {
  if (docker(['network', 'inspect', PG.network]).status !== 0) execFileSync('docker', ['network', 'create', '--label', LABEL, PG.network], { stdio: 'ignore' });
  const running = docker(['container', 'inspect', '-f', '{{.State.Running}}', PG.container]);
  if (running.status !== 0) {
    execFileSync('docker', ['run', '-d', '--name', PG.container, '--label', LABEL, '--network', PG.network, '-e', 'POSTGRES_PASSWORD=rsx', PG.image], { stdio: 'ignore' });
  } else if (running.stdout.trim() !== 'true') {
    execFileSync('docker', ['start', PG.container], { stdio: 'ignore' });
  }
  for (let i = 0; i < 60; i++) {
    if (docker(['exec', PG.container, 'pg_isready', '-U', 'postgres']).status === 0) return;
    execFileSync('sleep', ['1']);
  }
  throw new Error('rsx-postgres did not become ready within 60 seconds');
}

ensureToolchain();
const needsPostgres = manifest.some((e) => e.postgres && e.level !== 'unchecked');
if (needsPostgres) ensurePostgres();
const out = mkdtempSync(join(tmpdir(), 'rsx-check-'));
writeFileSync(join(out, 'run.sh'), innerScript(manifest));
const run = docker([
  'run', '--rm', '--label', LABEL,
  ...(needsPostgres ? ['--network', PG.network, '-e', `DATABASE_URL=${PG.url}`] : []),
  '-v', `${join(root, 'examples')}:/course/examples:ro`,
  '-v', `${VOLUME}:/cache`,
  '-v', `${out}:/out`,
  IMAGE, 'bash', '/out/run.sh',
], { stdio: 'inherit' });

const read = (name, fallback) => (existsSync(join(out, name)) ? readFileSync(join(out, name), 'utf8') : fallback);
let failed = run.status !== 0;
for (const step of ['clippy', 'test', 'build']) {
  if (read(`${step}.code`, '1').trim() !== '0') {
    failed = true;
    console.log(`FAIL cargo ${step}:\n${read(`${step}.log`, '').trim()}`);
  }
}
const skipped = [];
for (const e of manifest) {
  const verdict = judge(e, read);
  if (verdict.skip) skipped.push(e.id);
  else if (verdict.error) {
    failed = true;
    console.log(`FAIL ${e.id}: ${verdict.error}`);
  } else console.log(`${verdict.wrote ? 'wrote' : 'ok'} ${e.id}`);
}
if (skipped.length) console.log(`not checked: ${skipped.join(', ')}`);
console.log(`${manifest.length} examples`);
rmSync(out, { recursive: true, force: true });
process.exit(failed ? 1 : 0);
