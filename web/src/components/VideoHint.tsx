import type { ResourceLink } from '../resources';

/** A note that links to a walkthrough and names its author, such as the install or Fast start video. */
export function VideoHint({ text, item }: { text: readonly [string, string, string]; item: ResourceLink }) {
  const [before, link, by] = text;
  return (
    <p className="note">
      {before}
      <a href={item.href} target="_blank" rel="noreferrer">
        {link}
      </a>
      {by}
      <span className="resource-source">{item.source}</span>
    </p>
  );
}
