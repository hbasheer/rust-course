const WORD = /[\p{L}\p{N}_&]+/gu;
const words = (text) => (text.toLowerCase().match(WORD) ?? []);
const decode = (s) => s.replace(/&lt;/g, '<').replace(/&gt;/g, '>').replace(/&quot;/g, '"').replace(/&#39;/g, "'").replace(/&amp;/g, '&');

function codeTerms(html) {
  const prose = html.replace(/<pre[\s\S]*?<\/pre>/g, '');
  const sources = [...html.matchAll(/<template class="source">([\s\S]*?)<\/template>/g)].map((m) => decode(m[1]));
  const inline = [...prose.replace(/<template class="source">[\s\S]*?<\/template>/g, '').matchAll(/<code>([\s\S]*?)<\/code>/g)].map((m) => decode(m[1]));
  const chunks = [...sources, ...inline];
  return new Set(chunks.flatMap((c) => c.match(/[A-Za-z_][A-Za-z0-9_]*/g) ?? []).map((t) => t.toLowerCase()));
}

export function buildSearchIndex(pages) {
  return pages.map((p) => ({
    slug: p.slug,
    title: p.data.title,
    titleWords: words(p.data.title),
    headings: p.headings.map((h) => ({ ...h, words: words(h.text) })),
    code: [...codeTerms(p.html)],
  }));
}

const hits = (list, q) => list.some((w) => w.startsWith(q));

export function search(index, query) {
  const q = words(query);
  if (!q.length) return [];
  const results = [];
  for (const entry of index) {
    const heading = entry.headings.find((h) => q.every((w) => hits(h.words, w)));
    const pool = [...entry.titleWords, ...entry.headings.flatMap((h) => h.words), ...entry.code];
    if (!q.every((w) => hits(pool, w))) continue;
    const titleHit = q.every((w) => hits(entry.titleWords, w));
    const score = titleHit ? 0 : heading ? 1 : 2;
    results.push({ score, slug: entry.slug, title: entry.title, ...(titleHit || !heading ? {} : { heading: { id: heading.id, text: heading.text } }) });
  }
  return results.sort((a, b) => a.score - b.score).map(({ score, ...r }) => r);
}
