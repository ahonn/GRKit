import { useState, useSyncExternalStore } from 'react';
import { isAndroidDevice, isAppleMobileDevice, type DeviceNavigator } from '../device';
import type { Strings } from '../i18n';
import { LANDING_HERO } from '../landing';

/** The device the bar is for. Each has its own store and its own closed state. */
type Platform = 'ios' | 'android';

/**
 * GR Snap, an app by the author of GRKit, in the store of each platform. The referrer names this
 * bar in the reports of Google Play.
 */
const STORE_URLS: Readonly<Record<Platform, string>> = {
  ios: 'https://apps.apple.com/app/gr-snap-ricoh-gr-wireless/id6768040383',
  android:
    'https://play.google.com/store/apps/details?id=studio.techflow.grsnap.android&referrer=utm_source%3Dgrkit%26utm_medium%3Dandroid-bar',
};

const CLOSED_KEYS: Readonly<Record<Platform, string>> = {
  ios: 'grkit.appPromo',
  android: 'grkit.appPromoAndroid',
};

/** The platform of this device while the user has not closed its bar, or null. */
function initialPlatform(): Platform | null {
  if (typeof navigator === 'undefined') return null;
  const device = navigator as DeviceNavigator;
  const platform = isAppleMobileDevice(device) ? 'ios' : isAndroidDevice(device) ? 'android' : null;
  if (!platform) return null;
  try {
    return localStorage.getItem(CLOSED_KEYS[platform]) === 'closed' ? null : platform;
  } catch {
    return platform;
  }
}

/** Calls `change` when the page scrolls or resizes. */
function subscribeScroll(change: () => void): () => void {
  addEventListener('scroll', change, { passive: true });
  addEventListener('resize', change);
  return () => {
    removeEventListener('scroll', change);
    removeEventListener('resize', change);
  };
}

/**
 * Whether the landing hero has scrolled out of view. Before the hero is in the page (the first
 * render), it has not: the bar never shows over the hero, even for a frame.
 */
function pastHero(): boolean {
  const hero = document.getElementById(LANDING_HERO);
  return !!hero && hero.getBoundingClientRect().bottom <= 0;
}

/**
 * A bar at the bottom of the screen that links to GR Snap, on an iPhone, an iPad or an Android
 * device until the user closes it.
 */
export function AppPromo({ strings }: { strings: Strings }) {
  const [platform, setPlatform] = useState(initialPlatform);
  if (!platform) return null;
  return <PromoBar strings={strings} platform={platform} onClose={() => setPlatform(null)} />;
}

/**
 * The bar, which waits until the landing hero scrolls away, so it does not compete with the install
 * action or cover the film looks. It follows the scroll only while it can show.
 */
function PromoBar({
  strings,
  platform,
  onClose,
}: {
  strings: Strings;
  platform: Platform;
  onClose: () => void;
}) {
  const past = useSyncExternalStore(subscribeScroll, pastHero, () => false);
  if (!past) return null;

  const close = () => {
    onClose();
    try {
      localStorage.setItem(CLOSED_KEYS[platform], 'closed');
    } catch {
      // Without storage, the bar comes back on the next visit.
    }
  };

  return (
    <>
      {/* Keeps the end of the page clear of the fixed bar. */}
      <div className="app-promo-space" aria-hidden="true" />
      <aside className="app-promo" aria-label="GR Snap">
        <img src="/gr-snap.png" alt="" width="40" height="40" />
        <div className="app-promo-text">
          <strong>GR Snap</strong>
          <span>{strings.appPromo}</span>
          <small>{strings.appPromoMaker}</small>
        </div>
        <a className="button small primary" href={STORE_URLS[platform]}>
          {strings.appPromoOpen}
        </a>
        <button type="button" className="app-promo-close" aria-label={strings.appPromoClose} onClick={close}>
          <svg viewBox="0 0 16 16" width="16" height="16" aria-hidden="true" focusable="false">
            <path d="M3 3l10 10M13 3L3 13" stroke="currentColor" strokeWidth="1.5" />
          </svg>
        </button>
      </aside>
    </>
  );
}
