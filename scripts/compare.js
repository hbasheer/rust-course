const clean = (s) => s.replace(/\r\n/g, '\n').replace(/\n+$/, '');

export function compareOutput(expected, actual, sample) {
  const got = clean(actual);
  if (sample) {
    const ok = new RegExp(`^(?:${sample})$`, 'us').test(got);
    return ok ? { ok } : { ok, diff: `pattern:\n${sample}\nactual:\n${got}` };
  }
  const want = clean(expected);
  return want === got ? { ok: true } : { ok: false, diff: `expected:\n${want}\nactual:\n${got}` };
}

export function judgeErrorCodes(expected, codes) {
  if (!codes.length) return { ok: false, message: `expected ${expected}, got no error code` };
  if (codes.every((c) => c === expected)) return { ok: true };
  return { ok: false, message: `expected only ${expected}, got ${codes.join(', ')}` };
}
