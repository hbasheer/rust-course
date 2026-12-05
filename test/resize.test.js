import { test, expect, beforeEach } from 'vitest';
import { clampWidth, widthFromPointer, mountResize, MIN_WIDTH, MAX_WIDTH, DEFAULT_WIDTH } from '../src/resize.js';

beforeEach(() => {
  window.localStorage.clear();
  document.body.innerHTML = '<div class="layout"><nav class="sidebar"></nav><main></main></div>';
});

test('clamps widths to the allowed range', () => {
  expect(clampWidth(50)).toBe(MIN_WIDTH);
  expect(clampWidth(9999)).toBe(MAX_WIDTH);
  expect(clampWidth(333.6)).toBe(334);
  expect(clampWidth(NaN)).toBe(DEFAULT_WIDTH);
});

test('measures the width from the layout left edge', () => {
  expect(widthFromPointer({ clientX: 412, left: 100 })).toBe(312);
});

test('adds an accessible handle that the arrow keys resize and that remembers the width', () => {
  const layout = document.querySelector('.layout');
  mountResize(layout);
  const handle = layout.querySelector('.sidebar-resize');
  expect(handle.getAttribute('role')).toBe('separator');
  expect(layout.style.getPropertyValue('--side-w')).toBe(`${DEFAULT_WIDTH}px`);
  handle.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowRight' }));
  expect(layout.style.getPropertyValue('--side-w')).toBe(`${DEFAULT_WIDTH + 20}px`);
  expect(window.localStorage.getItem('rsx-sidebar-width')).toBe(String(DEFAULT_WIDTH + 20));
  handle.dispatchEvent(new MouseEvent('dblclick'));
  expect(layout.style.getPropertyValue('--side-w')).toBe(`${DEFAULT_WIDTH}px`);
});

test('starts from the saved width', () => {
  window.localStorage.setItem('rsx-sidebar-width', '360');
  const layout = document.querySelector('.layout');
  mountResize(layout);
  expect(layout.style.getPropertyValue('--side-w')).toBe('360px');
});
