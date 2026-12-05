import { test, expect } from 'vitest';
import { judgeErrorCodes } from '../scripts/compare.js';

test('a fail example passes only when its expected code is the only error', () => {
  expect(judgeErrorCodes('E0382', ['E0382'])).toEqual({ ok: true });
  expect(judgeErrorCodes('E0382', ['E0382', 'E0425'])).toEqual({ ok: false, message: 'expected only E0382, got E0382, E0425' });
  expect(judgeErrorCodes('E0382', [])).toEqual({ ok: false, message: 'expected E0382, got no error code' });
});
