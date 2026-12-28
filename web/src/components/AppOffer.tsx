import type { Strings } from '../i18n';

interface AppOfferProps {
  strings: Strings;
  name: string;
  /** The small line under the name, such as the phones the app is for. */
  detail: string;
  note: string;
  icon: string;
  /** The page of the app, where the button goes. */
  href: string;
  /** The QR code of that page, on a computer: the app goes on the phone. */
  code?: string | undefined;
  /** The app that the page puts first. */
  primary?: boolean;
}

/** A phone app in a frame, once GRKit is on its way to the camera. */
export function AppOffer({ strings: t, name, detail, note, icon, href, code, primary = false }: AppOfferProps) {
  return (
    <div className="app-offer">
      {code && <img className="app-offer-code" src={code} alt="" width="144" height="144" />}
      <div className="app-offer-text">
        <p className="app-offer-name">
          <img src={icon} alt="" width="40" height="40" />
          <span>
            <strong>{name}</strong>
            <small>{detail}</small>
          </span>
        </p>
        <p>{note}</p>
        {code && <p>{t.appOfferScan}</p>}
        <a className={primary ? 'button small primary' : 'button small'} href={href}>
          {t.appOfferOpen}
        </a>
      </div>
    </div>
  );
}
