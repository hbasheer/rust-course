import MarkdownIt from 'markdown-it';
import { parseFrontmatter } from './frontmatter.js';
import { playgroundUrl } from './playground.js';

const BADGES = { run: 'run and checked', compile: 'compiles', unchecked: 'not checked' };
const DIRECTIVE = /<p>\{\{example ([\w-]+)\}\}<\/p>\n?/g;

const LANGUAGES = { rs: 'rust', sql: 'sql', toml: 'toml', yaml: 'yaml', sh: 'bash' };
const languageOf = (file) => LANGUAGES[file.split('.').pop()] ?? 'text';

const escapeHtml = (s) => s.replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));

export const slugify = (text) => text.toLowerCase().replace(/[`'"]/g, '').replace(/[^\p{L}\p{N}]+/gu, '-').replace(/^-|-$/g, '');

function createMarkdown(highlight, headings) {
  const md = new MarkdownIt({ html: true, linkify: true, highlight: (code, lang) => highlight(code, lang || 'text') });
  md.renderer.rules.heading_open = (tokens, i, options, env, self) => {
    const token = tokens[i];
    if (token.tag === 'h2') {
      const text = tokens[i + 1].children.map((c) => c.content).join('');
      const id = slugify(text);
      token.attrSet('id', id);
      headings.push({ id, text });
    }
    return self.renderToken(tokens, i, options);
  };
  return md;
}

function exampleHtml(entry, { readExample, readOutput, highlight }) {
  const source = readExample(entry.file);
  const badge = entry.level === 'fail' ? `compiler error ${entry.errorCode}` : BADGES[entry.level];
  const action = entry.runner === 'playground'
    ? `<a class="run" href="${escapeHtml(playgroundUrl(source))}" target="_blank" rel="noopener">Run</a>`
    : entry.runner === 'sandbox' ? `<span class="sandbox">Run in the sandbox: <code>./rsx run ${entry.crate ?? entry.id}</code></span>` : '';
  let result = '';
  if (entry.level === 'run') {
    const label = entry.sample ? 'sample output' : 'output';
    const output = entry.expect ? readOutput(entry.expect) : '';
    result = `<div class="result"><span class="output-label">${label}</span><pre class="output">${escapeHtml(output)}</pre></div>`;
  }
  return `<figure class="ex" data-level="${entry.level}" data-id="${entry.id}">
<div class="ex-bar"><span class="badge">${badge}</span><span class="ex-actions">${action}<button type="button" class="copy">Copy</button></span></div>
<div class="code">${highlight(source.replace(/\n$/, ''), languageOf(entry.file))}</div>
<template class="source">${escapeHtml(source)}</template>
${result}</figure>\n`;
}

export function renderPage(markdown, options) {
  const { data, body } = parseFrontmatter(markdown);
  const headings = [];
  const byId = new Map(options.manifest.map((e) => [e.id, e]));
  const html = createMarkdown(options.highlight, headings).render(body).replace(DIRECTIVE, (_, id) => {
    const entry = byId.get(id);
    if (!entry) throw new Error(`unknown example ${id} in ${data.title}`);
    return exampleHtml(entry, options);
  });
  const leftover = html.match(/\{\{\s*example\b[^}]*\}\}/);
  if (leftover) throw new Error(`malformed example directive in ${data.title}: ${leftover[0]} (it must be {{example <id>}} alone on its own line, with blank lines around it)`);
  return { data, html, headings };
}
