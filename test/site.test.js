import { test, expect, beforeEach, vi } from 'vitest';
import { pages, sections } from 'virtual:pages';
import { mountApp } from '../src/app.js';

beforeEach(() => {
  document.body.innerHTML = '<div id="app"></div>';
});

function open(hash) {
  window.location.hash = hash;
  mountApp(document.getElementById('app'), { pages, sections });
}

test('a page shows its title, its sidebar link and its outline', () => {
  open('#/strings');
  expect(document.querySelector('main h1').textContent).toBe('String and &str');
  expect(document.querySelector('.sidebar a[aria-current="page"]').getAttribute('href')).toBe('#/strings');
  const outline = [...document.querySelectorAll('.outline a')].map((a) => a.textContent);
  const headings = [...document.querySelectorAll('main h2')].map((h) => h.textContent);
  expect(outline).toEqual(headings);
  expect(outline.length).toBeGreaterThan(3);
});

test('Copy puts the example source on the clipboard', async () => {
  const writeText = vi.fn().mockResolvedValue();
  Object.defineProperty(navigator, 'clipboard', { value: { writeText }, configurable: true });
  open('#/strings');
  const figure = document.querySelector('figure.ex[data-id="strings_basics"]');
  figure.querySelector('button.copy').click();
  expect(writeText).toHaveBeenCalledWith(figure.querySelector('template.source').content.textContent);
  expect(writeText.mock.calls[0][0]).toContain('push_str');
});

test('an unknown page says so and links home', () => {
  open('#/nope');
  expect(document.querySelector('main h1').textContent).toBe('Page not found');
  expect(document.querySelector('main a[href="#/"]')).not.toBeNull();
});

test('the home page lists every section and page', () => {
  open('#/');
  const links = [...document.querySelectorAll('main .index a')].map((a) => a.getAttribute('href'));
  expect(links).toEqual(pages.map((p) => `#/${p.slug}`));
});
