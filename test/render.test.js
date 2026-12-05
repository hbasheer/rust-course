import { test, expect } from 'vitest';
import { readFileSync } from 'node:fs';
import { renderPage } from '../src/lib/render.js';
import { sourceFromPlaygroundUrl } from '../src/lib/playground.js';

const fixture = readFileSync('test/fixtures/page.md', 'utf8');
const sources = { 'std/src/bin/hello.rs': 'fn main() { println!("hi <b>"); }', 'fail/moved.rs': 'fn main() {}' };
const manifest = [
  { id: 'hello', file: 'std/src/bin/hello.rs', level: 'run', runner: 'playground', crates: [], expect: 'expected/hello.out' },
  { id: 'moved', file: 'fail/moved.rs', level: 'fail', runner: 'playground', crates: [], errorCode: 'E0382' },
];
const escape = (s) => s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');
const options = {
  manifest,
  readExample: (f) => sources[f],
  readOutput: () => 'hi <b>\n',
  highlight: (code) => `<pre>${escape(code)}</pre>`,
};

function render(md = fixture) {
  const page = renderPage(md, options);
  document.body.innerHTML = page.html;
  return page;
}

test('renders frontmatter, headings and both examples', () => {
  const page = render();
  expect(page.data.title).toBe('Fixture page');
  expect(page.data.roadmap).toEqual(['String']);
  expect(page.headings).toEqual([{ id: 'moving-a-value', text: 'Moving a value' }]);
  expect(document.querySelector('h2').id).toBe('moving-a-value');
  const figures = document.querySelectorAll('figure.ex');
  expect(figures.length).toBe(2);
  expect([...figures].map((f) => f.querySelector('.badge').textContent)).toEqual(['run and checked', 'compiler error E0382']);
});

test('a run example has a Run link with its source and its real output', () => {
  render();
  const fig = document.querySelector('figure.ex[data-level="run"]');
  expect(sourceFromPlaygroundUrl(fig.querySelector('a.run').href)).toBe(sources['std/src/bin/hello.rs']);
  expect(fig.querySelector('.output').textContent).toBe('hi <b>\n');
  expect(fig.querySelector('button.copy')).not.toBeNull();
});

test('a sandbox example shows the rsx command instead of a Run link', () => {
  manifest[0].runner = 'sandbox';
  try {
    render();
    const fig = document.querySelector('figure.ex[data-level="run"]');
    expect(fig.querySelector('a.run')).toBeNull();
    expect(fig.querySelector('.sandbox code').textContent).toBe('./rsx run hello');
  } finally {
    manifest[0].runner = 'playground';
  }
});

test('labels sample output', () => {
  manifest[0].sample = 'hi';
  try {
    render();
    expect(document.querySelector('figure.ex .output-label').textContent).toBe('sample output');
  } finally {
    delete manifest[0].sample;
  }
});

test('an unknown example id fails with the id and the page title', () => {
  expect(() => renderPage(fixture.replace('{{example hello}}', '{{example nope}}'), options)).toThrow('unknown example nope in Fixture page');
});

test('a malformed directive fails the build instead of showing raw text', () => {
  expect(() => renderPage(fixture.replace('{{example hello}}', '{{ example hello }}'), options)).toThrow('malformed example directive in Fixture page: {{ example hello }}');
  expect(() => renderPage(fixture.replace('{{example hello}}', '{{example hello}}\nmore text'), options)).toThrow('malformed example directive in Fixture page');
});

test('a sandbox example in a shared crate shows the crate in the rsx command', () => {
  manifest[0].runner = 'sandbox';
  manifest[0].crate = 'web-app';
  try {
    render();
    expect(document.querySelector('figure.ex[data-level="run"] .sandbox code').textContent).toBe('./rsx run web-app');
  } finally {
    manifest[0].runner = 'playground';
    delete manifest[0].crate;
  }
});
