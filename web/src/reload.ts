const RELOADED_KEY = 'grkit.chunkReload';

/**
 * Loads the page once more, for a page that a newer release replaced: the site no longer has the
 * build files or the release data of this page, and the page loads again with those of the new
 * release. Returns false and leaves the page as it is when it loaded once more for this path
 * already in this tab, so a failure that a reload does not fix does not repeat the reload.
 */
export function reloadOnce(): boolean {
  try {
    if (sessionStorage.getItem(RELOADED_KEY) === location.pathname) return false;
    sessionStorage.setItem(RELOADED_KEY, location.pathname);
  } catch {
    return false;
  }
  location.reload();
  return true;
}
