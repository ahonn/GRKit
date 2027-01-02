import { afterEach, describe, expect, it, vi } from 'vitest';
import {
  downloadErrorProps,
  downloadProps,
  importProps,
  nativeLooksProps,
  trackShare,
  trackSharePageView,
} from './analytics';
import { CAMERAS } from './cameras';
import { planModules, type ModuleKey } from './modules';
import { TooManyEffects } from './package';
import { TransferError } from './transfer';

const camera = (key: string) => CAMERAS.find((item) => item.key === key)!;

describe('downloadProps', () => {
  it('gives the camera, the effect count, the language, and each module', () => {
    const gr3 = camera('gr3');
    const enabled = new Set<ModuleKey>(['filmLook', 'framing']);
    const plan = planModules(enabled, 2, gr3.support!.modules);
    expect(downloadProps(gr3, plan, 2, 'zh-Hans')).toEqual({
      camera: 'gr3',
      effects: '2',
      language: 'zh-Hans',
      filmLook: 'on',
      framing: 'on',
      crop: 'off',
      guides: 'off',
      dateStamp: 'off',
      glow: 'off',
      border: 'off',
      grain: 'off',
      dust: 'off',
      flashGr3: 'off',
      wirelessTransfer: 'off',
      recipes: 'off',
    });
  });

  it('gives Image Control as off when the package has no effects', () => {
    const gr3 = camera('gr3');
    const plan = planModules(new Set<ModuleKey>(['filmLook', 'dateStamp']), 0, gr3.support!.modules);
    expect(downloadProps(gr3, plan, 0, 'en')).toMatchObject({ filmLook: 'off', dateStamp: 'on' });
  });

  it('leaves out the modules that the site does not offer for the camera', () => {
    const gr4m = camera('gr4m');
    const support = gr4m.support!;
    const plan = planModules(new Set(support.modules), 0, support.modules);
    const props = downloadProps(gr4m, plan, 0, 'en');
    expect(props.camera).toBe('gr4m');
    expect(props).not.toHaveProperty('filmLook');
    expect(props.framing).toBe('on');
  });
});

describe('downloadErrorProps', () => {
  it('gives the reason and the kind of the file that did not arrive, without its URL', () => {
    const error = new TransferError('stall', 'https://grkit.app/v/1.7.2/runtime/gr4-1.20/sd/SCRIPT/GRKIT/CORE.BIN');
    const props = downloadErrorProps(camera('gr4'), 'zip', true, error);
    expect(props).toEqual({ camera: 'gr4', mode: 'zip', app: 'yes', reason: 'stall', file: 'runtime' });
  });

  it('gives the HTTP status, and names the packager, effects, modules, and guides', () => {
    const props = (url: string) =>
      downloadErrorProps(camera('gr3'), 'card', false, new TransferError('status', url, 503));
    expect(props('https://grkit.app/assets/grkit_wasm_bg-10ISLFLn.wasm')).toMatchObject({
      mode: 'card',
      app: 'no',
      reason: '503',
      file: 'packager',
    });
    expect(props('https://grkit.app/v/1.7.2/effects/gr3-2.10/A98CE47F.GRF').file).toBe('effect');
    expect(props('https://grkit.app/v/1.7.2/modules/FILMLOOK.GRM').file).toBe('module');
    expect(props('https://grkit.app/guides/gr3/zh-Hans.pdf').file).toBe('guide');
  });

  it('tells a checksum mismatch and too many effects from other errors, which give only their type', () => {
    expect(downloadErrorProps(camera('gr3'), 'zip', false, new Error('Effect checksum mismatch: velvia'))).toEqual({
      camera: 'gr3',
      mode: 'zip',
      app: 'no',
      reason: 'checksum',
    });
    expect(downloadErrorProps(camera('gr3'), 'zip', false, new TooManyEffects(62)).reason).toBe('effects');
    expect(downloadErrorProps(camera('gr3'), 'zip', false, new RangeError('lut-my-film'))).toMatchObject({
      reason: 'other',
      error: 'RangeError',
    });
  });
});

describe('importProps', () => {
  it('gives the format, the input, the choice, and the grade, and no file name', () => {
    const props = importProps('My Look.CUBE', 'vlog', true, {
      result: 'ok',
      grade: 'B',
      warnings: 2,
    });
    expect(props).toEqual({
      format: 'cube',
      input: 'vlog',
      choice: 'manual',
      result: 'ok',
      grade: 'B',
      warnings: 'yes',
    });
    expect(Object.values(props).join(' ')).not.toContain('My Look');
  });

  it('gives a failed import without a grade', () => {
    expect(importProps('look.tif', 'standard', false, { result: 'failed' })).toEqual({
      format: 'tiff',
      input: 'standard',
      choice: 'auto',
      result: 'failed',
    });
    expect(importProps('look', 'standard', false, { result: 'failed' }).format).toBe('other');
  });

  it('names a Lightroom preset as xmp', () => {
    expect(importProps('look.XMP', 'standard', false, { result: 'failed' }).format).toBe('xmp');
  });
});

describe('nativeLooksProps', () => {
  it('gives the version of a read, or the problem of a failed one', () => {
    expect(nativeLooksProps({ result: 'ok', version: '1.20' })).toEqual({ result: 'ok', version: '1.20' });
    expect(nativeLooksProps({ result: 'failed', problem: 'unsupported' })).toEqual({
      result: 'failed',
      problem: 'unsupported',
    });
  });
});

describe('share page analytics', () => {
  afterEach(() => vi.unstubAllGlobals());

  it('sends the view and the events without the payload of the fragment', () => {
    const payload = 'AQEBBQAAKJd-kR4AgTOW1ASQBAAAAAAAAApCZW5uZXQgODAw';
    const plausible = vi.fn();
    vi.stubGlobal('window', { plausible });
    const at = {
      origin: 'https://grkit.app',
      pathname: '/zh-hans/recipe/',
      hash: `#${payload}`,
      href: `https://grkit.app/zh-hans/recipe/#${payload}`,
    } as Location;
    trackSharePageView(at);
    trackShare('share_opened', 'recipe', at);
    trackShare('share_added', 'filmlook', at);
    expect(plausible.mock.calls).toEqual([
      ['pageview', { u: 'https://grkit.app/zh-hans/recipe/' }],
      ['share_opened', { u: 'https://grkit.app/zh-hans/recipe/', props: { kind: 'recipe' } }],
      ['share_added', { u: 'https://grkit.app/zh-hans/recipe/', props: { kind: 'filmlook' } }],
    ]);
    expect(JSON.stringify(plausible.mock.calls)).not.toContain(payload.slice(0, 12));
  });
});
