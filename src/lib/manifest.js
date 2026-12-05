const LEVELS = new Set(['run', 'compile', 'unchecked', 'fail']);
const RUNNERS = new Set(['playground', 'sandbox', 'none']);

function entryErrors(e, { exists, playgroundCrates }) {
  const errors = [];
  if (!LEVELS.has(e.level)) errors.push(`unknown level ${e.level}`);
  if (!RUNNERS.has(e.runner)) errors.push(`unknown runner ${e.runner}`);
  if (!exists(e.file)) errors.push(`file ${e.file} not found`);
  if (e.level === 'fail' && !e.errorCode) errors.push('fail example needs errorCode');
  if (!/^[\w-]+$/.test(e.id)) errors.push('id may only contain letters, digits, _ and -');
  if (e.level === 'run' && !e.expect) errors.push('run example needs expect');
  const folder = e.crate ?? e.id;
  if (e.runner === 'sandbox' && !e.file.startsWith(`sandbox/${folder}/`)) errors.push(`sandbox example must live in sandbox/${folder}/`);
  if (e.runner === 'playground') {
    for (const c of e.crates ?? []) {
      if (!playgroundCrates.has(c)) errors.push(`crate ${c} is not on the Playground, use runner sandbox`);
    }
  }
  return errors;
}

export function validateManifest(entries, options) {
  const seen = new Set();
  const errors = [];
  for (const e of entries) {
    if (seen.has(e.id)) {
      errors.push(`${e.id}: duplicate id`);
      continue;
    }
    seen.add(e.id);
    errors.push(...entryErrors(e, options).map((m) => `${e.id}: ${m}`));
  }
  return errors;
}
