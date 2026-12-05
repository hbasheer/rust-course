const BASE = 'https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=';

export const playgroundUrl = (source) => BASE + encodeURIComponent(source);

export const sourceFromPlaygroundUrl = (url) => new URL(url).searchParams.get('code');
