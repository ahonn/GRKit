import type { ImgHTMLAttributes } from 'react';
import { siteUrl } from './catalog';
import { avifWidths } from './avifWidths';
import { LANDING_PHOTOS } from './landing-data';

/** A JPEG of the site and its AVIF copies (`avifWidths`). A browser without AVIF gets the JPEG. */
export interface SitePicture {
  src: string;
  avif: string;
}

/** The picture of the JPEG at `path` under the site root, `width` pixels wide. */
export function sitePicture(path: string, width: number, resize = true): SitePicture {
  const name = path.replace(/\.jpg$/, '');
  return {
    src: siteUrl(path),
    avif: avifWidths(width, resize)
      .map((step) => `${siteUrl(`${name}-${step}w.avif`)} ${step}w`)
      .join(', '),
  };
}

/**
 * A site picture, as an `img` with the AVIF copy that fits `sizes`. The `picture` element takes
 * no box (styles.css), so the styles of the `img` apply as without it.
 */
export function Picture({
  picture,
  sizes,
  ...image
}: { picture: SitePicture; sizes: string } & Omit<ImgHTMLAttributes<HTMLImageElement>, 'src' | 'srcSet' | 'sizes'>) {
  return (
    <picture>
      <source type="image/avif" srcSet={picture.avif} sizes={sizes} />
      <img src={picture.src} {...image} />
    </picture>
  );
}

/**
 * Loads `pictures` into the cache after the page has loaded, as a `Picture` at `sizes` would
 * load them, so that a later choice shows at once.
 */
export function prefetchPictures(pictures: readonly SitePicture[], sizes: string): void {
  const load = () => {
    for (const { src, avif } of pictures) {
      const picture = document.createElement('picture');
      const source = document.createElement('source');
      source.type = 'image/avif';
      source.srcset = avif;
      source.sizes = sizes;
      const image = document.createElement('img');
      image.fetchPriority = 'low';
      picture.append(source, image);
      image.src = src;
    }
  };
  if (document.readyState === 'complete') load();
  else addEventListener('load', load, { once: true });
}

/**
 * The pictures of each preset: the camera developed a RAW photo with the recipe and without it
 * (scripts/build-landing.mjs). Presets that share a photo share its picture without a recipe.
 */
export const PRESET_PICTURES: Readonly<
  Record<string, { recipe: SitePicture; original: SitePicture; photo: keyof typeof LANDING_PHOTOS }>
> = {
  'cinestill-800t': { recipe: recipePicture('cinestill-800t'), original: recipePicture('takeaway'), photo: 'takeaway' },
  'bennet-800': { recipe: recipePicture('bennet-800'), original: recipePicture('dunes'), photo: 'dunes' },
  'reggie-negative': { recipe: recipePicture('reggie-negative'), original: recipePicture('corner'), photo: 'corner' },
  'bennet-bw800': { recipe: recipePicture('bennet-bw800'), original: recipePicture('platform'), photo: 'platform' },
  'portra-160': { recipe: recipePicture('portra-160'), original: recipePicture('cat'), photo: 'cat' },
  'cotton-color-400': { recipe: recipePicture('cotton-color-400'), original: recipePicture('azaleas'), photo: 'azaleas' },
  'candy-color-400': { recipe: recipePicture('candy-color-400'), original: recipePicture('havana'), photo: 'havana' },
  lanzarote: { recipe: recipePicture('lanzarote'), original: recipePicture('coast'), photo: 'coast' },
  'dante-sisofo-street-bw': {
    recipe: recipePicture('dante-sisofo-street-bw'),
    original: recipePicture('alley'),
    photo: 'alley',
  },
};

/** A picture of public/recipes/, 720 x 540. */
function recipePicture(name: string): SitePicture {
  return sitePicture(`recipes/${name}.jpg`, 720);
}
