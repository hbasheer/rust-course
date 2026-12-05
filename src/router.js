export function currentRoute(hash = window.location.hash) {
  const path = hash.replace(/^#\/?/, '');
  const [slug, anchor] = path.split('#');
  return { slug: decodeURIComponent(slug || ''), anchor: anchor ? decodeURIComponent(anchor) : null };
}
