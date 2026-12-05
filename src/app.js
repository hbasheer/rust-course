import { currentRoute } from './router.js';
import { buildSearchIndex, search } from './search.js';
import { mountResize } from './resize.js';

const THEME_KEY = 'rsx-theme';
let teardown = () => {};

const escapeHtml = (s) => s.replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));

function storedTheme() {
  try {
    return window.localStorage.getItem(THEME_KEY);
  } catch {
    return null;
  }
}

function saveTheme(theme) {
  try {
    window.localStorage.setItem(THEME_KEY, theme);
  } catch {
    // Storage can be blocked (private windows); the toggle still works for this visit.
  }
}

function shellHtml(sections, pagesBySlug) {
  return `
    <header class="topbar">
      <div class="topbar-inner">
      <button type="button" class="menu-toggle" aria-controls="sidebar" aria-expanded="false">Menu</button>
      <a class="brand" href="#/">Rust cheat sheets</a>
      <button type="button" class="search-open"><span>Search</span><kbd>/</kbd></button>
      <button type="button" class="theme-toggle" aria-label="Switch light and dark theme">Theme</button>
      </div>
    </header>
    <div class="layout">
      <nav class="sidebar" id="sidebar" aria-label="Sections">
        ${sections.map((s) => `
          <p class="sidebar-section">${escapeHtml(s.title)}</p>
          <ul>${s.pages.map((slug) => `<li><a href="#/${slug}">${escapeHtml(pagesBySlug.get(slug).data.title)}</a></li>`).join('')}</ul>`).join('')}
      </nav>
      <main id="content" tabindex="-1"></main>
      <aside class="outline-wrap" aria-label="On this page"></aside>
    </div>
    <div class="search-dialog" hidden>
      <div class="search-box" role="dialog" aria-modal="true" aria-label="Search">
        <input type="search" placeholder="Search pages, headings and code" aria-label="Search" autocomplete="off">
        <ul class="search-results" role="listbox"></ul>
      </div>
    </div>`;
}

function homeHtml(sections, pagesBySlug) {
  return `
    <h1>Rust cheat sheets</h1>
    <p class="lead">Short reference pages for the Rust language, its main libraries, and how it works underneath. Every example compiles, and the output shown is the real output.</p>
    <div class="index">
      ${sections.map((s) => `
        <section>
          <h2>${escapeHtml(s.title)}</h2>
          <ul>${s.pages.map((slug) => {
            const p = pagesBySlug.get(slug);
            return `<li><a href="#/${slug}">${escapeHtml(p.data.title)}</a><span>${escapeHtml(p.data.summary ?? '')}</span></li>`;
          }).join('')}</ul>
        </section>`).join('')}
    </div>`;
}

const notFoundHtml = () => '<h1>Page not found</h1><p>There is no page at this address. <a href="#/">Go to the list of pages</a>.</p>';

function outlineHtml(page) {
  if (!page?.headings.length) return '';
  return `<p class="outline-title">On this page</p><ul class="outline">${page.headings.map((h) => `<li><a href="#/${page.slug}#${h.id}">${escapeHtml(h.text)}</a></li>`).join('')}</ul>`;
}

function render(root, { sections, pagesBySlug }) {
  const { slug, anchor } = currentRoute();
  const page = pagesBySlug.get(slug);
  const main = root.querySelector('main');
  main.innerHTML = !slug ? homeHtml(sections, pagesBySlug) : page ? `<h1>${escapeHtml(page.data.title)}</h1>${page.html}` : notFoundHtml();
  root.querySelector('.outline-wrap').innerHTML = outlineHtml(page);
  for (const a of root.querySelectorAll('.sidebar a')) {
    if (a.getAttribute('href') === `#/${slug}`) a.setAttribute('aria-current', 'page');
    else a.removeAttribute('aria-current');
  }
  document.title = page ? `${page.data.title} · Rust cheat sheets` : 'Rust cheat sheets';
  root.querySelector('.sidebar').classList.remove('open');
  root.querySelector('.menu-toggle').setAttribute('aria-expanded', 'false');
  const target = anchor && document.getElementById(anchor);
  if (target) target.scrollIntoView();
  else window.scrollTo?.(0, 0);
}

function setupSearch(root, index) {
  const dialog = root.querySelector('.search-dialog');
  const input = dialog.querySelector('input');
  const list = dialog.querySelector('.search-results');
  let active = 0;
  let results = [];

  const draw = () => {
    list.innerHTML = results.length
      ? results.slice(0, 12).map((r, i) => `<li role="option" aria-selected="${i === active}"><a href="#/${r.slug}${r.heading ? `#${r.heading.id}` : ''}">${escapeHtml(r.title)}${r.heading ? `<span>${escapeHtml(r.heading.text)}</span>` : ''}</a></li>`).join('')
      : input.value.trim() ? '<li class="empty">No matches</li>' : '';
  };
  const open = () => {
    dialog.hidden = false;
    input.value = '';
    results = [];
    draw();
    input.focus();
  };
  const close = () => {
    dialog.hidden = true;
  };

  input.addEventListener('input', () => {
    results = search(index, input.value);
    active = 0;
    draw();
  });
  input.addEventListener('keydown', (e) => {
    const shown = Math.min(results.length, 12);
    if (e.key === 'ArrowDown' && shown) { active = (active + 1) % shown; draw(); e.preventDefault(); }
    if (e.key === 'ArrowUp' && shown) { active = (active - 1 + shown) % shown; draw(); e.preventDefault(); }
    if (e.key === 'Enter') list.querySelectorAll('a')[active]?.click();
  });
  dialog.addEventListener('click', (e) => {
    if (e.target === dialog || e.target.closest('a')) close();
  });
  root.querySelector('.search-open').addEventListener('click', open);

  return (e) => {
    const typing = /^(INPUT|TEXTAREA)$/.test(document.activeElement?.tagName ?? '');
    if (e.key === 'Escape' && !dialog.hidden) close();
    else if ((e.key === '/' && !typing) || (e.key.toLowerCase() === 'k' && (e.ctrlKey || e.metaKey))) {
      e.preventDefault();
      open();
    }
  };
}

function setupTheme(root) {
  const apply = (theme) => {
    if (theme) document.documentElement.dataset.theme = theme;
  };
  apply(storedTheme());
  root.querySelector('.theme-toggle').addEventListener('click', () => {
    const dark = document.documentElement.dataset.theme
      ? document.documentElement.dataset.theme === 'dark'
      : window.matchMedia?.('(prefers-color-scheme: dark)').matches;
    const next = dark ? 'light' : 'dark';
    apply(next);
    saveTheme(next);
  });
}

function onContentClick(e) {
  const button = e.target.closest('button.copy');
  if (!button) return;
  const source = button.closest('figure.ex').querySelector('template.source').content.textContent;
  navigator.clipboard?.writeText(source).then(() => {
    button.textContent = 'Copied';
    setTimeout(() => { button.textContent = 'Copy'; }, 1500);
  }, () => {
    button.textContent = 'Copy failed';
  });
}

export function mountApp(root, { pages, sections }) {
  teardown();
  const pagesBySlug = new Map(pages.map((p) => [p.slug, p]));
  root.innerHTML = shellHtml(sections, pagesBySlug);
  const onKey = setupSearch(root, buildSearchIndex(pages));
  setupTheme(root);
  mountResize(root.querySelector('.layout'));
  root.querySelector('main').addEventListener('click', onContentClick);
  const menu = root.querySelector('.menu-toggle');
  menu.addEventListener('click', () => {
    const open = root.querySelector('.sidebar').classList.toggle('open');
    menu.setAttribute('aria-expanded', String(open));
  });
  const onHash = () => render(root, { sections, pagesBySlug });
  window.addEventListener('hashchange', onHash);
  document.addEventListener('keydown', onKey);
  teardown = () => {
    window.removeEventListener('hashchange', onHash);
    document.removeEventListener('keydown', onKey);
  };
  onHash();
}
