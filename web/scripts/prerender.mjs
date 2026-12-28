// Writes the language pages, the sitemap, the 404 page, and the edge worker after `vite build`.
//
// Search engines and link previews read the HTML that the server sends. The page renders in the
// browser, so this script renders the first screen of each page of each language into its own
// file: the home page (dist/index.html for English, dist/<language>/index.html), the installer
// (install/index.html under each), the fast-boot firmware page (fastboot/index.html under each),
// the resources page (resources/index.html under each), the page of the phone app (app/index.html
// under each) and its privacy policy (app/privacy/), the pages that open share links
// (recipe/ and filmlook/ under each), the film look and recipe pages (looks/ and recipes/ under
// each), and the docs (docs/ under each). Each page names its other languages with
// hreflang links. The edge worker sends a visitor of the root page to the home page of their
// language.
import { createHash } from 'node:crypto';
import { mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { build } from 'vite';
import { sharePagePlausible } from '../plausible.ts';

const SITE = 'https://grkit.app';
const web = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const dist = join(web, 'dist');
// Inside web/, so the Node build resolves react and the other packages from web/node_modules.
const server = join(web, 'node_modules', '.cache', 'grkit-prerender');

/** The `content` or text of an HTML attribute or element. */
const escape = (text) =>
  text.replaceAll('&', '&amp;').replaceAll('<', '&lt;').replaceAll('>', '&gt;').replaceAll('"', '&quot;');

/** Replaces the one match of `pattern` in `html`, and fails when the template has none. */
function replaceOne(html, pattern, replacement) {
  if (!pattern.test(html)) throw new Error(`dist/index.html has no match for ${pattern}`);
  return html.replace(pattern, replacement);
}

/** The headers of the `/*` rule in `_headers`, which the worker adds to the root page. */
function siteHeaders(file) {
  const headers = {};
  let all = false;
  for (const line of readFileSync(file, 'utf8').split('\n')) {
    if (line.trim() === '' || line.trimStart().startsWith('#')) continue;
    if (!/^\s/.test(line)) {
      all = line.trim() === '/*';
      continue;
    }
    if (!all) continue;
    const colon = line.indexOf(':');
    headers[line.slice(0, colon).trim()] = line.slice(colon + 1).trim();
  }
  if (!headers['Content-Security-Policy']) throw new Error('_headers has no Content-Security-Policy for /*');
  return headers;
}

async function renderer() {
  await build({
    root: web,
    logLevel: 'warn',
    build: { ssr: 'src/prerender.tsx', outDir: server, emptyOutDir: true, copyPublicDir: false, license: false },
  });
  // The page renders as for a browser that it knows nothing about. Node has its own navigator
  // and storage, which would show the hints for an unknown browser. Without a browser, the
  // catalog requests never answer, so the effect lists render their fallback.
  for (const name of ['navigator', 'localStorage', 'sessionStorage']) {
    Object.defineProperty(globalThis, name, { value: undefined, configurable: true });
  }
  globalThis.fetch = () => new Promise(() => {});
  return import(pathToFileURL(join(server, 'prerender.js')).href);
}

async function edgeWorker(headers, apkPath) {
  await build({
    root: web,
    configFile: false,
    logLevel: 'warn',
    define: { __SITE_HEADERS__: JSON.stringify(headers) },
    build: {
      outDir: dist,
      emptyOutDir: false,
      copyPublicDir: false,
      minify: false,
      target: 'es2022',
      lib: { entry: 'src/edge.ts', formats: ['es'], fileName: () => '_worker.js' },
    },
  });
  // Only the root page and the APK path run the worker. Pages serves the other files directly.
  writeFileSync(join(dist, '_routes.json'), `${JSON.stringify({ version: 1, include: ['/', apkPath], exclude: [] }, null, 2)}\n`);
}

const template = readFileSync(join(dist, 'index.html'), 'utf8');
const manifest = JSON.parse(readFileSync(join(dist, '.vite', 'manifest.json'), 'utf8'));
const {
  render,
  APK_PATH,
  APP_STORE_URL,
  DOCS_SITE_PAGES,
  LANGUAGES,
  LANGUAGE_PATHS,
  LOOK_SITE_PAGES,
  REPOSITORY,
  STRINGS,
  VERSION,
  docFacts,
  docTrail,
  isIndexed,
  isLookPage,
  lookImage,
  lookTrail,
  pageText,
} = await renderer();
const codes = LANGUAGES.map((language) => language.code);
const pageUrl = (code, page = 'home') => `${SITE}${pageText(code, page).path}`;

/**
 * The pages of each language. Search engines index the home page, the installer, the app page, the
 * film looks, the recipes, and the docs.
 */
const PAGES = [
  { page: 'home', index: true },
  { page: 'install', index: true },
  { page: 'fastboot', index: false },
  { page: 'resources', index: false },
  { page: 'app', index: true },
  { page: 'app/privacy', index: false },
  // The share pages show only what the fragment of a link holds.
  { page: 'recipe', index: false, share: true },
  { page: 'filmlook', index: false, share: true },
  ...LOOK_SITE_PAGES.map((page) => ({ page, index: isIndexed(page) })),
  ...DOCS_SITE_PAGES.map((page) => ({ page, index: true })),
];

/** The modules that src/main.tsx imports for `page` in `code`. Each one starts a chunk. */
function pageModules(code, page) {
  if (page === 'docs' || page.startsWith('docs/')) return ['src/components/DocsPage.tsx', `src/docs/content/${code}.ts`];
  if (isLookPage(page)) return ['src/components/LookPages.tsx', 'src/lookStrings.ts'];
  const modules = {
    home: 'src/components/HomePage.tsx',
    install: 'src/installPage.tsx',
    fastboot: 'src/components/FastbootPage.tsx',
    resources: 'src/components/ResourcesPage.tsx',
    app: 'src/components/AppPage.tsx',
    'app/privacy': 'src/components/PrivacyPage.tsx',
    recipe: 'src/components/SharePage.tsx',
    filmlook: 'src/components/SharePage.tsx',
  };
  return [modules[page], ...(isSharePage(page) ? ['src/analytics.ts'] : [])];
}

const isSharePage = (page) => page === 'recipe' || page === 'filmlook';
const isDocsPage = (page) => page === 'docs' || page.startsWith('docs/');

/**
 * The chunks of `page` and the chunks that they import. The page script imports them only after
 * it runs, so without a preload the browser starts them one round trip late.
 */
function pageChunks(code, page) {
  const files = new Set();
  const add = (key) => {
    const chunk = manifest[key];
    if (!chunk) throw new Error(`The Vite manifest has no ${key}`);
    // The template loads the entry and preloads its own imports.
    if (chunk.isEntry || files.has(chunk.file) || template.includes(`"/${chunk.file}"`)) return;
    files.add(chunk.file);
    for (const imported of chunk.imports ?? []) add(imported);
  };
  for (const key of pageModules(code, page)) {
    if (!manifest[key]?.isDynamicEntry) throw new Error(`The site does not import ${key} on demand`);
    add(key);
  }
  return [...files];
}

/**
 * The project behind the site. The home page describes it in full, and the other pages name it as
 * the author and publisher, with its `@id` and its name.
 */
const ORGANIZATION_ID = `${SITE}/#organization`;
const organization = {
  '@type': 'Organization',
  '@id': ORGANIZATION_ID,
  name: 'GRKit',
  url: `${SITE}/`,
  logo: `${SITE}/app-icon.svg`,
  sameAs: [REPOSITORY],
};
const organizationRef = { '@type': 'Organization', '@id': ORGANIZATION_ID, name: 'GRKit' };

function structuredData(code) {
  const strings = STRINGS[code];
  const data = {
    '@context': 'https://schema.org',
    '@graph': [
      { '@type': 'WebSite', '@id': `${SITE}/#website`, name: 'GRKit', url: `${SITE}/`, inLanguage: codes, publisher: organizationRef },
      organization,
      {
        '@type': 'SoftwareApplication',
        name: 'GRKit',
        url: pageUrl(code),
        description: strings.description,
        inLanguage: code,
        applicationCategory: 'MultimediaApplication',
        operatingSystem: 'RICOH GR III, GR IIIx, GR IV',
        softwareVersion: VERSION,
        image: `${SITE}/og.jpg`,
        isAccessibleForFree: true,
        offers: { '@type': 'Offer', price: '0', priceCurrency: 'USD' },
        author: organizationRef,
        sameAs: [REPOSITORY],
      },
    ],
  };
  return jsonLd(data);
}

/** A JSON-LD block ends at `</script>`, so `<` never appears as itself. */
const jsonLd = (data) => JSON.stringify(data).replaceAll('<', '\\u003c');

/**
 * An article on the site. `Article` and not a subtype such as `TechArticle`: AI search audits such
 * as Ahrefs look for `Article`, `NewsArticle`, or `BlogPosting` only.
 */
function article(code, page, headline, dates) {
  const text = pageText(code, page);
  return {
    '@type': 'Article',
    headline,
    description: text.description,
    url: pageUrl(code, page),
    mainEntityOfPage: pageUrl(code, page),
    inLanguage: code,
    image: `${SITE}/og.jpg`,
    ...(dates?.published ? { datePublished: dates.published } : {}),
    ...(dates?.updated ? { dateModified: dates.updated } : {}),
    author: organizationRef,
    publisher: organizationRef,
    isPartOf: { '@id': `${SITE}/#website` },
    about: { '@type': 'SoftwareApplication', name: 'GRKit' },
  };
}

/** The structured data of the installer, which explains how to write GRKit to a card. */
function installStructuredData(code) {
  return jsonLd({ '@context': 'https://schema.org', ...article(code, 'install', STRINGS[code].installTitle) });
}

/**
 * The structured data of the page of the phone app. It names no price: the app changes from free
 * to paid, and a stale price in the search results is worse than none.
 */
function appStructuredData(code) {
  const text = pageText(code, 'app');
  return jsonLd({
    '@context': 'https://schema.org',
    '@type': 'MobileApplication',
    name: 'GRKit',
    url: pageUrl(code, 'app'),
    description: text.description,
    inLanguage: code,
    image: `${SITE}/og.jpg`,
    applicationCategory: 'PhotographyApplication',
    operatingSystem: 'iOS, Android',
    installUrl: APP_STORE_URL,
    author: organizationRef,
    publisher: organizationRef,
  });
}

/** The trail of a page, from the home page down to the page itself. */
function breadcrumbs(trail) {
  return {
    '@type': 'BreadcrumbList',
    itemListElement: trail.map((item, index) => ({
      '@type': 'ListItem',
      position: index + 1,
      name: item.name,
      item: `${SITE}${item.path}`,
    })),
  };
}

/** The structured data of a film look or recipe page: its trail, and for one look or recipe, the article. */
function lookStructuredData(code, page) {
  const image = lookImage(page);
  const graph = [breadcrumbs(lookTrail(code, page))];
  if (image) {
    const headline = pageText(code, page).title.replace(/ · GRKit$/, '');
    graph.push({ ...article(code, page, headline), image: `${SITE}${image}` });
  }
  return jsonLd({ '@context': 'https://schema.org', '@graph': graph });
}

/**
 * The structured data of a docs page: its place under the docs, and for a doc, the article, and
 * for the common questions, each question with its answer. Search results can show the trail in
 * place of the address.
 */
function docsStructuredData(code, page) {
  const trail = docTrail(code, page);
  const graph = [breadcrumbs(trail)];
  if (page !== 'docs') {
    const facts = docFacts(code, page);
    graph.push(article(code, page, trail.at(-1).name, facts));
    if (facts.questions.length > 0) {
      graph.push({
        '@type': 'FAQPage',
        url: pageUrl(code, page),
        inLanguage: code,
        mainEntity: facts.questions.map(({ question, answer }) => ({
          '@type': 'Question',
          name: question,
          acceptedAnswer: { '@type': 'Answer', text: answer },
        })),
      });
    }
  }
  return jsonLd({ '@context': 'https://schema.org', '@graph': graph });
}

/** The HTML of `page` in `code`, with its title, description, address, and other languages. */
function htmlPage(code, { page, index, share = false }) {
  const text = pageText(code, page);
  const title = escape(text.title);
  const description = escape(text.description);
  // The fragment of a share page is the shared payload, which analytics must not get.
  let html = share ? sharePagePlausible(template) : template;
  html = replaceOne(html, /<html lang="[^"]*">/, `<html lang="${code}">`);
  html = replaceOne(html, /<title>[^<]*<\/title>/, `<title>${title}</title>`);
  html = replaceOne(html, /(<meta\s+name="description"\s+content=")[^"]*(")/, `$1${description}$2`);
  html = replaceOne(html, /(<meta property="og:url" content=")[^"]*(")/, `$1${pageUrl(code, page)}$2`);
  html = replaceOne(html, /(<meta property="og:title" content=")[^"]*(")/, `$1${title}$2`);
  html = replaceOne(html, /(<meta property="og:description" content=")[^"]*(")/, `$1${description}$2`);
  const head = [
    ...(index ? [] : ['<meta name="robots" content="noindex" />']),
    // Safari on an iPhone or an iPad shows a banner to the app in the App Store. Safari gives the app
    // the address of the page, so a share page, with the shared payload in its address, has none.
    ...(share ? [] : [`<meta name="apple-itunes-app" content="app-id=${APP_STORE_URL.match(/id(\d+)$/)[1]}" />`]),
    `<link rel="canonical" href="${pageUrl(code, page)}" />`,
    ...codes.map((other) => `<link rel="alternate" hreflang="${other}" href="${pageUrl(other, page)}" />`),
    ...(index ? [`<link rel="alternate" hreflang="x-default" href="${pageUrl('en', page)}" />`] : []),
    ...(page === 'home' ? [`<script type="application/ld+json">${structuredData(code)}</script>`] : []),
    ...(isDocsPage(page) ? [`<script type="application/ld+json">${docsStructuredData(code, page)}</script>`] : []),
    ...(isLookPage(page) ? [`<script type="application/ld+json">${lookStructuredData(code, page)}</script>`] : []),
    ...(page === 'install' ? [`<script type="application/ld+json">${installStructuredData(code)}</script>`] : []),
    ...(page === 'app' ? [`<script type="application/ld+json">${appStructuredData(code)}</script>`] : []),
    ...pageChunks(code, page).map((file) => `<link rel="modulepreload" crossorigin href="/${file}" />`),
  ].join('\n    ');
  html = replaceOne(html, /<\/head>/, `  ${head}\n  </head>`);
  return replaceOne(html, /<div id="root"><\/div>/, `<div id="root">${render(code, page)}</div>`);
}

/** The value of an HTML attribute as the browser reads it. */
const unescape = (text) =>
  text.replaceAll('&quot;', '"').replaceAll('&#x27;', "'").replaceAll('&lt;', '<').replaceAll('&gt;', '>').replaceAll('&amp;', '&');

/**
 * Allows the style attributes of the rendered pages in the Content-Security-Policy of `_headers`.
 * The page itself sets styles through the DOM, which the policy allows, but a style attribute
 * in the HTML needs its hash. Without them, the compare slider and the frames lose their layout
 * until the script runs.
 */
function allowStyleAttributes(file, pages) {
  const styles = new Set();
  for (const html of pages) {
    for (const match of html.matchAll(/\sstyle="([^"]*)"/g)) styles.add(unescape(match[1]));
  }
  if (styles.size === 0) return;
  const hashes = [...styles]
    .sort()
    .map((style) => `'sha256-${createHash('sha256').update(style).digest('base64')}'`)
    .join(' ');
  const headers = readFileSync(file, 'utf8');
  const policy = /(Content-Security-Policy:[^\n]*style-src 'self')/;
  if (!policy.test(headers)) throw new Error("_headers has no style-src 'self' in its Content-Security-Policy");
  writeFileSync(file, headers.replace(policy, `$1 'unsafe-hashes' ${hashes}`));
}

const pages = [];
for (const kind of PAGES) {
  for (const code of codes) {
    const file = join(dist, `.${pageText(code, kind.page).path}`, 'index.html');
    mkdirSync(dirname(file), { recursive: true });
    const html = htmlPage(code, kind);
    writeFileSync(file, html);
    pages.push(html);
  }
}
allowStyleAttributes(join(dist, '_headers'), pages);

// Pages serves 404.html with status 404 for a path without a file. Without it, Pages serves the
// root page for every path, and search engines see each wrong address as a copy of the site.
let notFound = template;
notFound = replaceOne(notFound, /<title>[^<]*<\/title>/, '<title>Page not found · GRKit</title>');
notFound = replaceOne(notFound, /<meta\s+name="description"[^>]*>/, '<meta name="robots" content="noindex" />');
notFound = notFound.replace(/\s*<script\b[^>]*\bsrc="[^"]*"[^>]*><\/script>/g, '');
notFound = notFound.replace(/\s*<link rel="modulepreload"[^>]*>/g, '');
notFound = replaceOne(
  notFound,
  /<div id="root"><\/div>/,
  `<main class="not-found"><h1>GRKit</h1><p>Page not found.</p><p>${codes
    .map((code) => `<a href="${LANGUAGE_PATHS[code]}" lang="${code}">${escape(LANGUAGES.find((item) => item.code === code).label)}</a>`)
    .join(' · ')}</p></main>`,
);
writeFileSync(join(dist, '404.html'), notFound);

/**
 * The `<lastmod>` line of a doc that has a date. Other pages have none: a date that is not the day
 * of the last change makes search engines ignore the dates of the whole sitemap.
 */
function lastmod(code, page) {
  const updated = isDocsPage(page) ? docFacts(code, page)?.updated : undefined;
  return updated ? `    <lastmod>${updated}</lastmod>\n` : '';
}

const urls = PAGES.filter((kind) => kind.index)
  .flatMap(({ page }) =>
    codes.map(
      (code) =>
        `  <url>\n    <loc>${pageUrl(code, page)}</loc>\n${lastmod(code, page)}${codes
          .map((other) => `    <xhtml:link rel="alternate" hreflang="${other}" href="${pageUrl(other, page)}"/>`)
          .join('\n')}\n    <xhtml:link rel="alternate" hreflang="x-default" href="${pageUrl('en', page)}"/>\n  </url>`,
    ),
  )
  .join('\n');
writeFileSync(
  join(dist, 'sitemap.xml'),
  `<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:xhtml="http://www.w3.org/1999/xhtml">\n${urls}\n</urlset>\n`,
);

await edgeWorker(siteHeaders(join(dist, '_headers')), APK_PATH);
rmSync(server, { recursive: true, force: true });
