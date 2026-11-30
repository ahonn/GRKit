// What the browser and the device can do. The home page reads it, so it stays apart from the card
// code of the installer.

/** Whether this browser can write to a card, through the File System Access API. */
export const canWriteCards = () => typeof window !== 'undefined' && 'showDirectoryPicker' in window;

/** The parts of `Navigator` that tell a phone or a tablet. */
export interface DeviceNavigator {
  userAgent: string;
  platform: string;
  maxTouchPoints: number;
  userAgentData?: { mobile?: boolean };
}

/** Whether the page runs on a phone or a tablet, where no browser can write to a card. */
export function isMobileDevice(device: DeviceNavigator): boolean {
  if (device.userAgentData?.mobile) return true;
  if (/Android|iPhone|iPad|iPod|Mobile/i.test(device.userAgent)) return true;
  // Safari on an iPad gives the user agent of a Mac, but a Mac has no touch screen.
  return device.platform === 'MacIntel' && device.maxTouchPoints > 1;
}

/** Whether the page runs on an iPhone or an iPad, which can install apps from the App Store. */
export function isAppleMobileDevice(device: DeviceNavigator): boolean {
  if (/iPhone|iPad|iPod/.test(device.userAgent)) return true;
  return device.platform === 'MacIntel' && device.maxTouchPoints > 1;
}

/** Whether the page runs on an Android phone or tablet. */
export function isAndroidDevice(device: DeviceNavigator): boolean {
  return /Android/.test(device.userAgent);
}

/**
 * The hint about writing to a card: on a phone or a tablet, where no browser can, use a
 * computer (`computer`); on a computer whose browser cannot, such as Safari or Firefox, use Chrome
 * or Edge (`browser`); else none.
 */
export function cardHint(device: DeviceNavigator, canWrite: boolean): 'computer' | 'browser' | null {
  if (canWrite) return null;
  return isMobileDevice(device) ? 'computer' : 'browser';
}

/** The card hint of this browser (`cardHint`). */
export const suggestCardHint = () =>
  typeof navigator === 'undefined' ? null : cardHint(navigator as DeviceNavigator, canWriteCards());
