import { defineConfig } from 'vite';
import pages from './vite-plugin-pages.js';

export default defineConfig({
  plugins: [pages()],
  test: {
    environment: 'jsdom',
    environmentOptions: { jsdom: { url: 'http://localhost/' } },
    include: ['test/**/*.test.js'],
    // Node 25+ defines its own global localStorage, which hides jsdom's.
    poolOptions: { forks: { execArgv: ['--no-experimental-webstorage'] } },
  },
});
