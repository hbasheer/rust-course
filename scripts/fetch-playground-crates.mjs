import { writeFileSync } from 'node:fs';

const res = await fetch('https://play.rust-lang.org/meta/crates');
if (!res.ok) throw new Error(`Playground crate list request failed: ${res.status}`);
const { crates } = await res.json();
const names = [...new Set(crates.map((c) => c.name))].sort();
writeFileSync(new URL('../data/playground-crates.json', import.meta.url), `${JSON.stringify(names, null, 1)}\n`);
console.log(`saved ${names.length} crates`);
