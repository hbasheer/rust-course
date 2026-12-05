import { readFileSync, readdirSync, existsSync } from 'node:fs';
import { resolve, basename } from 'node:path';
import { createHighlighter } from 'shiki';
import { renderPage } from './src/lib/render.js';
import { missingKeys } from './src/lib/frontmatter.js';
import { validateManifest } from './src/lib/manifest.js';

const ID = 'virtual:pages';
const RESOLVED = `\0${ID}`;
const LANGS = ['rust', 'toml', 'bash', 'sh', 'text', 'json', 'sql', 'yaml'];

export async function buildPages(root) {
  const read = (p) => readFileSync(resolve(root, p), 'utf8');
  const manifest = JSON.parse(read('examples/manifest.json'));
  const playgroundCrates = new Set(JSON.parse(read('data/playground-crates.json')));
  const errors = validateManifest(manifest, { exists: (f) => existsSync(resolve(root, 'examples', f)), playgroundCrates });
  if (errors.length) throw new Error(`examples/manifest.json:\n${errors.join('\n')}`);

  const highlighter = await createHighlighter({ themes: ['github-light', 'github-dark'], langs: LANGS });
  const highlight = (code, lang) => highlighter.codeToHtml(code, {
    lang: LANGS.includes(lang) ? lang : 'text',
    themes: { light: 'github-light', dark: 'github-dark' },
    defaultColor: false,
  });

  const sections = JSON.parse(read('data/sections.json'));
  const order = new Map(sections.map((s, i) => [s.id, i]));
  const files = readdirSync(resolve(root, 'content'), { recursive: true }).filter((f) => f.endsWith('.md'));
  const pages = files.map((f) => {
    const page = renderPage(read(`content/${f}`), {
      manifest,
      highlight,
      readExample: (file) => read(`examples/${file}`),
      readOutput: (file) => read(`examples/${file}`),
    });
    const missing = missingKeys(page.data);
    if (missing.length) throw new Error(`content/${f}: missing ${missing.join(', ')} in the frontmatter`);
    if (!order.has(page.data.section)) throw new Error(`content/${f}: unknown section ${page.data.section}`);
    return { slug: basename(f, '.md'), ...page };
  });
  const seen = new Set();
  for (const p of pages) {
    if (seen.has(p.slug)) throw new Error(`duplicate page slug ${p.slug}`);
    seen.add(p.slug);
  }
  pages.sort((a, b) => order.get(a.data.section) - order.get(b.data.section) || a.data.order - b.data.order);
  return {
    pages,
    sections: sections.map((s) => ({ ...s, pages: pages.filter((p) => p.data.section === s.id).map((p) => p.slug) })).filter((s) => s.pages.length),
  };
}

export default function pagesPlugin() {
  let root;
  return {
    name: 'rust-pages',
    configResolved(config) {
      root = config.root;
    },
    resolveId: (id) => (id === ID ? RESOLVED : null),
    async load(id) {
      if (id !== RESOLVED) return null;
      const { pages, sections } = await buildPages(root);
      return `export const pages = ${JSON.stringify(pages)};\nexport const sections = ${JSON.stringify(sections)};\n`;
    },
    handleHotUpdate({ file, server }) {
      if (/\/(content|examples|data)\//.test(file) && !file.includes('/target/')) {
        const mod = server.moduleGraph.getModuleById(RESOLVED);
        if (mod) server.moduleGraph.invalidateModule(mod);
        server.ws.send({ type: 'full-reload' });
      }
    },
  };
}
