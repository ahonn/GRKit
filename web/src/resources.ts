import type { Language } from './i18n';

/** A video or article about GRKit that the Resources page lists. */
export interface ResourceLink {
  id: string;
  kind: 'video' | 'article';
  href: string;
  /** The title as the publisher shows it. */
  title: string;
  /** The channel or site name. */
  source: string;
}

/**
 * Videos and articles that help people install or understand GRKit. The Resources page lists
 * them; Fast start, the installer and the home page point at some of them. Keep the list short:
 * only links that help a user.
 */
export const RESOURCE_LINKS = [
  {
    id: 'drnick-full',
    kind: 'video',
    href: 'https://www.youtube.com/watch?v=DBF2UyQg8jY',
    title: 'Ricoh GR IV GRKit FULL Tutorial: Fast Start Install, Bloom, Halation & 40mm Crop',
    source: 'DRNICKDANGER',
  },
  {
    id: 'drnick-1-7',
    kind: 'video',
    href: 'https://www.youtube.com/watch?v=AYx4M9sFBt0',
    title: 'GRKit 1.7.0 Changes EVERYTHING – The Ricoh GR Is Now the Ultimate Compact Camera',
    source: 'DRNICKDANGER',
  },
  {
    id: 'drnick-intro',
    kind: 'video',
    href: 'https://www.youtube.com/watch?v=447B_-sNfoA',
    title: 'GRKit for Ricoh GR IV! New Film Simulations, Aspect Ratios, Grain & More!',
    source: 'DRNICKDANGER',
  },
  {
    id: 'shot-by-allday',
    kind: 'video',
    href: 'https://www.youtube.com/watch?v=g64gsuVaQms',
    title: 'I Put Fujifilm Film Recipes on My Ricoh GR IV with GRKIT',
    source: 'SHOT BY ALLDAY',
  },
  {
    id: 'whitegraphy',
    kind: 'video',
    href: 'https://www.youtube.com/watch?v=UlTxPgetahY',
    title: '주머니 속의 617, 리코 GR에 엑스팬이 들어왔다 | GR4, GRKit 설치부터 사용까지',
    source: '화이트그라피 whitegraphy',
  },
  {
    id: 'pentax-rumors',
    kind: 'article',
    href: 'https://pentaxrumors.com/2026/11/07/grkit-offers-film-looks-and-xpan-for-ricoh-gr-cameras-no-firmware-flashing-required/',
    title: 'GRKit offers film looks and XPan for Ricoh GR cameras, no firmware flashing required',
    source: 'Pentax & Ricoh Rumors',
  },
  {
    id: 'diy-photography',
    kind: 'article',
    href: 'https://www.diyphotography.net/grkit-ricoh-gr-film-looks/',
    title: 'GRKit Brings Film Looks and XPan Framing to Ricoh GR Cameras Without Firmware Changes',
    source: 'DIY Photography',
  },
  {
    id: '852-camera',
    kind: 'article',
    href: 'https://852-camera.com/blog/grkit-ricoh-gr-film-looks-xpan-sd-card',
    title: 'GRKit 介紹｜Ricoh GR 底片風格、XPan 比例與 SD 卡新玩法',
    source: '852.CAMERA',
  },
  {
    id: 'note-film-comparison',
    kind: 'article',
    href: 'https://note.com/maximum_aperture/n/nada32aab6e1c',
    title: 'リコーGRでフィルムシミュレーション「GRKit」（２）〜フィルム再現の比較編',
    source: '絞り開放戦線',
  },
  {
    id: 'cined',
    kind: 'article',
    href: 'https://www.cined.com/ricoh-gr-iv-hasselblad-x2d-community-mods-film-looks-af-c-400mp-pixel-shift/',
    title: 'Hasselblad X2D, FUJIFILM X70 and Ricoh GR Community Mods – Film Looks, AF-C, 400MP Pixel Shift and 65:24',
    source: 'CineD',
  },
  {
    id: 'abduzeedo',
    kind: 'article',
    href: 'https://abduzeedo.com/grkit-adds-film-looks-and-xpan-crops-ricoh-gr-cameras',
    title: 'GRKit Adds Film Looks and XPan Crops to Ricoh GR Cameras',
    source: 'Abduzeedo',
  },
] as const satisfies readonly ResourceLink[];

export type ResourceId = (typeof RESOURCE_LINKS)[number]['id'];

/** The full install and Fast start walkthrough that Fast start and Resources highlight. */
export const PRIMARY_VIDEO = RESOURCE_LINKS[0];

function resource(id: ResourceId): ResourceLink {
  return RESOURCE_LINKS.find((item) => item.id === id)!;
}

/**
 * The install walkthrough in the page language, where one shows the install itself; other
 * languages get the English one. An article that only describes GRKit does not count.
 */
const INSTALL_GUIDES: Partial<Record<Language, ResourceId>> = { ko: 'whitegraphy' };

/** The install walkthrough that the installer links to in `language`. */
export function installGuide(language: Language): ResourceLink {
  return resource(INSTALL_GUIDES[language] ?? PRIMARY_VIDEO.id);
}

/** The coverage that the home page names in every language, after the coverage in its language. */
const PRESS: readonly ResourceId[] = ['pentax-rumors', 'diy-photography', 'cined', 'abduzeedo'];
const LOCAL_PRESS: Partial<Record<Language, ResourceId>> = { 'zh-Hant': '852-camera', ja: 'note-film-comparison' };

/** The articles that the home page names in `language`. */
export function pressFor(language: Language): readonly ResourceLink[] {
  const local = LOCAL_PRESS[language];
  return (local ? [local, ...PRESS] : PRESS).map(resource);
}
