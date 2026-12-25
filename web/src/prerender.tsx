// The entry that scripts/prerender.mjs builds for Node. It renders the first screen of each page
// of each language, so the HTML of the page holds its text before the script runs.
import { renderToString } from 'react-dom/server';
import { InstallPage } from './App';
import { AppPage } from './components/AppPage';
import { FastbootPage } from './components/FastbootPage';
import { HomePage } from './components/HomePage';
import { LookPages } from './components/LookPages';
import { DocsPage } from './components/DocsPage';
import { PrivacyPage } from './components/PrivacyPage';
import { ResourcesPage } from './components/ResourcesPage';
import { SharePage } from './components/SharePage';
import { en } from './docs/content/en';
import { es } from './docs/content/es';
import { th } from './docs/content/th';
import { ja } from './docs/content/ja';
import { ko } from './docs/content/ko';
import { zhHans } from './docs/content/zh-Hans';
import { zhHant } from './docs/content/zh-Hant';
import { plainInline } from './docs/inline';
import { docPageText } from './docs/meta';
import { DOCS_SITE_PAGES, docSlug, type DocsSitePage } from './docs/pages';
import type { DocBlock, DocsContent } from './docs/types';
import { pageText as sitePageText, STRINGS, type Language } from './i18n';
import { docsPath, pagePath, type Page } from './languagePage';
import { isLookPage } from './lookPages';
import { lookPageContent } from './looks';
import { lookPageName, lookPageText } from './lookStrings';

export { LANGUAGES, STRINGS } from './i18n';
export { LANGUAGE_PATHS } from './languagePage';
export { isLookPage, LOOK_SITE_PAGES } from './lookPages';
export { isIndexed } from './looks';
export { APK_PATH, APP_STORE_URL, REPOSITORY } from './links';
export { DOCS_SITE_PAGES };

const DOCS: Record<Language, DocsContent> = { en, 'zh-Hans': zhHans, 'zh-Hant': zhHant, ja, ko, es, th };

const isDocs = (page: Page): page is DocsSitePage => page === 'docs' || page.startsWith('docs/');

/** The title, the description, and the address of `page`, with the text of a doc or a film look. */
export function pageText(language: Language, page: Page) {
  if (isDocs(page)) return docPageText(language, page, DOCS[language]);
  return isLookPage(page) ? lookPageText(language, page) : sitePageText(language, page);
}

/**
 * The pages above a doc, from the home page down to the doc, each with its name and path. Search
 * results show this trail under the title. Null for a page that is not in the docs.
 */
export function docTrail(language: Language, page: Page): { name: string; path: string }[] | null {
  if (!isDocs(page)) return null;
  const trail = [
    { name: 'GRKit', path: pagePath(language, 'home') },
    { name: STRINGS[language].docsLink, path: docsPath(language) },
  ];
  const slug = docSlug(page);
  if (slug) trail.push({ name: DOCS[language].pages[slug].title, path: pagePath(language, page) });
  return trail;
}

/** The pages above a film look or recipe page, as `docTrail` gives them for a doc. */
export function lookTrail(language: Language, page: Page): { name: string; path: string }[] | null {
  if (!isLookPage(page)) return null;
  const list = page.startsWith('looks') ? 'looks' : 'recipes';
  return [
    { name: 'GRKit', path: pagePath(language, 'home') },
    ...(page === list ? [list] as const : [list, page] as const).map((item) => ({
      name: lookPageName(language, item),
      path: pagePath(language, item),
    })),
  ];
}

/** The site path of the main picture of the page of one look or recipe, or null for another page. */
export function lookImage(page: Page): string | null {
  if (!isLookPage(page)) return null;
  const content = lookPageContent(page);
  if (content.kind === 'look') return `/looks/${content.look.slug}.jpg`;
  return content.kind === 'recipe' ? `/recipes/${content.preset.id}.jpg` : null;
}

/** The text of a block as a reader sees it, or null for a block without text, such as a screen. */
function blockText(block: DocBlock): string | null {
  switch (block.kind) {
    case 'p':
      return plainInline(block.text);
    case 'note':
      return `${block.title}: ${plainInline(block.text)}`;
    case 'steps':
    case 'list':
      return block.items.map(plainInline).join(' ');
    default:
      return null;
  }
}

/**
 * The dates of a doc, and for the common questions, each question (an `h2`) with the text below it
 * as its answer. Null for a page that is not a doc.
 */
export function docFacts(language: Language, page: Page) {
  const slug = isDocs(page) ? docSlug(page) : null;
  if (!slug) return null;
  const doc = DOCS[language].pages[slug];
  const questions: { question: string; answer: string }[] = [];
  if (slug === 'faq') {
    for (const block of doc.blocks) {
      if (block.kind === 'h2') questions.push({ question: block.text, answer: '' });
      else if (questions.length > 0) {
        const text = blockText(block);
        const last = questions.at(-1)!;
        if (text) last.answer = last.answer ? `${last.answer} ${text}` : text;
      }
    }
  }
  return { published: doc.published, updated: doc.updated, questions };
}

export const VERSION = __GRKIT_VERSION__;

/** The markup of `page` in `language`, as a browser without a card or storage shows it first. */
export function render(language: Language, page: Page): string {
  if (isDocs(page)) return renderToString(<DocsPage language={language} page={page} content={DOCS[language]} />);
  if (isLookPage(page)) return renderToString(<LookPages initialLanguage={language} page={page} />);
  switch (page) {
    case 'home':
      return renderToString(<HomePage initialLanguage={language} />);
    case 'install':
      return renderToString(<InstallPage initialLanguage={language} />);
    case 'fastboot':
      return renderToString(<FastbootPage initialLanguage={language} />);
    case 'resources':
      return renderToString(<ResourcesPage initialLanguage={language} />);
    case 'app':
      return renderToString(<AppPage initialLanguage={language} />);
    case 'app/privacy':
      return renderToString(<PrivacyPage initialLanguage={language} />);
    case 'recipe':
    case 'filmlook':
      return renderToString(<SharePage initialLanguage={language} page={page} />);
  }
}
